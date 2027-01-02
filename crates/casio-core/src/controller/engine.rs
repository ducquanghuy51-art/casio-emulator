//! Headless Casio fx-580VN X keystroke-driven calculator engine (`CalcEngine`).
//!
//! Combines `MachineState`, `keymap`, `ExprEditor`, `MenuFsm`, and all 12 mode evaluators
//! into a single deterministic, panic-free state machine consumable by Native, WASM, FFI, and CLI.

use std::ops::Range;

use crate::controller::editor::ExprEditor;
use crate::controller::grids::param_form;
use crate::controller::keymap::{
    KeyAction, base_n_hex_digit, digit_key_value, resolve_action,
    resolve_key_code, resolve_key_spec,
};
use crate::controller::menu_fsm::{ScreenState, initial_screen_for_mode};
use crate::controller::menus::{DIST_TYPES, STAT_TYPES, list_of, reset_target};
use crate::formatter::{format_decimal, format_sexagesimal, sd_toggle_cycle};
use crate::json::JsonValue;
use crate::kernel::arithmetic_ext::{format_prime_factors, prime_factorize};
use crate::kernel::dec24::Dec24;
use crate::kernel::exact_surd::{ExactValue, RealValue};
use crate::modes::m01_calculate::eval_expression;
use crate::modes::m02_complex::{ComplexVal, eval_complex_expression, format_rect_display};
use crate::modes::m03_base_n::{eval_base_n_expression, format_base_n};
use crate::modes::m04_matrix::eval_matrix_expression;
use crate::modes::m05_vector::eval_vector_expression;
use crate::modes::m07_distribution::DistType;
use crate::modes::m10_inequality::IneqOp;
use crate::modes::m11_verify::eval_verify_expression;
use crate::modes::m12_ratio::RatioType;
use crate::parser::ast::{ExprArena, ExprId, ExprNode};
use crate::parser::parser::{Statement, parse_program};
use crate::ssot::MODES;
use crate::modes::m01_calculate::stored_to_real;
use crate::state::{
    MachineState, MatrixData, ResetKind, SetupState, StoredForm, StoredScalar, VectorData,
};
use crate::types::{
    BaseNRadix, CalcMode, CasioError, CasioErrorCode, CellsLayout, DecimalMark, FractionResult,
    InputOutputFormat, LineSyntax, MatSlot, NumberFormat, ScreenView, ScrollFlags, StatusIndicatorId, TableMode, VarSlot,
    VctSlot, VirtualDisplayFrame, engineer_symbol_suffix,
};

/// A line of statements joined by `:`. Each `=` works out the next one.
#[derive(Debug, Clone)]
struct Steps {
    line: String,
    /// Where the statements are in the line, in bytes.
    parts: Vec<Range<usize>>,
    /// Results shown so far.
    results: Vec<String>,
    /// Started by `CALC`: a statement may be `y=x+2A`, and `=` after the last result asks for the
    /// values again.
    calc: bool,
}

impl Steps {
    fn finished(&self) -> bool {
        self.results.len() == self.parts.len()
    }
}

/// What a calculation leaves on the screen.
struct Outcome {
    display: String,
    decimal: Option<f64>,
    real: Option<RealValue>,
}

#[derive(Debug, Clone)]
pub struct CalcEngine {
    pub state: MachineState,
    pub screen: ScreenState,
    pub editor: ExprEditor,
    pub last_display: String,
    pub last_decimal: Option<f64>,
    pub last_error: Option<CasioErrorCode>,
    pub showing_result: bool,
    sd_cycle: Vec<String>,
    sd_idx: usize,
    sd_visited: Vec<String>,
    last_real: Option<RealValue>,
    mixed_toggle_showing_mixed: bool,
    eng_exp: Option<i32>,
    history_idx: Option<usize>,
    /// Statements of the line being worked through, kept while their results are shown.
    steps: Option<Steps>,
    /// `M+` or `M−` after the line whose result is shown.
    memory_op: &'static str,
    /// Characters a result wider than the display is scrolled by.
    pub result_scroll: usize,
    /// Lists passed on the way to the current one; `LEFT` walks back through them.
    pub(super) menu_stack: Vec<ScreenState>,
    /// Editor that an error interrupted; leaving the error goes back to it.
    interrupted: Option<Box<ScreenState>>,
    /// Highlighted element of `MatAns` or `VctAns`.
    pub(super) answer_idx: usize,
}

impl Default for CalcEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl CalcEngine {
    pub fn new() -> Self {
        Self {
            state: MachineState::new(),
            screen: ScreenState::NormalInput,
            editor: ExprEditor::new(),
            last_display: "0".to_string(),
            last_decimal: None,
            last_error: None,
            showing_result: false,
            sd_cycle: Vec::new(),
            sd_idx: 0,
            sd_visited: Vec::new(),
            last_real: None,
            mixed_toggle_showing_mixed: false,
            eng_exp: None,
            history_idx: None,
            steps: None,
            memory_op: "",
            result_scroll: 0,
            menu_stack: Vec::new(),
            interrupted: None,
            answer_idx: 0,
        }
    }

    pub fn reset_all(&mut self) {
        self.state.reset(ResetKind::InitializeAll);
        self.screen = ScreenState::NormalInput;
        self.editor = ExprEditor::new();
        self.start_result();
        self.last_display = "0".to_string();
        self.last_decimal = None;
        self.last_error = None;
        self.showing_result = false;
        self.sd_cycle.clear();
        self.sd_idx = 0;
        self.sd_visited.clear();
        self.last_real = None;
        self.mixed_toggle_showing_mixed = false;
        self.eng_exp = None;
        self.history_idx = None;
        self.menu_stack.clear();
    }

    pub fn apply_setup(&mut self, setup: &JsonValue) -> Result<(), CasioError> {
        self.state.setup.apply_json(setup)
    }

    pub fn set_mode_direct(&mut self, mode: CalcMode) {
        self.state.switch_mode(mode);
        self.editor.clear();
        self.screen = ScreenState::NormalInput;
        self.showing_result = false;
        self.last_error = None;
        self.sd_cycle.clear();
        self.sd_visited.clear();
        self.last_real = None;
        self.eng_exp = None;
        self.history_idx = None;
        self.menu_stack.clear();
    }

    /// Processes a physical keystroke by SSOT `key_id` (e.g. `"KEY_SHIFT"`, `"KEY_EQ"`).
    pub fn press_key(&mut self, key_id: &str) -> Result<VirtualDisplayFrame, CasioError> {
        let spec = resolve_key_spec(key_id)?;
        let shift = self.state.shift_active;
        let alpha = self.state.alpha_active;
        let action = resolve_action(spec, self.state.mode, shift, alpha);

        // Toggle modifiers without clearing them immediately
        match action {
            KeyAction::ToggleShift => {
                self.state.shift_active = !self.state.shift_active;
                self.state.alpha_active = false;
                return Ok(self.display_frame());
            }
            KeyAction::ToggleAlpha => {
                self.state.alpha_active = !self.state.alpha_active;
                self.state.shift_active = false;
                return Ok(self.display_frame());
            }
            KeyAction::On => {
                self.menu_stack.clear();
                self.state.shift_active = false;
                self.state.alpha_active = false;
                self.state.sto_active = false;
                self.last_error = None;
                self.showing_result = false;
                self.eng_exp = None;
                // Manual, p. 45
                self.state.memory.clear_history();
                self.history_idx = None;
                self.editor.clear();
                self.screen = ScreenState::NormalInput;
                return Ok(self.display_frame());
            }
            KeyAction::PowerOff => {
                self.menu_stack.clear();
                self.state.shift_active = false;
                self.state.alpha_active = false;
                self.state.sto_active = false;
                self.state.memory.clear_matrices();
                self.state.memory.clear_vectors();
                self.state.memory.clear_statistics();
                self.state.memory.clear_distribution();
                self.state.memory.clear_table();
                self.state.memory.clear_history();
                self.start_result();
                self.showing_result = false;
                self.eng_exp = None;
                self.history_idx = None;
                self.editor.clear();
                self.screen = ScreenState::NormalInput;
                return Ok(self.display_frame());
            }
            _ => {
                // Consume transient SHIFT/ALPHA after non-modifier keypress
                self.state.shift_active = false;
                self.state.alpha_active = false;
            }
        }

        // Global menu interrupts (`MENU`, `SHIFT+MENU`, `SHIFT+9`)
        let menu = match action {
            KeyAction::OpenMenu => Some(ScreenState::MainMenu {
                selected: MODES
                    .iter()
                    .position(|m| m.menu_code == self.state.mode.menu_code())
                    .unwrap_or(0),
            }),
            KeyAction::OpenSetup => Some(ScreenState::SetupMenu { page: 0 }),
            KeyAction::OpenReset => Some(ScreenState::ResetMenu {
                pending_confirm: None,
            }),
            _ => None,
        };
        if let Some(menu) = menu {
            self.state.sto_active = false;
            self.last_error = None;
            self.menu_stack.clear();
            self.screen = menu;
        } else {
            self.dispatch(spec.key_id, action);
        }
        Ok(self.display_frame())
    }

    /// Processes a physical keystroke by SSOT `enum_code` (`0..50`).
    pub fn press_key_code(&mut self, code: u8) -> Result<VirtualDisplayFrame, CasioError> {
        let spec = resolve_key_code(code)?;
        self.press_key(spec.key_id)
    }

    /// Executes an ordered sequence of SSOT `key_id` tokens.
    pub fn press_keys(&mut self, key_ids: &[&str]) -> Result<VirtualDisplayFrame, CasioError> {
        let mut frame = self.display_frame();
        for &kid in key_ids {
            frame = self.press_key(kid)?;
        }
        Ok(frame)
    }

    /// Returns all logical output screens (multi-screen results, S⇔D toggle history, or single display).
    pub fn all_result_screens(&self) -> Vec<String> {
        match &self.screen {
            ScreenState::MultiScreenResult { screens, .. } => return screens.clone(),
            ScreenState::TableResult { rows, .. } => {
                return rows.iter().map(|row| self.table_line(row)).collect();
            }
            ScreenState::DistListEditor { items, probs, .. } if !probs.is_empty() => {
                let lines = items.iter().zip(probs);
                return lines.map(|(x, p)| self.list_line(x, p.as_ref())).collect();
            }
            _ => {}
        }
        if self.sd_visited.len() >= 2 {
            return self.sd_visited.clone();
        }
        vec![self.last_display.clone()]
    }

    /// Builds a pure headless `VirtualDisplayFrame` for any UI shell (CLI, Web/WASM, Flutter, Native).
    pub fn display_frame(&self) -> VirtualDisplayFrame {
        let mut indicators = self.state.active_indicators();
        let (input_line, output_lines, cursor_index, error_code, scroll) = match &self.screen {
            ScreenState::NormalInput => {
                let (mut expr, mut cur) = self.editor.flatten_with_cursor();
                let mut shown = Vec::new();
                if self.showing_result {
                    if let Some(steps) = &self.steps {
                        if !steps.finished() {
                            indicators.push(StatusIndicatorId::Disp);
                        }
                        let current = steps.results.len().saturating_sub(1);
                        if self.state.is_math_input() {
                            expr = steps.line[steps.parts[current].clone()].to_string();
                            cur = cur.min(expr.len());
                        } else {
                            shown.extend_from_slice(&steps.results[..current]);
                        }
                    }
                    shown.push(self.last_display.clone());
                    expr.push_str(self.memory_op);
                }
                // Statistics keeps the last calculations on the screen instead
                let has_hist = self.state.mode != CalcMode::Statistics
                    && !self.state.memory.history.is_empty();
                let up = has_hist && self.history_idx != Some(0);
                let down = self.history_idx.is_some_and(|i| i + 1 < self.state.memory.history.len());
                let horiz = expr.chars().count() > 16;
                (
                    expr,
                    shown,
                    cur,
                    None,
                    ScrollFlags {
                        up,
                        down,
                        left: horiz && cur > 0,
                        right: horiz,
                    },
                )
            }
            ScreenState::MultiScreenResult {
                screens,
                pages,
                index,
                back,
                ..
            } => {
                if matches!(**back, ScreenState::EqnPolyGrid { .. }) {
                    indicators.extend(self.complex_roots_indicator());
                }
                (
                    screens.get(*index).cloned().unwrap_or_default(),
                    screens.clone(),
                    0,
                    None,
                    ScrollFlags {
                        up: *index > 0,
                        down: *index + 1 < pages.len(),
                        ..ScrollFlags::default()
                    },
                )
            }
            ScreenState::ErrorScreen { code, .. } => {
                let (expr, cur) = self.editor.flatten_with_cursor();
                (
                    expr,
                    vec![code.as_str().to_string(), "[AC]:Cancel  [◀][▶]:Goto".to_string()],
                    cur,
                    Some(*code),
                    ScrollFlags::default(),
                )
            }
            ScreenState::MainMenu { .. } => {
                let names: Vec<String> = MODES
                    .iter()
                    .map(|m| format!("{}:{}", m.menu_code, m.name_en))
                    .collect();
                let lines = names.chunks(4).map(|row| row.join("  ")).collect();
                ("MENU".to_string(), lines, 0, None, ScrollFlags::default())
            }
            ScreenState::ResetMenu {
                pending_confirm: Some(choice),
            } => (
                "Reset OK?".to_string(),
                vec![
                    reset_target(*choice).to_string(),
                    "[=]:Yes".to_string(),
                    "[AC]:Cancel".to_string(),
                ],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::ResetDone { choice } => (
                "Reset!".to_string(),
                vec![
                    reset_target(*choice).to_string(),
                    "Press [AC] key".to_string(),
                ],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::Contrast => (
                "Contrast".to_string(),
                vec!["Light [◀]  [▶] Dark".to_string()],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::SetupMenu { .. }
            | ScreenState::SetupSubMenu { .. }
            | ScreenState::ResetMenu {
                pending_confirm: None,
            }
            | ScreenState::OptnMenu { .. }
            | ScreenState::ConstMenu { .. }
            | ScreenState::ConvMenu { .. }
            | ScreenState::MatrixSelectSlot { .. }
            | ScreenState::MatrixSelectRows { .. }
            | ScreenState::MatrixSelectCols { .. }
            | ScreenState::VectorSelectSlot { .. }
            | ScreenState::VectorSelectDim { .. }
            | ScreenState::StatSelectType { .. }
            | ScreenState::DistSelectType { .. }
            | ScreenState::DistListOrVar { .. }
            | ScreenState::EqnSelectType
            | ScreenState::EqnSimulSelectN
            | ScreenState::EqnPolySelectDeg
            | ScreenState::IneqSelectDeg
            | ScreenState::IneqSelectOp { .. }
            | ScreenState::RatioSelectType => {
                let (title, list) = list_of(&self.screen).unwrap_or_default();
                let lines = list
                    .rows
                    .iter()
                    .map(|cells| cells.join("  "))
                    .chain(list.prompt.map(str::to_string))
                    .collect();
                let scroll = ScrollFlags {
                    up: list.page > 0,
                    down: list.page + 1 < list.pages,
                    left: false,
                    right: false,
                };
                (title, lines, 0, None, scroll)
            }
            ScreenState::RecallScreen => {
                let text = |slot| self.recall_text(self.state.memory.get_var(slot));
                let line1 = format!(
                    "A={}  B={}  C={}",
                    text(VarSlot::A),
                    text(VarSlot::B),
                    text(VarSlot::C)
                );
                let line2 = format!(
                    "D={}  E={}  F={}",
                    text(VarSlot::D),
                    text(VarSlot::E),
                    text(VarSlot::F)
                );
                let line3 = format!(
                    "x={}  y={}  z={}  M={}",
                    text(VarSlot::X),
                    text(VarSlot::Y),
                    text(VarSlot::Z),
                    self.recall_text(&self.state.memory.independent_m)
                );
                (
                    "RECALL".to_string(),
                    vec![line1, line2, line3],
                    0,
                    None,
                    ScrollFlags::default(),
                )
            }
            ScreenState::CalcPrompt {
                expression,
                vars,
                idx,
                values,
                cell_editor,
            }
            | ScreenState::SolvePrompt {
                equation: expression,
                vars,
                idx,
                values,
                cell_editor,
            } => {
                let (value, cursor) = if cell_editor.is_empty() {
                    (values[*idx].clone(), values[*idx].len())
                } else {
                    cell_editor.flatten_with_cursor()
                };
                let line = format!("{} = {value}", vars[*idx].name());
                (
                    value,
                    vec![expression.clone(), line],
                    cursor,
                    None,
                    ScrollFlags {
                        up: *idx > 0,
                        down: *idx + 1 < vars.len(),
                        ..ScrollFlags::default()
                    },
                )
            }
            ScreenState::TableInputFx { editor } => {
                let (expr, cur) = editor.flatten_with_cursor();
                (
                    expr.clone(),
                    vec![format!("f(x) = {expr}")],
                    cur,
                    None,
                    ScrollFlags::default(),
                )
            }
            ScreenState::TableInputGx { fx, editor } => {
                let (expr, cur) = editor.flatten_with_cursor();
                (
                    expr.clone(),
                    vec![format!("f(x) = {fx}"), format!("g(x) = {expr}")],
                    cur,
                    None,
                    ScrollFlags::default(),
                )
            }
            ScreenState::MatrixGrid { .. }
            | ScreenState::VectorGrid { .. }
            | ScreenState::StatTable { .. }
            | ScreenState::DistListEditor { .. }
            | ScreenState::DistParamForm { .. }
            | ScreenState::TableRangeForm { .. }
            | ScreenState::TableResult { .. }
            | ScreenState::EqnSimulGrid { .. }
            | ScreenState::EqnPolyGrid { .. }
            | ScreenState::IneqGrid { .. }
            | ScreenState::RatioGrid { .. } => match self.cells_view(&self.screen) {
                Some(view) => {
                    if matches!(self.screen, ScreenState::EqnPolyGrid { .. }) {
                        indicators.extend(self.complex_roots_indicator());
                    }
                    let lines = view.lines();
                    let form = view.layout == CellsLayout::Form;
                    let (text, caret) = view.typing.unwrap_or((view.value, 0));
                    let cursor = text.chars().take(caret).map(char::len_utf8).sum();
                    let scroll = ScrollFlags {
                        up: form && view.start > 0,
                        down: form && view.more,
                        ..ScrollFlags::default()
                    };
                    (text, lines, cursor, None, scroll)
                }
                None => Default::default(),
            },
        };

        if (scroll.up || scroll.down) && !indicators.contains(&StatusIndicatorId::ScrollV) {
            indicators.push(StatusIndicatorId::ScrollV);
        }
        if (scroll.left || scroll.right) && !indicators.contains(&StatusIndicatorId::ScrollH) {
            indicators.push(StatusIndicatorId::ScrollH);
        }

        VirtualDisplayFrame {
            mode: self.state.mode,
            indicators,
            input_line,
            output_lines,
            cursor_index,
            error_code,
            scroll,
            view: self.screen_view(),
        }
    }

    fn screen_view(&self) -> Option<ScreenView> {
        let memory = &self.state.memory;
        Some(match &self.screen {
            ScreenState::MainMenu { selected } => ScreenView::Menu {
                selected: MODES.get(*selected)?.menu_code,
            },
            ScreenState::ResetMenu {
                pending_confirm: Some(choice),
            } => ScreenView::Dialog {
                name: "reset",
                step: "confirm",
                target: reset_target(*choice),
            },
            ScreenState::ResetDone { choice } => ScreenView::Dialog {
                name: "reset",
                step: "done",
                target: reset_target(*choice),
            },
            ScreenState::Contrast => ScreenView::Dialog {
                name: "contrast",
                step: "",
                target: "",
            },
            ScreenState::RecallScreen => {
                let mut vars: Vec<(&'static str, String)> = VarSlot::ALL
                    .iter()
                    .map(|slot| (slot.name(), self.recall_text(memory.get_var(*slot))))
                    .collect();
                vars.push(("M", self.recall_text(&memory.independent_m)));
                ScreenView::Recall { vars }
            }
            ScreenState::NormalInput => {
                if let Some(answer) = self.answer_view() {
                    return Some(ScreenView::Cells(answer));
                }
                let transcript = self.transcript();
                let idle =
                    self.editor.is_empty() && !self.showing_result && transcript.is_empty();
                let mode_label = match self.state.mode {
                    _ if !idle => Vec::new(),
                    CalcMode::Matrix => vec!["Matrix"],
                    CalcMode::Vector => vec!["Vector"],
                    CalcMode::Verify => vec!["Verify"],
                    CalcMode::Statistics => std::iter::once("Statistics")
                        .chain(
                            STAT_TYPES
                                .iter()
                                .find(|(t, _)| Some(*t) == memory.stat_type)
                                .map(|(_, label)| *label),
                        )
                        .collect(),
                    _ => Vec::new(),
                };
                ScreenView::Input {
                    prefix: "",
                    mode_label,
                    transcript,
                }
            }
            ScreenState::TableInputFx { .. } => ScreenView::Input {
                prefix: "f(𝑥)=",
                mode_label: Vec::new(),
                transcript: Vec::new(),
            },
            ScreenState::TableInputGx { .. } => ScreenView::Input {
                prefix: "g(𝑥)=",
                mode_label: Vec::new(),
                transcript: Vec::new(),
            },
            ScreenState::CalcPrompt {
                expression,
                vars,
                idx,
                values,
                cell_editor,
            }
            | ScreenState::SolvePrompt {
                equation: expression,
                vars,
                idx,
                values,
                cell_editor,
            } => {
                let (value, cursor) = match cell_editor.typed() {
                    Some((text, cursor)) => (text, Some(cursor)),
                    None => (self.full_value(&values[*idx]), None),
                };
                ScreenView::Prompt {
                    expression: expression.clone(),
                    name: vars[*idx].name(),
                    value,
                    cursor,
                }
            }
            ScreenState::MultiScreenResult { pages, index, .. } => pages[*index].view.clone(),
            screen => {
                if let Some(cells) = self.cells_view(screen) {
                    return Some(ScreenView::Cells(cells));
                }
                let (_, mut list) = list_of(screen)?;
                list.can_go_back = !self.menu_stack.is_empty();
                ScreenView::List(list)
            }
        })
    }

    /// Statistics: the calculations above the line, as many as four rows can show.
    fn transcript(&self) -> Vec<(String, String)> {
        if self.state.mode != CalcMode::Statistics {
            return Vec::new();
        }
        let done = &self.state.memory.history;
        let current = self.showing_result && self.steps.is_some();
        let above = &done[..done.len().saturating_sub(usize::from(current))];
        above[above.len().saturating_sub(2)..]
            .iter()
            .map(|entry| (entry.expression.clone(), entry.result_display.clone()))
            .collect()
    }

    /// The `𝑖` symbol while complex roots are on.
    fn complex_roots_indicator(&self) -> Option<StatusIndicatorId> {
        let on = self.state.setup.eqn_complex_roots;
        on.then_some(StatusIndicatorId::ComplexRect)
    }

    /// Error while `editor` was open.
    pub(super) fn fail_on(&mut self, editor: ScreenState, err: CasioError) {
        self.enter_error(err);
        self.interrupted = Some(Box::new(editor));
    }

    /// Shows a result, and prepares the keys that rewrite it.
    fn show(&mut self, out: Outcome) {
        self.mixed_toggle_showing_mixed =
            self.state.setup.fraction_result == FractionResult::Mixed;
        self.eng_exp = None;
        self.sd_cycle.clear();
        self.sd_visited.clear();
        if let Some(value) = &out.real
            && let Ok(cycle) = sd_toggle_cycle(value, &self.output_setup())
        {
            self.sd_cycle = cycle;
            self.sd_visited = vec![out.display.clone()];
        }
        self.sd_idx = self.sd_cycle.iter().position(|s| *s == out.display).unwrap_or(0);
        self.last_decimal = out.decimal;
        self.last_real = out.real;
        self.last_display = out.display;
        self.showing_result = true;
    }

    /// Settings for results: a mode that writes on one line has `LineO` results.
    fn output_setup(&self) -> SetupState {
        let mut setup = self.state.setup.clone();
        if self.state.mode == CalcMode::Statistics {
            setup.input_output = match setup.input_output {
                InputOutputFormat::MathIMathO => InputOutputFormat::LineILineO,
                InputOutputFormat::MathIDecimalO => InputOutputFormat::LineIDecimalO,
                line => line,
            };
        }
        setup
    }

    pub(super) fn enter_error(&mut self, err: CasioError) {
        self.interrupted = None;
        self.last_error = Some(err.code);
        self.last_display = err.code.as_str().to_string();
        self.showing_result = false;
        self.eng_exp = None;
        self.screen = ScreenState::ErrorScreen {
            code: err.code,
            span: err.span,
        };
    }

    pub(super) fn dispatch_on_screen(&mut self, key_id: &str, action: KeyAction) {
        let cur_screen = std::mem::replace(&mut self.screen, ScreenState::NormalInput);
        match cur_screen {
            ScreenState::ErrorScreen { .. }
                if self.interrupted.is_some()
                    && matches!(action, KeyAction::Ac | KeyAction::Left | KeyAction::Right) =>
            {
                self.last_error = None;
                if let Some(editor) = self.interrupted.take() {
                    self.screen = *editor;
                }
            }
            ScreenState::ErrorScreen { code, span } => match action {
                KeyAction::Ac => {
                    self.last_error = None;
                    self.editor.clear();
                    self.screen = ScreenState::NormalInput;
                }
                KeyAction::Left | KeyAction::Right => {
                    self.last_error = None;
                    if let Some((start, _)) = span {
                        self.editor.set_cursor_clamped(start);
                    }
                    self.screen = ScreenState::NormalInput;
                }
                _ => {
                    self.screen = ScreenState::ErrorScreen { code, span };
                }
            },
            ScreenState::MainMenu { selected } => self.handle_main_menu(selected, key_id, &action),
            ScreenState::SetupMenu { page } => self.handle_setup_menu(page, key_id, &action),
            ScreenState::SetupSubMenu { item, asking } => {
                self.handle_setup_submenu(item, asking, key_id, &action);
            }
            ScreenState::Contrast => {
                match action {
                    KeyAction::Left => self.state.setup.adjust_contrast(-1),
                    KeyAction::Right => self.state.setup.adjust_contrast(1),
                    _ => {}
                }
                if !matches!(action, KeyAction::Ac) {
                    self.screen = ScreenState::Contrast;
                }
            }
            ScreenState::ResetMenu { pending_confirm } => {
                self.handle_reset_menu(pending_confirm, key_id, &action);
            }
            ScreenState::ResetDone { choice } => {
                self.screen = if matches!(action, KeyAction::Ac) {
                    initial_screen_for_mode(self.state.mode)
                } else {
                    ScreenState::ResetDone { choice }
                };
            }
            ScreenState::OptnMenu {
                menu,
                page,
                return_to,
            } => self.handle_optn_menu(menu, page, return_to, key_id, &action),
            ScreenState::ConstMenu { category, page } => {
                self.handle_const_menu(category, page, key_id, &action);
            }
            ScreenState::ConvMenu { category, page } => {
                self.handle_conv_menu(category, page, key_id, &action);
            }
            ScreenState::RecallScreen => self.handle_recall_screen(key_id, action),
            ScreenState::CalcPrompt { .. } | ScreenState::SolvePrompt { .. } => {
                self.handle_calc_prompt(cur_screen, action);
            }
            ScreenState::MultiScreenResult { .. } => {
                self.handle_result(cur_screen, key_id, &action);
            }
            ScreenState::MatrixGrid { .. }
            | ScreenState::VectorGrid { .. }
            | ScreenState::DistParamForm { .. }
            | ScreenState::TableRangeForm { .. }
            | ScreenState::EqnSimulGrid { .. }
            | ScreenState::EqnPolyGrid { .. }
            | ScreenState::IneqGrid { .. }
            | ScreenState::RatioGrid { .. } => self.handle_grid(cur_screen, action),
            ScreenState::StatTable { .. } => self.handle_stat_table(cur_screen, action),
            ScreenState::DistListEditor { .. } => self.handle_dist_list_editor(cur_screen, action),
            ScreenState::TableResult { .. } => self.handle_table_result(cur_screen, action),
            ScreenState::MatrixSelectSlot { edit_existing } => {
                self.handle_matrix_select_slot(edit_existing, key_id, action);
            }
            ScreenState::MatrixSelectRows { slot } => {
                self.handle_matrix_select_rows(slot, key_id, action);
            }
            ScreenState::MatrixSelectCols { slot, rows } => {
                self.handle_matrix_select_cols(slot, rows, key_id, action);
            }
            ScreenState::VectorSelectSlot { edit_existing } => {
                self.handle_vector_select_slot(edit_existing, key_id, action);
            }
            ScreenState::VectorSelectDim { slot } => {
                self.handle_vector_select_dim(slot, key_id, action);
            }
            ScreenState::StatSelectType { page } => {
                self.handle_stat_select_type(page, key_id, action);
            }
            ScreenState::DistSelectType { page } => {
                self.handle_dist_select_type(page, key_id, action);
            }
            ScreenState::DistListOrVar { dist_type } => {
                self.handle_dist_list_or_var(dist_type, key_id, action);
            }
            ScreenState::TableInputFx { editor } => {
                self.handle_table_input_fx(editor, action);
            }
            ScreenState::TableInputGx { fx, editor } => {
                self.handle_table_input_gx(fx, editor, action);
            }
            ScreenState::EqnSelectType => self.handle_eqn_select_type(key_id, action),
            ScreenState::EqnSimulSelectN => self.handle_eqn_simul_select_n(key_id, action),
            ScreenState::EqnPolySelectDeg => self.handle_eqn_poly_select_deg(key_id, action),
            ScreenState::IneqSelectDeg => self.handle_ineq_select_deg(key_id, action),
            ScreenState::IneqSelectOp { degree } => {
                self.handle_ineq_select_op(degree, key_id, action);
            }
            ScreenState::RatioSelectType => self.handle_ratio_select_type(key_id, action),
            ScreenState::NormalInput => self.handle_normal_input(key_id, action),
        }
    }

    pub(super) fn handle_normal_input(&mut self, key_id: &str, action: KeyAction) {
        self.screen = ScreenState::NormalInput;
        self.editor.begin_key(&action, self.state.is_math_input());

        // Pending `STO` target variable assignment (`STO + A..F/x/y/z/M`)
        if self.state.sto_active {
            self.state.sto_active = false;
            if let Some(name) = sto_key_target(key_id) {
                self.store_into(name);
                return;
            }
        }

        // Base-N HEX direct digit entry (`A..F` on `(-)`..`tan`)
        if self.state.mode == CalcMode::BaseN
            && self.state.memory.base_n_radix == BaseNRadix::Hex
            && let Some(hex_ch) = base_n_hex_digit(key_id)
        {
            if self.showing_result {
                self.editor.clear();
                self.showing_result = false;
            }
            let mut buf = [0u8; 4];
            self.editor.insert_text(hex_ch.encode_utf8(&mut buf));
            return;
        }

        if self.move_in_answer(&action) {
            return;
        }

        match action {
            KeyAction::OpenConstMenu => {
                if self.showing_result {
                    self.editor.clear();
                    self.showing_result = false;
                }
                self.screen = ScreenState::ConstMenu {
                    category: None,
                    page: 0,
                };
            }
            KeyAction::OpenConvMenu => {
                if self.showing_result {
                    self.editor.clear();
                    self.editor.insert_text("Ans");
                    self.showing_result = false;
                }
                self.screen = ScreenState::ConvMenu {
                    category: None,
                    page: 0,
                };
            }
            KeyAction::ToggleSto => {
                // Verify has no assignment
                self.state.sto_active = self.state.mode != CalcMode::Verify;
            }
            KeyAction::RecallPrompt => {
                self.screen = ScreenState::RecallScreen;
            }
            KeyAction::Ac => {
                if self.state.mode == CalcMode::Statistics {
                    self.state.memory.clear_history();
                }
                self.editor.clear();
                self.showing_result = false;
                self.last_error = None;
                self.sd_cycle.clear();
                self.sd_visited.clear();
                self.eng_exp = None;
                self.history_idx = None;
            }
            KeyAction::Del => {
                self.edit_line();
                self.editor.delete_back();
            }
            KeyAction::ToggleIns => {
                self.editor.toggle_ins(self.state.is_math_input());
            }
            KeyAction::Undo => {
                self.edit_line();
                self.editor.undo();
            }
            KeyAction::Up => {
                if !self.editor.move_up_slot() {
                    let len = self.state.memory.history.len();
                    if len > 0 && self.state.mode != CalcMode::Statistics {
                        let next_idx = match self.history_idx {
                            None => len - 1,
                            Some(0) => 0,
                            Some(i) => i - 1,
                        };
                        self.history_idx = Some(next_idx);
                        self.recall_calculation(next_idx);
                    }
                }
            }
            KeyAction::Down => {
                if !self.editor.move_down_slot()
                    && let Some(i) = self.history_idx
                {
                    let len = self.state.memory.history.len();
                    if i + 1 < len {
                        let next_idx = i + 1;
                        self.history_idx = Some(next_idx);
                        self.recall_calculation(next_idx);
                    } else {
                        self.history_idx = None;
                        self.editor.clear();
                        self.showing_result = false;
                    }
                }
            }
            KeyAction::Left | KeyAction::Right
                if self.showing_result && self.max_result_scroll() > 0 =>
            {
                let step = if matches!(action, KeyAction::Right) { 1 } else { -1 };
                self.result_scroll = self
                    .result_scroll
                    .saturating_add_signed(step)
                    .min(self.max_result_scroll());
            }
            KeyAction::Left => {
                if self.showing_result {
                    self.edit_line();
                    self.editor.move_to_end();
                } else {
                    self.editor.move_left();
                }
            }
            KeyAction::Right => {
                if self.showing_result {
                    self.edit_line();
                    self.editor.move_to_start();
                } else {
                    self.editor.move_right();
                }
            }
            KeyAction::JumpLeft => {
                self.edit_line();
                self.editor.jump_left();
            }
            KeyAction::JumpRight => {
                self.edit_line();
                self.editor.jump_right();
            }
            KeyAction::SdToggle => {
                if self.showing_result && self.sd_cycle.len() >= 2 {
                    self.eng_exp = None;
                    self.sd_idx = (self.sd_idx + 1) % self.sd_cycle.len();
                    let next_disp = self.sd_cycle[self.sd_idx].clone();
                    self.last_display = next_disp.clone();
                    if !self.sd_visited.contains(&next_disp) {
                        self.sd_visited.push(next_disp);
                    }
                }
            }
            KeyAction::MixedImproperToggle => {
                if self.showing_result
                    && let Some(rv) = &self.last_real
                    && let Some(ExactValue::Rational(r)) = &rv.exact
                {
                    let target_style = if self.mixed_toggle_showing_mixed {
                        FractionResult::Improper
                    } else {
                        FractionResult::Mixed
                    };
                    if let Some(formatted) = r.format_casio(target_style) {
                        self.mixed_toggle_showing_mixed = !self.mixed_toggle_showing_mixed;
                        self.eng_exp = None;
                        self.last_display = formatted;
                    }
                }
            }
            KeyAction::EngShiftRight => self.shift_eng_display(-3),
            KeyAction::EngShiftLeft => self.shift_eng_display(3),
            KeyAction::FactPrime => {
                if self.state.mode == CalcMode::Calculate {
                    let dec_opt = if self.showing_result {
                        Some(self.last_real.as_ref().map_or(self.state.memory.ans.re, |r| r.dec))
                    } else {
                        Dec24::parse_str(&self.editor.to_expression_string()).ok()
                    };
                    match dec_opt.and_then(|d| d.to_i64_exact()).filter(|&n| n >= 2) {
                        Some(n) => match prime_factorize(n as u64) {
                            Ok(factors) => {
                                self.last_display = format_prime_factors(&factors, true);
                                self.last_decimal = Some(n as f64);
                                self.showing_result = true;
                                self.sd_visited.clear();
                            }
                            Err(e) => self.enter_error(e),
                        },
                        None => self.enter_error(CasioError::new(CasioErrorCode::MathError)),
                    }
                }
            }
            KeyAction::SwitchBaseNRadix(radix) => {
                self.state.memory.base_n_radix = radix;
                if self.showing_result {
                    self.last_display = format_base_n(self.state.memory.base_n_ans, radix);
                    self.last_decimal = Some(f64::from(self.state.memory.base_n_ans));
                }
            }
            KeyAction::CalcPrompt => self.ask_calc_values(),
            KeyAction::SolvePrompt => {
                if self.state.mode == CalcMode::Calculate {
                    let eq = self.editor.to_expression_string();
                    match equation_vars(&eq) {
                        Ok(vars) => {
                            let values = vars
                                .iter()
                                .map(|&v| self.state.memory.get_var(v).re_string())
                                .collect();
                            self.screen = ScreenState::SolvePrompt {
                                equation: eq,
                                vars,
                                idx: 0,
                                values,
                                cell_editor: ExprEditor::new(),
                            };
                        }
                        Err(e) => self.enter_error(e),
                    }
                }
            }
            KeyAction::MPlus => self.add_to_memory("M+"),
            KeyAction::MMinus => self.add_to_memory("M-"),
            KeyAction::Execute | KeyAction::ApproxExecute => {
                let approx = matches!(action, KeyAction::ApproxExecute);
                self.execute_line(approx);
            }
            KeyAction::InsertTemplate(kind) => {
                if self.showing_result {
                    if matches!(
                        kind,
                        crate::controller::keymap::TemplateKind::Pow
                            | crate::controller::keymap::TemplateKind::Frac
                    ) {
                        let ans = self.answer_name();
                        self.editor.clear();
                        self.editor.insert_text(ans);
                    } else {
                        self.editor.clear();
                    }
                    self.showing_result = false;
                    self.eng_exp = None;
                    self.history_idx = None;
                }
                self.editor
                    .insert_template(kind, self.state.is_math_input());
            }
            KeyAction::InsertVar(slot) => {
                if self.showing_result {
                    self.editor.clear();
                    self.showing_result = false;
                    self.eng_exp = None;
                    self.history_idx = None;
                }
                self.editor.insert_var(slot);
            }
            KeyAction::InsertText("◦") if self.showing_result => self.toggle_sexagesimal(),
            KeyAction::InsertText(text) if !text.is_empty() => {
                if self.showing_result {
                    let continues_ans = ANS_OPERATORS.contains(&text);
                    let ans = self.answer_name();
                    self.editor.clear();
                    if continues_ans {
                        self.editor.insert_text(ans);
                    }
                    self.showing_result = false;
                    self.eng_exp = None;
                    self.history_idx = None;
                    // `Rnd` rounds the shown result: manual, p. 73
                    if text == "Rnd(" {
                        self.editor.insert_text(text);
                        self.editor.insert_text(ans);
                        return;
                    }
                }
                self.editor.insert_key(text, self.state.is_math_input());
            }
            _ => {}
        }
    }

    /// What an operator typed after a result works on.
    fn answer_name(&self) -> &'static str {
        match self.state.mode {
            _ if self.answer_cells().is_none() => "Ans",
            CalcMode::Matrix => "MatAns",
            _ => "VctAns",
        }
    }

    /// Goes back from a result to its line.
    fn edit_line(&mut self) {
        if self.showing_result && self.state.mode == CalcMode::Statistics {
            self.state.memory.history.pop();
        }
        self.showing_result = false;
        self.eng_exp = None;
    }

    /// `▲` and `▼`: a former calculation with its result.
    fn recall_calculation(&mut self, idx: usize) {
        let Some(entry) = self.state.memory.history.get(idx).cloned() else {
            return;
        };
        self.editor.set_text(&entry.expression, self.state.line_syntax());
        self.start_result();
        self.show(Outcome {
            display: entry.result_display,
            decimal: entry.value.as_ref().map(|v| v.dec.to_f64()),
            real: entry.value,
        });
    }

    /// `°'"` on a result: decimal value ⇔ degrees, minutes, seconds (manual, p. 38).
    fn toggle_sexagesimal(&mut self) {
        let Some(value) = &self.last_real else {
            return;
        };
        let setup = self.output_setup();
        let other = if self.last_display.contains('°') {
            format_decimal(value.dec, &setup)
        } else {
            format_sexagesimal(value.dec, &setup)
        };
        // A value too large for degrees stays as it is
        if let Ok(other) = other {
            self.eng_exp = None;
            self.last_display = other;
        }
    }

    /// Forgets what the previous result left on the screen.
    fn start_result(&mut self) {
        self.steps = None;
        self.memory_op = "";
        self.result_scroll = 0;
    }

    /// Most steps the shown result can be scrolled by, 0 when it fits. Fractions and roots are drawn
    /// narrower than their text and never reach the edge; `LineI` gives each half of a pair its row.
    fn max_result_scroll(&self) -> usize {
        let pair_on_rows =
            self.state.line_syntax() == LineSyntax::Linear && self.last_display.contains(", ");
        if pair_on_rows || self.last_display.contains(['/', '√']) {
            return 0;
        }
        let mut width = 0;
        for (i, part) in self.last_display.replace(", ", ",").split("×10^").enumerate() {
            let chars = part.chars().count();
            let exponent = part.chars().take_while(|c| c.is_ascii_digit() || *c == '-').count();
            width += chars * CELL_WIDTH;
            if i > 0 {
                width = width + POWER_OF_TEN_WIDTH - exponent * (CELL_WIDTH - EXPONENT_CELL_WIDTH);
            }
        }
        width.saturating_sub(LCD_WIDTH).div_ceil(SCROLL_STEP)
    }

    fn push_history(&mut self, expression: &str, result_display: &str) {
        if expression.trim().is_empty() {
            return;
        }
        let hist = &mut self.state.memory.history;
        if hist.len() >= 50 {
            hist.remove(0);
        }
        hist.push(crate::state::memory::HistoryEntry {
            expression: expression.to_string(),
            result_display: result_display.to_string(),
            value: self.last_real.clone(),
            answer: self.state.memory.ans,
        });
        self.history_idx = None;
    }

    fn shift_eng_display(&mut self, delta_exp: i32) {
        if !self.showing_result || self.state.mode != CalcMode::Calculate {
            return;
        }
        let dec = self
            .last_real
            .as_ref()
            .map(|r| r.dec)
            .unwrap_or(self.state.memory.ans.re);
        if dec.is_zero() {
            return;
        }
        // The first `ENG` after a plain result only rewrites it (1234 → 1.234×10³). `ENG←`, or `ENG`
        // on a result already shown with an engineer symbol, shifts at once (123 → 0.123×10³).
        let natural = dec.sci_exp().div_euclid(3) * 3;
        let base_exp = match self.eng_exp {
            Some(e) => e + delta_exp,
            None if delta_exp > 0 || self.state.setup.engineer_symbol => natural + delta_exp,
            None => natural,
        };
        if !(-99..=99).contains(&base_exp) {
            return;
        }
        if let Some(s) = format_eng_shifted(dec, base_exp, &self.state.setup) {
            self.eng_exp = Some(base_exp);
            self.last_display = s;
        }
    }

    /// `STO` + variable: a shown result is stored as is, otherwise the expression is completed to
    /// `3+5→A`, evaluated, and stored only when it succeeds.
    fn store_into(&mut self, name: &str) {
        let line = self.editor.to_expression_string();
        if self.showing_result || line.is_empty() {
            self.answer_from_history();
            self.store_result(name);
            return;
        }
        let expr = split_store_target(&line).0;
        self.editor
            .set_text(&format!("{expr}{STORE_ARROW}{name}"), self.state.line_syntax());
        self.start_line(false, false);
    }

    /// The shown result of a former calculation is the one that `STO` and `M+` take; both change
    /// `Ans` (manual, p. 47).
    fn answer_from_history(&mut self) {
        let entry = self.history_idx.and_then(|i| self.state.memory.history.get(i));
        if let Some(answer) = entry.map(|entry| entry.answer)
            && self.showing_result
            && answer != self.state.memory.ans
        {
            self.state.memory.push_ans_calculate(answer);
        }
    }

    /// After the history is erased: a former calculation leaves the screen with it.
    pub(super) fn forget_former_result(&mut self) {
        if self.history_idx.take().is_some() {
            self.editor.clear();
            self.showing_result = false;
        }
    }

    fn store_result(&mut self, name: &str) {
        let memory = &self.state.memory;
        let value = match self.state.mode {
            CalcMode::BaseN => StoredScalar::from_dec(Dec24::from_i64(memory.base_n_ans.into())),
            // A matrix or vector result has no scalar value to store
            CalcMode::Matrix | CalcMode::Vector
                if self.showing_result && self.last_decimal.is_none() =>
            {
                return;
            }
            _ => memory.ans,
        };
        self.set_variable(name, value);
    }

    /// Value of `A`–`F`, `x`, `y`, `z` or `M`; `None` for any other text.
    fn variable(&self, name: &str) -> Option<StoredScalar> {
        if name == "M" {
            return Some(self.state.memory.independent_m);
        }
        VarSlot::parse(name).map(|slot| *self.state.memory.get_var(slot))
    }

    pub(super) fn set_variable(&mut self, name: &str, value: StoredScalar) {
        match VarSlot::parse(name) {
            Some(slot) => self.state.memory.set_var(slot, value),
            None => self.state.memory.independent_m = value,
        }
    }

    /// `=`: the next statement of the line, the values of `CALC` again, or the line from its start.
    fn execute_line(&mut self, approx: bool) {
        match &self.steps {
            Some(steps) if self.showing_result && !steps.finished() => self.run_statement(approx),
            Some(steps) if self.showing_result && steps.calc => self.ask_calc_values(),
            _ => self.start_line(false, approx),
        }
    }

    pub(super) fn start_line(&mut self, calc: bool, approx: bool) {
        let line = self.editor.to_expression_string();
        self.start_result();
        self.showing_result = false;
        self.answer_idx = 0;
        self.last_error = None;
        let parts = match self.state.mode {
            CalcMode::Calculate | CalcMode::Complex | CalcMode::Statistics => statements(&line),
            _ => std::iter::once(0..line.len()).collect(),
        };
        if parts.len() > 1
            && let Some(empty) = parts.iter().find(|part| line[(*part).clone()].trim().is_empty())
        {
            let error =
                CasioError::with_span(CasioErrorCode::SyntaxError, empty.start, empty.end);
            self.enter_error(error);
            return;
        }
        self.steps = Some(Steps { line, parts, results: Vec::new(), calc });
        self.run_statement(approx);
    }

    fn run_statement(&mut self, approx: bool) {
        let Some(mut steps) = self.steps.take() else {
            return;
        };
        let line = steps.line.clone();
        let part = steps.parts[steps.results.len()].clone();
        let (expr, store_target) = split_store_target(&line[part.clone()]);
        self.start_result();
        let (assigned, start, expr) = match expr.split_once('=') {
            Some((name, value)) if steps.calc && VarSlot::parse(name.trim()).is_some() => {
                (Some(name.trim()), part.start + name.len() + 1, value)
            }
            _ => (None, part.start, expr),
        };
        let mut out = match self.evaluate(expr, approx) {
            Ok(out) => out,
            Err(mut error) => {
                error.span = error.span.map(|(from, to)| (from + start, to + start));
                self.enter_error(error);
                return;
            }
        };
        // The quotient alone is stored, and shown: manual, p. 43, 5÷R2→𝑥
        if let Some((quotient, _)) = out.display.split_once(", R=") {
            if store_target.is_some() {
                out.display = quotient.to_string();
            } else {
                // `S⇔D` and `°'"` do nothing while the remainder is shown (manual, p. 44)
                out.real = None;
            }
        }
        steps.results.push(out.display.clone());
        self.show(out);
        if steps.results.len() > 1 {
            self.state.memory.history.pop();
        }
        if !matches!(self.state.mode, CalcMode::Matrix | CalcMode::Vector) {
            self.push_history(&line, &self.last_display.clone());
        }
        self.steps = Some(steps);
        for name in [store_target, assigned].into_iter().flatten() {
            self.store_result(name);
        }
    }

    fn evaluate(&mut self, expr: &str, approx: bool) -> Result<Outcome, CasioError> {
        Ok(match self.state.mode {
            CalcMode::Calculate | CalcMode::Statistics => {
                let setup = self.state.setup.input_output;
                let output = self.output_setup().input_output;
                self.state.setup.input_output = match (approx, self.state.mode) {
                    (false, _) => output,
                    (true, _) if output.is_math_output() || setup.is_math_input() => {
                        InputOutputFormat::MathIDecimalO
                    }
                    (true, _) => InputOutputFormat::LineIDecimalO,
                };
                let out = eval_expression(&mut self.state, expr, None);
                self.state.setup.input_output = setup;
                let out = out?;
                Outcome {
                    display: out.display,
                    decimal: Some(out.value.dec.to_f64()),
                    real: Some(out.value),
                }
            }
            CalcMode::Complex => {
                let out = eval_complex_expression(&mut self.state, expr)?;
                Outcome {
                    display: out.display,
                    decimal: Some(out.value.re.to_f64()),
                    real: None,
                }
            }
            CalcMode::BaseN => {
                let radix = self.state.memory.base_n_radix;
                let out = eval_base_n_expression(&mut self.state, expr, radix, None)?;
                Outcome {
                    display: out.display,
                    decimal: Some(f64::from(out.value)),
                    real: None,
                }
            }
            CalcMode::Matrix => {
                let out = eval_matrix_expression(&mut self.state, expr)?;
                let decimal = match out.value {
                    crate::modes::m04_matrix::MatEvalValue::Scalar(s) => Some(s.to_f64()),
                    crate::modes::m04_matrix::MatEvalValue::Matrix(_) => None,
                };
                Outcome { display: out.display, decimal, real: None }
            }
            CalcMode::Vector => {
                let out = eval_vector_expression(&mut self.state, expr)?;
                let decimal = match out.value {
                    crate::modes::m05_vector::VctEvalValue::Scalar(s) => Some(s.to_f64()),
                    crate::modes::m05_vector::VctEvalValue::Vector(_) => None,
                };
                Outcome { display: out.display, decimal, real: None }
            }
            CalcMode::Verify => {
                let out = eval_verify_expression(&mut self.state, expr)?;
                Outcome { display: out.display.to_string(), decimal: None, real: None }
            }
            // The other modes have no line to calculate
            _ => return Err(CasioError::new(CasioErrorCode::SyntaxError)),
        })
    }

    /// `CALC`: asks for the value of each variable, in Calculate and Complex.
    fn ask_calc_values(&mut self) {
        if !matches!(self.state.mode, CalcMode::Calculate | CalcMode::Complex) {
            return;
        }
        let expression = self.editor.to_expression_string();
        match collect_expression_vars(&expression) {
            Ok(vars) if vars.is_empty() => self.start_line(true, false),
            Ok(vars) => {
                let values = vars.iter().map(|&v| self.variable_text(v)).collect();
                self.screen = ScreenState::CalcPrompt {
                    expression,
                    vars,
                    idx: 0,
                    values,
                    cell_editor: ExprEditor::new(),
                };
            }
            Err(e) => self.enter_error(e),
        }
    }

    pub(super) fn variable_text(&self, slot: VarSlot) -> String {
        let value = self.state.memory.get_var(slot);
        if value.im.is_zero() {
            return value.re_string();
        }
        format_rect_display(ComplexVal::new(value.re, value.im), &self.state.setup)
            .unwrap_or_else(|_| value.re_string())
    }

    /// `M+` and `M−`: works out the line and adds it to `M`, in Calculate and Complex.
    fn add_to_memory(&mut self, op: &'static str) {
        if !matches!(self.state.mode, CalcMode::Calculate | CalcMode::Complex) {
            return;
        }
        let line = if self.editor.is_empty() && self.showing_result {
            "Ans".to_string()
        } else {
            self.editor.to_expression_string()
        };
        // A shown result is added as it is (manual, p. 51): calculating `Ans+1` again gives another
        self.answer_from_history();
        let shown = self.showing_result
            && self.steps.as_ref().is_none_or(Steps::finished)
            && !self.last_display.contains(", ");
        let out = if shown {
            Ok(Outcome {
                display: self.last_display.clone(),
                decimal: self.last_decimal,
                real: self.last_real.clone(),
            })
        } else {
            self.evaluate(split_store_target(&line).0, false)
        };
        let sum = out.and_then(|out| {
            let (value, memory) = (self.state.memory.ans, self.state.memory.independent_m);
            let minus = op != "M+";
            if value.im.is_zero() && memory.im.is_zero() {
                let value_form = value.form;
                let value = stored_to_real(&value);
                let value = if minus { value.neg() } else { value };
                let mut sum = StoredScalar::from_real(&stored_to_real(&memory).add_stored(&value)?)?;
                if matches!(value_form, StoredForm::Decimal | StoredForm::Sexagesimal) {
                    sum.form = StoredForm::Decimal;
                }
                return Ok((out, sum));
            }
            let add = |m: Dec24, v: Dec24| {
                let sum = if minus { m.sub(v) } else { m.add(v) };
                sum.and_then(Dec24::round_casio_15)
            };
            let sum = (add(memory.re, value.re)?, add(memory.im, value.im)?);
            Ok((out, StoredScalar::from_complex_dec(sum.0, sum.1)))
        });
        match sum {
            Ok((out, sum)) => {
                self.state.memory.independent_m = sum;
                self.start_result();
                self.show(out);
                self.memory_op = op;
                self.push_history(&line, &self.last_display.clone());
            }
            Err(e) => self.enter_error(e),
        }
    }

    // --- Mode 4: Matrix wizards ---
    fn handle_matrix_select_slot(&mut self, edit_existing: bool, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::NormalInput;
            return;
        }
        let slot = match digit_key_value(key_id) {
            Some(1) => Some(MatSlot::MatA),
            Some(2) => Some(MatSlot::MatB),
            Some(3) => Some(MatSlot::MatC),
            Some(4) => Some(MatSlot::MatD),
            _ => None,
        };
        if let Some(s) = slot {
            if edit_existing && let Some(existing) = self.state.memory.get_matrix(s).cloned() {
                self.screen = ScreenState::MatrixGrid {
                    slot: s,
                    rows: existing.rows,
                    cols: existing.cols,
                    cells: existing.entries,
                    cursor: 0,
                    cell_editor: ExprEditor::new(),
                };
            } else {
                self.screen = ScreenState::MatrixSelectRows { slot: s };
            }
        } else {
            self.screen = ScreenState::MatrixSelectSlot { edit_existing };
        }
    }

    fn handle_matrix_select_rows(&mut self, slot: MatSlot, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::NormalInput;
            return;
        }
        if let Some(r @ 1..=4) = digit_key_value(key_id) {
            self.screen = ScreenState::MatrixSelectCols { slot, rows: r };
        } else {
            self.screen = ScreenState::MatrixSelectRows { slot };
        }
    }

    fn handle_matrix_select_cols(
        &mut self,
        slot: MatSlot,
        rows: u8,
        key_id: &str,
        action: KeyAction,
    ) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::NormalInput;
            return;
        }
        if let Some(c @ 1..=4) = digit_key_value(key_id) {
            let cells = vec!["0".to_string(); (rows as usize) * (c as usize)];
            self.state.memory.set_matrix(
                slot,
                MatrixData {
                    rows,
                    cols: c,
                    entries: cells.clone(),
                },
            );
            self.screen = ScreenState::MatrixGrid {
                slot,
                rows,
                cols: c,
                cells,
                cursor: 0,
                cell_editor: ExprEditor::new(),
            };
        } else {
            self.screen = ScreenState::MatrixSelectCols { slot, rows };
        }
    }

    // --- Mode 5: Vector wizards ---
    fn handle_vector_select_slot(&mut self, edit_existing: bool, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::NormalInput;
            return;
        }
        let slot = match digit_key_value(key_id) {
            Some(1) => Some(VctSlot::VctA),
            Some(2) => Some(VctSlot::VctB),
            Some(3) => Some(VctSlot::VctC),
            Some(4) => Some(VctSlot::VctD),
            _ => None,
        };
        if let Some(s) = slot {
            if edit_existing && let Some(existing) = self.state.memory.get_vector(s).cloned() {
                self.screen = ScreenState::VectorGrid {
                    slot: s,
                    dim: existing.dim,
                    cells: existing.entries,
                    cursor: 0,
                    cell_editor: ExprEditor::new(),
                };
            } else {
                self.screen = ScreenState::VectorSelectDim { slot: s };
            }
        } else {
            self.screen = ScreenState::VectorSelectSlot { edit_existing };
        }
    }

    fn handle_vector_select_dim(&mut self, slot: VctSlot, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::NormalInput;
            return;
        }
        if let Some(dim @ 2..=3) = digit_key_value(key_id) {
            let cells = vec!["0".to_string(); dim as usize];
            self.state.memory.set_vector(
                slot,
                VectorData {
                    dim,
                    entries: cells.clone(),
                },
            );
            self.screen = ScreenState::VectorGrid {
                slot,
                dim,
                cells,
                cursor: 0,
                cell_editor: ExprEditor::new(),
            };
        } else {
            self.screen = ScreenState::VectorSelectDim { slot };
        }
    }

    // --- Mode 6: Statistics wizards ---
    fn handle_stat_select_type(&mut self, page: u8, key_id: &str, action: KeyAction) {
        match action {
            KeyAction::Down => {
                self.screen = ScreenState::StatSelectType { page: 1 - page };
                return;
            }
            KeyAction::Up => {
                self.screen = ScreenState::StatSelectType { page: 1 - page };
                return;
            }
            KeyAction::Ac => {
                self.screen = ScreenState::NormalInput;
                return;
            }
            _ => {}
        }
        let chosen = digit_key_value(key_id)
            .filter(|d| (1..=4).contains(d))
            .and_then(|d| STAT_TYPES.get(usize::from(page * 4 + d - 1)));
        if let Some((stat_type, _)) = chosen {
            self.state.memory.stat_type = Some(*stat_type);
            self.state.memory.stat_rows.clear();
            self.screen = ScreenState::StatTable {
                stat_type: *stat_type,
                rows: Vec::new(),
                row_idx: 0,
                col_idx: 0,
                top: 0,
                cell_editor: ExprEditor::new(),
            };
        } else {
            self.screen = ScreenState::StatSelectType { page };
        }
    }

    // --- Mode 7: Distribution wizards ---
    fn handle_dist_select_type(&mut self, page: u8, key_id: &str, action: KeyAction) {
        match action {
            KeyAction::Down | KeyAction::Up => {
                self.screen = ScreenState::DistSelectType { page: 1 - page };
                return;
            }
            KeyAction::Ac => {
                self.screen = ScreenState::NormalInput;
                return;
            }
            _ => {}
        }
        let chosen = digit_key_value(key_id)
            .filter(|d| (1..=4).contains(d))
            .and_then(|d| DIST_TYPES.get(usize::from(page * 4 + d - 1)).copied());
        self.screen = match chosen {
            None => ScreenState::DistSelectType { page },
            Some(dt @ (DistType::NormalPd | DistType::NormalCd | DistType::InverseNormal)) => {
                param_form(dt, None)
            }
            Some(dt) => ScreenState::DistListOrVar { dist_type: dt },
        };
    }

    fn handle_dist_list_or_var(&mut self, dist_type: DistType, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::DistSelectType { page: 0 };
            return;
        }
        match digit_key_value(key_id) {
            Some(1) => {
                self.screen = ScreenState::DistListEditor {
                    dist_type,
                    items: Vec::new(),
                    probs: Vec::new(),
                    row: 0,
                    col: 0,
                    top: 0,
                    cell_editor: ExprEditor::new(),
                };
            }
            Some(2) => self.screen = param_form(dist_type, None),
            _ => self.screen = ScreenState::DistListOrVar { dist_type },
        }
    }

    // --- Mode 8: Table wizards ---
    fn handle_table_input_fx(&mut self, mut editor: ExprEditor, action: KeyAction) {
        match action {
            KeyAction::Execute => {
                let fx = editor.to_expression_string();
                if self.state.setup.table_mode == TableMode::DualFxGx {
                    self.screen = ScreenState::TableInputGx {
                        fx,
                        editor: ExprEditor::new(),
                    };
                } else {
                    self.screen = ScreenState::TableRangeForm {
                        fx,
                        gx: None,
                        values: ["1".into(), "5".into(), "1".into()],
                        idx: 0,
                        committed_all: false,
                        cell_editor: ExprEditor::new(),
                    };
                }
            }
            other => {
                apply_expr_edit(
                    &mut editor,
                    other,
                    self.state.is_math_input(),
                );
                self.screen = ScreenState::TableInputFx { editor };
            }
        }
    }

    fn handle_table_input_gx(&mut self, fx: String, mut editor: ExprEditor, action: KeyAction) {
        match action {
            KeyAction::Execute => {
                let gx_raw = editor.to_expression_string();
                let gx = if gx_raw.trim().is_empty() {
                    None
                } else {
                    Some(gx_raw)
                };
                self.screen = ScreenState::TableRangeForm {
                    fx,
                    gx,
                    values: ["1".into(), "5".into(), "1".into()],
                    idx: 0,
                    committed_all: false,
                    cell_editor: ExprEditor::new(),
                };
            }
            other => {
                apply_expr_edit(
                    &mut editor,
                    other,
                    self.state.is_math_input(),
                );
                self.screen = ScreenState::TableInputGx { fx, editor };
            }
        }
    }

    // --- Mode 9: Equation/Func wizards ---
    fn handle_eqn_select_type(&mut self, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::NormalInput;
            return;
        }
        match digit_key_value(key_id) {
            Some(1) => self.screen = ScreenState::EqnSimulSelectN,
            Some(2) => self.screen = ScreenState::EqnPolySelectDeg,
            _ => self.screen = ScreenState::EqnSelectType,
        }
    }

    fn handle_eqn_simul_select_n(&mut self, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::EqnSelectType;
            return;
        }
        if let Some(n @ 2..=4) = digit_key_value(key_id) {
            let nu = n as usize;
            self.screen = ScreenState::EqnSimulGrid {
                unknowns: nu,
                cells: vec!["0".to_string(); nu * (nu + 1)],
                idx: 0,
                committed_all: false,
                cell_editor: ExprEditor::new(),
            };
        } else {
            self.screen = ScreenState::EqnSimulSelectN;
        }
    }

    fn handle_eqn_poly_select_deg(&mut self, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::EqnSelectType;
            return;
        }
        if let Some(d @ 2..=4) = digit_key_value(key_id) {
            let deg = d as usize;
            self.screen = ScreenState::EqnPolyGrid {
                degree: deg,
                cells: vec!["0".to_string(); deg + 1],
                idx: 0,
                committed_all: false,
                cell_editor: ExprEditor::new(),
            };
        } else {
            self.screen = ScreenState::EqnPolySelectDeg;
        }
    }

    // --- Mode A: Inequality wizards ---
    fn handle_ineq_select_deg(&mut self, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::NormalInput;
            return;
        }
        if let Some(d @ 2..=4) = digit_key_value(key_id) {
            self.screen = ScreenState::IneqSelectOp { degree: d as usize };
        } else {
            self.screen = ScreenState::IneqSelectDeg;
        }
    }

    fn handle_ineq_select_op(&mut self, degree: usize, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::IneqSelectDeg;
            return;
        }
        let op = match digit_key_value(key_id) {
            Some(1) => Some(IneqOp::Gt),
            Some(2) => Some(IneqOp::Lt),
            Some(3) => Some(IneqOp::Ge),
            Some(4) => Some(IneqOp::Le),
            _ => None,
        };
        if let Some(op) = op {
            self.screen = ScreenState::IneqGrid {
                degree,
                op,
                cells: vec!["0".to_string(); degree + 1],
                idx: 0,
                committed_all: false,
                cell_editor: ExprEditor::new(),
            };
        } else {
            self.screen = ScreenState::IneqSelectOp { degree };
        }
    }

    // --- Mode C: Ratio wizards ---
    fn handle_ratio_select_type(&mut self, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::NormalInput;
            return;
        }
        match digit_key_value(key_id) {
            Some(1) => {
                self.screen = ScreenState::RatioGrid {
                    ratio_type: RatioType::UnknownC,
                    cells: ["0".into(), "0".into(), "0".into()],
                    idx: 0,
                    committed_all: false,
                    cell_editor: ExprEditor::new(),
                };
            }
            Some(2) => {
                self.screen = ScreenState::RatioGrid {
                    ratio_type: RatioType::UnknownD,
                    cells: ["0".into(), "0".into(), "0".into()],
                    idx: 0,
                    committed_all: false,
                    cell_editor: ExprEditor::new(),
                };
            }
            _ => self.screen = ScreenState::RatioSelectType,
        }
    }

    /// A variable on the `RECALL` screen (manual, p. 49): always in Norm 1, cut off after ten
    /// characters, with `⌟` and `√(` for what was stored as a fraction or root.
    fn recall_text(&self, value: &StoredScalar) -> String {
        let setup = SetupState {
            number_format: NumberFormat::Norm1,
            engineer_symbol: false,
            digit_separator: false,
            ..self.state.setup.clone()
        };
        let linear = match value.form {
            StoredForm::Fraction(r) if !r.is_integer() => Some(format!("{}⌟{}", r.num(), r.den())),
            StoredForm::Root { .. } => value
                .exact()
                .and_then(|exact| exact.format_matho(setup.fraction_result))
                .map(|text| linear_roots(&text)),
            StoredForm::Sexagesimal => format_sexagesimal(value.re, &setup).ok(),
            _ => None,
        };
        if let Some(text) = linear
            && text.trim_start_matches('-').chars().count() <= RECALL_WIDTH
        {
            return text;
        }
        let decimal = format_decimal(value.re, &setup).unwrap_or_else(|_| value.re_string());
        let (number, power) = decimal.split_once("×10^").map_or((decimal.as_str(), None), |(n, p)| (n, Some(p)));
        // `×10` takes two of the ten characters
        let room = RECALL_WIDTH - power.map_or(0, |p| p.len() + 2);
        let sign = usize::from(number.starts_with('-'));
        let number: String = number.chars().take(sign + room).collect();
        let number = number.trim_end_matches(['.', ',']);
        match power {
            Some(power) => format!("{number}×10^{power}"),
            None => number.to_string(),
        }
    }

    fn handle_recall_screen(&mut self, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::NormalInput;
            return;
        }
        if let Some(name) = sto_key_target(key_id)
            && self.variable(name).is_some()
        {
            // It is calculated, and becomes `Ans`: manual, p. 47
            self.screen = ScreenState::NormalInput;
            self.editor.set_text(name, self.state.line_syntax());
            self.start_line(false, false);
        } else {
            self.screen = ScreenState::RecallScreen;
        }
    }
}

/// `(√6+2√3)/2` on one line: `(√(6)+2√(3))⌟2`.
fn linear_roots(text: &str) -> String {
    let mut out = String::new();
    let mut in_root = false;
    for c in text.chars() {
        if in_root && !c.is_ascii_digit() {
            out.push(')');
            in_root = false;
        }
        match c {
            '√' => {
                out.push_str("√(");
                in_root = true;
            }
            '/' => out.push('⌟'),
            _ => out.push(c),
        }
    }
    if in_root {
        out.push(')');
    }
    out
}

/// Characters of a value on the `RECALL` screen.
const RECALL_WIDTH: usize = 10;

/// Dots on a line, in a character, in a small `×10` and in a digit of its exponent.
const LCD_WIDTH: usize = 192;
const CELL_WIDTH: usize = 11;
const POWER_OF_TEN_WIDTH: usize = 24;
const EXPONENT_CELL_WIDTH: usize = 9;
/// Dots a wide result moves by at each press: `45-eqn2-x2-surd-overflow-right.png`.
const SCROLL_STEP: usize = 8;

/// Typed right after a result, these work on `Ans`; anything else starts a new expression.
const ANS_OPERATORS: [&str; 20] = [
    "+", "-", "×", "÷", "²", "³", "⁻¹", "÷R", "•", " and ", " or ", " xor ", " xnor ", "▶r∠θ", "▶a+bi",
    "x̂", "ŷ", "x̂₁", "x̂₂", "▸t",
];

/// Separates an expression from its store target on the input line (`3+5→A`).
const STORE_ARROW: char = '→';

/// Statements of a line: the text between the `:` marks.
fn statements(line: &str) -> Vec<Range<usize>> {
    let ends = line.match_indices(':').map(|(i, _)| i).chain([line.len()]);
    let mut start = 0;
    ends.map(|end| std::mem::replace(&mut start, end + 1)..end).collect()
}

fn split_store_target(line: &str) -> (&str, Option<&str>) {
    match line.rsplit_once(STORE_ARROW) {
        Some((expr, name)) if name == "M" || VarSlot::parse(name).is_some() => (expr, Some(name)),
        _ => (line, None),
    }
}

/// Variable named by the key pressed after `STO`.
pub(super) fn sto_key_target(key_id: &str) -> Option<&'static str> {
    match key_id {
        "KEY_NEG" => Some("A"),
        "KEY_DMS" => Some("B"),
        "KEY_INV" => Some("C"),
        "KEY_SIN" => Some("D"),
        "KEY_COS" => Some("E"),
        "KEY_TAN" => Some("F"),
        "KEY_X" | "KEY_LPAREN" => Some("x"),
        "KEY_RPAREN" => Some("y"),
        "KEY_SD" => Some("z"),
        "KEY_MPLUS" => Some("M"),
        _ => None,
    }
}

pub(super) fn apply_expr_edit(editor: &mut ExprEditor, action: KeyAction, math_input: bool) {
    editor.begin_key(&action, math_input);
    match action {
        KeyAction::InsertText(t) => editor.insert_key(t, math_input),
        KeyAction::InsertVar(slot) => editor.insert_var(slot),
        KeyAction::InsertTemplate(k) => editor.insert_template(k, math_input),
        KeyAction::Del => editor.delete_back(),
        KeyAction::Left => editor.move_left(),
        KeyAction::Right => editor.move_right(),
        KeyAction::JumpLeft => editor.jump_left(),
        KeyAction::JumpRight => editor.jump_right(),
        KeyAction::Up => {
            editor.move_up_slot();
        }
        KeyAction::Down => {
            editor.move_down_slot();
        }
        KeyAction::ToggleIns => editor.toggle_ins(math_input),
        KeyAction::Undo => editor.undo(),
        KeyAction::Ac => editor.clear(),
        _ => {}
    }
}

/// Variables of an equation in the order they appear; `Variable ERROR` if there is none.
fn equation_vars(equation: &str) -> Result<Vec<VarSlot>, CasioError> {
    let prog = parse_program(equation)?;
    if prog.statements.len() != 1 {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    }
    let mut vars = Vec::new();
    match prog.statements[0] {
        Statement::Expr(id) => collect_vars(&prog.arena, id, &mut vars),
        Statement::Equation { lhs, rhs, .. } => {
            collect_vars(&prog.arena, lhs, &mut vars);
            collect_vars(&prog.arena, rhs, &mut vars);
        }
    }
    if vars.is_empty() {
        return Err(CasioError::new(CasioErrorCode::VariableError));
    }
    Ok(vars)
}

fn collect_vars(arena: &ExprArena, id: ExprId, out: &mut Vec<VarSlot>) {
    let Some(node) = arena.get(id) else {
        return;
    };
    match node {
        ExprNode::Var { slot, .. } => {
            if !out.contains(slot) {
                out.push(*slot);
            }
        }
        ExprNode::Unary { operand, .. }
        | ExprNode::Postfix { operand, .. }
        | ExprNode::Conv { operand, .. } => collect_vars(arena, *operand, out),
        ExprNode::Binary { lhs, rhs, .. } => {
            collect_vars(arena, *lhs, out);
            collect_vars(arena, *rhs, out);
        }
        ExprNode::Call { args, .. } => {
            for &a in args {
                collect_vars(arena, a, out);
            }
        }
        _ => {}
    }
}

fn collect_expression_vars(expr: &str) -> Result<Vec<VarSlot>, CasioError> {
    let prog = parse_program(expr)?;
    let mut vars = Vec::new();
    for stmt in &prog.statements {
        match stmt {
            Statement::Expr(id) => collect_vars(&prog.arena, *id, &mut vars),
            Statement::Equation { rhs, .. } => collect_vars(&prog.arena, *rhs, &mut vars),
        }
    }
    Ok(vars)
}

fn format_eng_shifted(
    dec: Dec24,
    eng_exp: i32,
    setup: &crate::state::SetupState,
) -> Option<String> {
    let rounded = dec.round_sig_figs(10).ok()?;
    let scaled = Dec24::from_i128_exp(rounded.mantissa(), (rounded.exp() as i32) - eng_exp).ok()?;
    let dec_char = match setup.decimal_mark {
        DecimalMark::Dot => '.',
        DecimalMark::Comma => ',',
    };
    let mut mant = scaled.to_plain_string(10);
    if dec_char == ',' {
        mant = mant.replace('.', ",");
    }
    if setup.engineer_symbol
        && let Some(symbol) = engineer_symbol_suffix(eng_exp)
    {
        return Some(format!("{mant}{symbol}"));
    }
    Some(format!("{mant}×10^{eng_exp}"))
}
