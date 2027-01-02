//! Headless Casio fx-580VN X keystroke-driven calculator engine (`CalcEngine`).
//!
//! Combines `MachineState`, `keymap`, `ExprEditor`, `MenuFsm`, and all 12 mode evaluators
//! into a single deterministic, panic-free state machine consumable by Native, WASM, FFI, and CLI.

use crate::controller::editor::ExprEditor;
use crate::controller::keymap::{
    KeyAction, base_n_hex_digit, digit_key_value, menu_shortcut_to_mode, resolve_action,
    resolve_key_code, resolve_key_spec,
};
use crate::controller::menu_fsm::{
    CalcOptnSubKind, ScreenState, SetupSubKind, initial_screen_for_mode,
};
use crate::formatter::{format_real, sd_toggle_cycle};
use crate::json::JsonValue;
use crate::kernel::arithmetic_ext::{format_prime_factors, prime_factorize};
use crate::kernel::dec24::Dec24;
use crate::kernel::exact_surd::{ExactValue, RealValue};
use crate::modes::m01_calculate::{SpecialOutput, eval_calc, eval_expression, eval_solve};
use crate::modes::m02_complex::eval_complex_expression;
use crate::modes::m03_base_n::{eval_base_n_expression, format_base_n};
use crate::modes::m04_matrix::eval_matrix_expression;
use crate::modes::m05_vector::eval_vector_expression;
use crate::modes::m06_statistics::{StatType, compute_one_var, compute_regression};
use crate::modes::m07_distribution::{
    DistType, MAX_DIST_LIST_LEN, binomial_cd, binomial_pd, inverse_normal, normal_cd, normal_pd,
    poisson_cd, poisson_pd,
};
use crate::modes::m08_table::{TableCell, generate_table};
use crate::modes::m09_equation_func::{SimulSolution, solve_polynomial, solve_simul};
use crate::modes::m10_inequality::{IneqOp, solve_inequality};
use crate::modes::m11_verify::eval_verify_expression;
use crate::modes::m12_ratio::{RatioType, solve_ratio};
use crate::parser::ast::{ExprArena, ExprId, ExprNode};
use crate::parser::parser::{Statement, parse_program};
use crate::ssot::{METRIC_CONVERSIONS, SCIENTIFIC_CONSTANTS};
use crate::state::{MachineState, MatrixData, ResetKind, StoredScalar, VectorData};
use crate::types::{
    AngleUnit, BaseNRadix, CalcMode, CasioError, CasioErrorCode, ComplexFormat, DecimalMark,
    ENGINEER_SYMBOLS, FractionResult, InputOutputFormat, MatSlot, MultiLineFont, NumberFormat,
    ScrollFlags, StatusIndicatorId, TableMode, UiLanguage, VarSlot, VctSlot, VirtualDisplayFrame,
    engineer_symbol_suffix,
};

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
        }
    }

    pub fn reset_all(&mut self) {
        self.state.reset(ResetKind::InitializeAll);
        self.screen = ScreenState::NormalInput;
        self.editor.clear();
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
                self.state.shift_active = false;
                self.state.alpha_active = false;
                self.state.sto_active = false;
                self.last_error = None;
                self.showing_result = false;
                self.eng_exp = None;
                self.history_idx = None;
                self.editor.clear();
                self.screen = ScreenState::NormalInput;
                return Ok(self.display_frame());
            }
            KeyAction::PowerOff => {
                self.state.shift_active = false;
                self.state.alpha_active = false;
                self.state.sto_active = false;
                self.state.memory.clear_matrices();
                self.state.memory.clear_vectors();
                self.state.memory.clear_statistics();
                self.state.memory.clear_distribution();
                self.state.memory.clear_table();
                self.state.memory.clear_history();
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
        match action {
            KeyAction::OpenMenu => {
                self.state.sto_active = false;
                self.last_error = None;
                self.screen = ScreenState::MainMenu;
                return Ok(self.display_frame());
            }
            KeyAction::OpenSetup => {
                self.state.sto_active = false;
                self.last_error = None;
                self.screen = ScreenState::SetupMenu { page: 0 };
                return Ok(self.display_frame());
            }
            KeyAction::OpenReset => {
                self.state.sto_active = false;
                self.last_error = None;
                self.screen = ScreenState::ResetMenu {
                    pending_confirm: None,
                };
                return Ok(self.display_frame());
            }
            _ => {}
        }

        // Route based on current FSM screen
        self.dispatch_on_screen(spec.key_id, action);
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
        if let ScreenState::MultiScreenResult { screens, .. } = &self.screen {
            return screens.clone();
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
                let (expr, cur) = self.editor.flatten_with_cursor();
                let has_hist = !self.state.memory.history.is_empty();
                let up = has_hist && self.history_idx != Some(0);
                let down = self.history_idx.is_some_and(|i| i + 1 < self.state.memory.history.len());
                let horiz = expr.chars().count() > 16;
                (
                    expr,
                    if self.showing_result {
                        vec![self.last_display.clone()]
                    } else {
                        Vec::new()
                    },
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
            ScreenState::MultiScreenResult { screens, index, .. } => {
                let up = *index > 0;
                let down = *index + 1 < screens.len();
                if screens.len() > 1 {
                    indicators.push(StatusIndicatorId::Disp);
                }
                (
                    screens.get(*index).cloned().unwrap_or_default(),
                    screens.clone(),
                    0,
                    None,
                    ScrollFlags {
                        up,
                        down,
                        left: false,
                        right: false,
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
            ScreenState::MainMenu => (
                "MENU".to_string(),
                vec![
                    "1:Calculate  2:Complex  3:Base-N  4:Matrix".to_string(),
                    "5:Vector  6:Statistics  7:Distribution  8:Table".to_string(),
                    "9:Equation/Func  A:Inequality  B:Verify  C:Ratio".to_string(),
                ],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::SetupMenu { page } => {
                let lines = match page {
                    0 => vec![
                        "1:Input/Output".to_string(),
                        "2:Angle Unit".to_string(),
                        "3:Number Format".to_string(),
                        "4:Engineer Symbol".to_string(),
                    ],
                    1 => vec![
                        "1:Fraction Result".to_string(),
                        "2:Complex".to_string(),
                        "3:Statistics".to_string(),
                        "4:Equation/Func".to_string(),
                    ],
                    2 => vec![
                        "1:Table".to_string(),
                        "2:Recurring Dec".to_string(),
                        "3:Decimal Mark".to_string(),
                        "4:Digit Separator".to_string(),
                    ],
                    _ => vec![
                        "1:MultiLine Font".to_string(),
                        "2:Language".to_string(),
                    ],
                };
                (
                    format!("SETUP ({}/4)", page + 1),
                    lines,
                    0,
                    None,
                    ScrollFlags {
                        up: *page > 0,
                        down: *page < 3,
                        left: false,
                        right: false,
                    },
                )
            }
            ScreenState::SetupSubMenu { kind } => {
                let (title, lines) = setup_submenu_lines(*kind);
                (title, lines, 0, None, ScrollFlags::default())
            }
            ScreenState::ResetMenu { pending_confirm } => match pending_confirm {
                None => (
                    "Reset".to_string(),
                    vec![
                        "1:Setup Data".to_string(),
                        "2:Memory".to_string(),
                        "3:Initialize All".to_string(),
                    ],
                    0,
                    None,
                    ScrollFlags::default(),
                ),
                Some(choice) => {
                    let label = match choice {
                        1 => "Reset Setup Data?",
                        2 => "Reset Memory?",
                        _ => "Initialize All?",
                    };
                    (
                        label.to_string(),
                        vec!["[=]:Yes".to_string(), "[AC]:Cancel".to_string()],
                        0,
                        None,
                        ScrollFlags::default(),
                    )
                }
            },
            ScreenState::OptnMenu { page, .. } => {
                let (lines, has_next) = optn_menu_lines(self.state.mode, *page);
                (
                    format!("OPTN ({})", page + 1),
                    lines,
                    0,
                    None,
                    ScrollFlags {
                        up: *page > 0,
                        down: has_next,
                        left: false,
                        right: false,
                    },
                )
            }
            ScreenState::CalcOptnSub { kind, .. } => {
                let (title, lines, up, down) = calc_optn_sub_lines(*kind);
                (
                    title,
                    lines,
                    0,
                    None,
                    ScrollFlags {
                        up,
                        down,
                        left: false,
                        right: false,
                    },
                )
            }
            ScreenState::ConstMenu { category, page } => {
                let (title, lines, up, down) = const_menu_lines(*category, *page);
                (
                    title,
                    lines,
                    0,
                    None,
                    ScrollFlags {
                        up,
                        down,
                        left: false,
                        right: false,
                    },
                )
            }
            ScreenState::ConvMenu { category, page } => {
                let (title, lines, up, down) = conv_menu_lines(*category, *page);
                (
                    title,
                    lines,
                    0,
                    None,
                    ScrollFlags {
                        up,
                        down,
                        left: false,
                        right: false,
                    },
                )
            }
            ScreenState::RecallScreen => {
                let m = &self.state.memory;
                let line1 = format!(
                    "A={}  B={}  C={}",
                    m.get_var(VarSlot::A).re_string(),
                    m.get_var(VarSlot::B).re_string(),
                    m.get_var(VarSlot::C).re_string()
                );
                let line2 = format!(
                    "D={}  E={}  F={}",
                    m.get_var(VarSlot::D).re_string(),
                    m.get_var(VarSlot::E).re_string(),
                    m.get_var(VarSlot::F).re_string()
                );
                let line3 = format!(
                    "x={}  y={}  z={}  M={}",
                    m.get_var(VarSlot::X).re_string(),
                    m.get_var(VarSlot::Y).re_string(),
                    m.get_var(VarSlot::Z).re_string(),
                    m.independent_m.re_string()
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
            } => {
                let var_name = vars.get(*idx).map_or("x", |v| v.name());
                let cur_val = if cell_editor.is_empty() {
                    values.get(*idx).cloned().unwrap_or_else(|| "0".to_string())
                } else {
                    cell_editor.to_expression_string()
                };
                let cur = if cell_editor.is_empty() {
                    cur_val.len()
                } else {
                    cell_editor.cursor_index()
                };
                (
                    cur_val.clone(),
                    vec![expression.clone(), format!("{var_name}? = {cur_val}")],
                    cur,
                    None,
                    ScrollFlags::default(),
                )
            }
            ScreenState::SolvePrompt {
                equation,
                target,
                seed_committed,
                seed_value,
                cell_editor,
            } => {
                let cur_val = if cell_editor.is_empty() {
                    seed_value.clone()
                } else {
                    cell_editor.to_expression_string()
                };
                let hint = if *seed_committed {
                    "Press [=] to Solve"
                } else {
                    "Enter initial value then [=]"
                };
                (
                    cur_val.clone(),
                    vec![
                        equation.clone(),
                        format!("{} = {cur_val}", target.name()),
                        hint.to_string(),
                    ],
                    if cell_editor.is_empty() {
                        cur_val.len()
                    } else {
                        cell_editor.cursor_index()
                    },
                    None,
                    ScrollFlags::default(),
                )
            }
            ScreenState::MatrixSelectSlot { edit_existing } => (
                if *edit_existing {
                    "Edit Matrix"
                } else {
                    "Define Matrix"
                }
                .to_string(),
                vec!["1:MatA  2:MatB".to_string(), "3:MatC  4:MatD".to_string()],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::MatrixSelectRows { slot } => (
                format!("{} Number of Rows?", slot.name()),
                vec!["Select 1~4".to_string()],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::MatrixSelectCols { slot, rows } => (
                format!("{} ({rows}×?) Columns?", slot.name()),
                vec!["Select 1~4".to_string()],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::MatrixGrid {
                slot,
                rows,
                cols,
                cells,
                cursor,
                cell_editor,
            } => {
                let r = (*cursor / usize::from(*cols)) + 1;
                let c = (*cursor % usize::from(*cols)) + 1;
                let val = if cell_editor.is_empty() {
                    cells.get(*cursor).cloned().unwrap_or_else(|| "0".to_string())
                } else {
                    cell_editor.to_expression_string()
                };
                let mut lines = vec![format!("{} ({rows}×{cols}) [{r},{c}] = {val}", slot.name())];
                for ri in 0..usize::from(*rows) {
                    let start = ri * usize::from(*cols);
                    let end = (start + usize::from(*cols)).min(cells.len());
                    lines.push(format!("[{}]", cells[start..end].join(", ")));
                }
                (
                    val,
                    lines,
                    cell_editor.cursor_index(),
                    None,
                    ScrollFlags::default(),
                )
            }
            ScreenState::VectorSelectSlot { edit_existing } => (
                if *edit_existing {
                    "Edit Vector"
                } else {
                    "Define Vector"
                }
                .to_string(),
                vec!["1:VctA  2:VctB".to_string(), "3:VctC  4:VctD".to_string()],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::VectorSelectDim { slot } => (
                format!("{} Dimension?", slot.name()),
                vec!["Select 2~3".to_string()],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::VectorGrid {
                slot,
                dim,
                cells,
                cursor,
                cell_editor,
            } => {
                let val = if cell_editor.is_empty() {
                    cells.get(*cursor).cloned().unwrap_or_else(|| "0".to_string())
                } else {
                    cell_editor.to_expression_string()
                };
                (
                    val.clone(),
                    vec![
                        format!("{} ({dim}D) [{}] = {val}", slot.name(), cursor + 1),
                        format!("[{}]", cells.join(", ")),
                    ],
                    cell_editor.cursor_index(),
                    None,
                    ScrollFlags::default(),
                )
            }
            ScreenState::StatSelectType { page } => {
                let lines = if *page == 0 {
                    vec![
                        "1:1-Variable".to_string(),
                        "2:y=a+bx".to_string(),
                        "3:y=a+bx+cx²".to_string(),
                        "4:y=a+b·ln(x)".to_string(),
                    ]
                } else {
                    vec![
                        "1:y=a·e^(bx)".to_string(),
                        "2:y=a·b^x".to_string(),
                        "3:y=a·x^b".to_string(),
                        "4:y=a+b/x".to_string(),
                    ]
                };
                (
                    format!("Statistics ({}/2)", page + 1),
                    lines,
                    0,
                    None,
                    ScrollFlags {
                        up: *page > 0,
                        down: *page == 0,
                        left: false,
                        right: false,
                    },
                )
            }
            ScreenState::StatTable {
                stat_type,
                rows,
                row_idx,
                col_idx,
                cell_editor,
            } => {
                let col_name = match col_idx {
                    0 => "x",
                    1 => "y",
                    _ => "Freq",
                };
                let cur_val = if cell_editor.is_empty() {
                    rows.get(*row_idx)
                        .map(|r| match col_idx {
                            0 => r.0.clone(),
                            1 => r.1.clone(),
                            _ => r.2.clone(),
                        })
                        .unwrap_or_default()
                } else {
                    cell_editor.to_expression_string()
                };
                (
                    cur_val.clone(),
                    vec![
                        format!("Stat {:?} ({} rows)", stat_type, rows.len()),
                        format!("Row {} [{col_name}] = {cur_val}", row_idx + 1),
                    ],
                    cell_editor.cursor_index(),
                    None,
                    ScrollFlags {
                        up: *row_idx > 0,
                        down: *row_idx + 1 < rows.len(),
                        left: *col_idx > 0,
                        right: true,
                    },
                )
            }
            ScreenState::DistSelectType { page } => {
                let lines = if *page == 0 {
                    vec![
                        "1:Normal PD".to_string(),
                        "2:Normal CD".to_string(),
                        "3:Inverse Normal".to_string(),
                        "4:Binomial PD".to_string(),
                    ]
                } else {
                    vec![
                        "1:Binomial CD".to_string(),
                        "2:Poisson PD".to_string(),
                        "3:Poisson CD".to_string(),
                    ]
                };
                (
                    format!("Distribution ({}/2)", page + 1),
                    lines,
                    0,
                    None,
                    ScrollFlags {
                        up: *page > 0,
                        down: *page == 0,
                        left: false,
                        right: false,
                    },
                )
            }
            ScreenState::DistListOrVar { dist_type } => (
                format!("{dist_type:?}"),
                vec!["1:List".to_string(), "2:Variable".to_string()],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::DistListEditor {
                dist_type,
                items,
                cell_editor,
            } => {
                let cur = cell_editor.to_expression_string();
                (
                    cur.clone(),
                    vec![
                        format!("{dist_type:?} List ({} items)", items.len()),
                        format!("x[{}] = {cur}", items.len() + 1),
                    ],
                    cell_editor.cursor_index(),
                    None,
                    ScrollFlags::default(),
                )
            }
            ScreenState::DistParamForm {
                dist_type,
                field_names,
                values,
                idx,
                cell_editor,
                ..
            } => {
                let cur_val = if cell_editor.is_empty() {
                    values.get(*idx).cloned().unwrap_or_default()
                } else {
                    cell_editor.to_expression_string()
                };
                let mut lines = vec![format!("{dist_type:?}")];
                for (i, &name) in field_names.iter().enumerate() {
                    let v = if i == *idx && !cell_editor.is_empty() {
                        &cur_val
                    } else {
                        values.get(i).map_or("", String::as_str)
                    };
                    let mark = if i == *idx { ">" } else { " " };
                    lines.push(format!("{mark}{name} = {v}"));
                }
                (
                    cur_val,
                    lines,
                    cell_editor.cursor_index(),
                    None,
                    ScrollFlags::default(),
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
            ScreenState::TableRangeForm {
                values,
                idx,
                cell_editor,
                ..
            } => {
                let cur_val = if cell_editor.is_empty() {
                    values.get(*idx).cloned().unwrap_or_default()
                } else {
                    cell_editor.to_expression_string()
                };
                let labels = ["Start", "End", "Step"];
                let mut lines = vec!["Table Range".to_string()];
                for (i, &lbl) in labels.iter().enumerate() {
                    let v = if i == *idx && !cell_editor.is_empty() {
                        cur_val.as_str()
                    } else {
                        values[i].as_str()
                    };
                    let mark = if i == *idx { ">" } else { " " };
                    lines.push(format!("{mark}{lbl} = {v}"));
                }
                (
                    cur_val,
                    lines,
                    cell_editor.cursor_index(),
                    None,
                    ScrollFlags::default(),
                )
            }
            ScreenState::EqnSelectType => (
                "Equation/Func".to_string(),
                vec!["1:Simul Equation".to_string(), "2:Polynomial".to_string()],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::EqnSimulSelectN => (
                "Simul Equation".to_string(),
                vec!["Number of Unknowns? Select 2~4".to_string()],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::EqnSimulGrid {
                unknowns,
                cells,
                idx,
                cell_editor,
                ..
            } => {
                let stride = *unknowns + 1;
                let row = (*idx / stride) + 1;
                let col = (*idx % stride) + 1;
                let val = if cell_editor.is_empty() {
                    cells.get(*idx).cloned().unwrap_or_else(|| "0".to_string())
                } else {
                    cell_editor.to_expression_string()
                };
                (
                    val.clone(),
                    vec![format!("Simul {unknowns}×{unknowns} [{row},{col}] = {val}")],
                    cell_editor.cursor_index(),
                    None,
                    ScrollFlags::default(),
                )
            }
            ScreenState::EqnPolySelectDeg => (
                "Polynomial".to_string(),
                vec!["Polynomial Degree? Select 2~4".to_string()],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::EqnPolyGrid {
                degree,
                cells,
                idx,
                cell_editor,
                ..
            } => {
                let val = if cell_editor.is_empty() {
                    cells.get(*idx).cloned().unwrap_or_else(|| "0".to_string())
                } else {
                    cell_editor.to_expression_string()
                };
                let coeff_names = ["a", "b", "c", "d", "e"];
                let cname = coeff_names.get(*idx).copied().unwrap_or("?");
                (
                    val.clone(),
                    vec![
                        format!("Poly deg {degree}: {cname} = {val}"),
                        format!("[{}]", cells.join(", ")),
                    ],
                    cell_editor.cursor_index(),
                    None,
                    ScrollFlags::default(),
                )
            }
            ScreenState::IneqSelectDeg => (
                "Inequality".to_string(),
                vec!["Polynomial Degree? Select 2~4".to_string()],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::IneqSelectOp { degree } => (
                format!("Inequality deg {degree}"),
                vec![
                    "1: P(x) > 0".to_string(),
                    "2: P(x) < 0".to_string(),
                    "3: P(x) ≥ 0".to_string(),
                    "4: P(x) ≤ 0".to_string(),
                ],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::IneqGrid {
                degree,
                op,
                cells,
                idx,
                cell_editor,
                ..
            } => {
                let val = if cell_editor.is_empty() {
                    cells.get(*idx).cloned().unwrap_or_else(|| "0".to_string())
                } else {
                    cell_editor.to_expression_string()
                };
                let coeff_names = ["a", "b", "c", "d", "e"];
                let cname = coeff_names.get(*idx).copied().unwrap_or("?");
                (
                    val.clone(),
                    vec![
                        format!("Ineq deg {degree} ({op:?}): {cname} = {val}"),
                        format!("[{}]", cells.join(", ")),
                    ],
                    cell_editor.cursor_index(),
                    None,
                    ScrollFlags::default(),
                )
            }
            ScreenState::RatioSelectType => (
                "Ratio".to_string(),
                vec!["1: A:B = X:D".to_string(), "2: A:B = C:X".to_string()],
                0,
                None,
                ScrollFlags::default(),
            ),
            ScreenState::RatioGrid {
                ratio_type,
                cells,
                idx,
                cell_editor,
                ..
            } => {
                let labels = match ratio_type {
                    RatioType::UnknownC => ["A", "B", "D"],
                    RatioType::UnknownD => ["A", "B", "C"],
                };
                let val = if cell_editor.is_empty() {
                    cells.get(*idx).cloned().unwrap_or_else(|| "0".to_string())
                } else {
                    cell_editor.to_expression_string()
                };
                (
                    val.clone(),
                    vec![
                        format!("Ratio: {} = {val}", labels.get(*idx).copied().unwrap_or("?")),
                        format!(
                            "{}={}  {}={}  {}={}",
                            labels[0], cells[0], labels[1], cells[1], labels[2], cells[2]
                        ),
                    ],
                    cell_editor.cursor_index(),
                    None,
                    ScrollFlags::default(),
                )
            }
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
        }
    }

    fn enter_error(&mut self, err: CasioError) {
        self.last_error = Some(err.code);
        self.last_display = err.code.as_str().to_string();
        self.showing_result = false;
        self.eng_exp = None;
        self.screen = ScreenState::ErrorScreen {
            code: err.code,
            span: err.span,
        };
    }

    fn dispatch_on_screen(&mut self, key_id: &str, action: KeyAction) {
        let cur_screen = std::mem::replace(&mut self.screen, ScreenState::NormalInput);
        match cur_screen {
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
            ScreenState::MainMenu => {
                if let Some(next_mode) = menu_shortcut_to_mode(key_id) {
                    self.state.switch_mode(next_mode);
                    self.editor.clear();
                    self.showing_result = false;
                    self.last_error = None;
                    self.sd_cycle.clear();
                    self.sd_visited.clear();
                    self.screen = initial_screen_for_mode(next_mode);
                } else if matches!(action, KeyAction::Ac) {
                    self.screen = ScreenState::NormalInput;
                } else {
                    self.screen = ScreenState::MainMenu;
                }
            }
            ScreenState::SetupMenu { page } => self.handle_setup_menu(page, key_id, action),
            ScreenState::SetupSubMenu { kind } => self.handle_setup_submenu(kind, key_id, action),
            ScreenState::ResetMenu { pending_confirm } => {
                self.handle_reset_menu(pending_confirm, key_id, action);
            }
            ScreenState::OptnMenu { page, return_to } => {
                self.handle_optn_menu(page, *return_to, key_id, action);
            }
            ScreenState::CalcOptnSub { kind, return_to } => {
                self.handle_calc_optn_sub(kind, *return_to, key_id, action);
            }
            ScreenState::ConstMenu { category, page } => {
                self.handle_const_menu(category, page, key_id, action);
            }
            ScreenState::ConvMenu { category, page } => {
                self.handle_conv_menu(category, page, key_id, action);
            }
            ScreenState::RecallScreen => self.handle_recall_screen(key_id, action),
            ScreenState::CalcPrompt {
                expression,
                vars,
                idx,
                values,
                cell_editor,
            } => self.handle_calc_prompt(expression, vars, idx, values, cell_editor, action),
            ScreenState::MultiScreenResult {
                screens,
                mut index,
                primary_decimal,
            } => match action {
                KeyAction::Down | KeyAction::Execute => {
                    if index + 1 < screens.len() {
                        index += 1;
                    }
                    self.screen = ScreenState::MultiScreenResult {
                        screens,
                        index,
                        primary_decimal,
                    };
                }
                KeyAction::Up => {
                    index = index.saturating_sub(1);
                    self.screen = ScreenState::MultiScreenResult {
                        screens,
                        index,
                        primary_decimal,
                    };
                }
                KeyAction::Ac => {
                    self.editor.clear();
                    self.showing_result = false;
                    self.screen = ScreenState::NormalInput;
                }
                _ => {
                    self.screen = ScreenState::MultiScreenResult {
                        screens,
                        index,
                        primary_decimal,
                    };
                }
            },
            ScreenState::SolvePrompt {
                equation,
                target,
                seed_committed,
                seed_value,
                cell_editor,
            } => {
                self.handle_solve_prompt(
                    equation,
                    target,
                    seed_committed,
                    seed_value,
                    cell_editor,
                    action,
                );
            }
            ScreenState::MatrixSelectSlot { edit_existing } => {
                self.handle_matrix_select_slot(edit_existing, key_id, action);
            }
            ScreenState::MatrixSelectRows { slot } => {
                self.handle_matrix_select_rows(slot, key_id, action);
            }
            ScreenState::MatrixSelectCols { slot, rows } => {
                self.handle_matrix_select_cols(slot, rows, key_id, action);
            }
            ScreenState::MatrixGrid {
                slot,
                rows,
                cols,
                cells,
                cursor,
                cell_editor,
            } => {
                self.handle_matrix_grid(slot, rows, cols, cells, cursor, cell_editor, action);
            }
            ScreenState::VectorSelectSlot { edit_existing } => {
                self.handle_vector_select_slot(edit_existing, key_id, action);
            }
            ScreenState::VectorSelectDim { slot } => {
                self.handle_vector_select_dim(slot, key_id, action);
            }
            ScreenState::VectorGrid {
                slot,
                dim,
                cells,
                cursor,
                cell_editor,
            } => {
                self.handle_vector_grid(slot, dim, cells, cursor, cell_editor, action);
            }
            ScreenState::StatSelectType { page } => {
                self.handle_stat_select_type(page, key_id, action);
            }
            ScreenState::StatTable {
                stat_type,
                rows,
                row_idx,
                col_idx,
                cell_editor,
            } => {
                self.handle_stat_table(stat_type, rows, row_idx, col_idx, cell_editor, action);
            }
            ScreenState::DistSelectType { page } => {
                self.handle_dist_select_type(page, key_id, action);
            }
            ScreenState::DistListOrVar { dist_type } => {
                self.handle_dist_list_or_var(dist_type, key_id, action);
            }
            ScreenState::DistListEditor {
                dist_type,
                items,
                cell_editor,
            } => {
                self.handle_dist_list_editor(dist_type, items, cell_editor, action);
            }
            ScreenState::DistParamForm {
                dist_type,
                x_list,
                field_names,
                values,
                idx,
                committed_all,
                cell_editor,
            } => {
                self.handle_dist_param_form(
                    dist_type,
                    x_list,
                    field_names,
                    values,
                    idx,
                    committed_all,
                    cell_editor,
                    action,
                );
            }
            ScreenState::TableInputFx { editor } => {
                self.handle_table_input_fx(editor, action);
            }
            ScreenState::TableInputGx { fx, editor } => {
                self.handle_table_input_gx(fx, editor, action);
            }
            ScreenState::TableRangeForm {
                fx,
                gx,
                values,
                idx,
                committed_all,
                cell_editor,
            } => {
                self.handle_table_range_form(
                    fx,
                    gx,
                    values,
                    idx,
                    committed_all,
                    cell_editor,
                    action,
                );
            }
            ScreenState::EqnSelectType => self.handle_eqn_select_type(key_id, action),
            ScreenState::EqnSimulSelectN => self.handle_eqn_simul_select_n(key_id, action),
            ScreenState::EqnSimulGrid {
                unknowns,
                cells,
                idx,
                committed_all,
                cell_editor,
            } => {
                self.handle_eqn_simul_grid(unknowns, cells, idx, committed_all, cell_editor, action);
            }
            ScreenState::EqnPolySelectDeg => self.handle_eqn_poly_select_deg(key_id, action),
            ScreenState::EqnPolyGrid {
                degree,
                cells,
                idx,
                committed_all,
                cell_editor,
            } => {
                self.handle_eqn_poly_grid(degree, cells, idx, committed_all, cell_editor, action);
            }
            ScreenState::IneqSelectDeg => self.handle_ineq_select_deg(key_id, action),
            ScreenState::IneqSelectOp { degree } => {
                self.handle_ineq_select_op(degree, key_id, action);
            }
            ScreenState::IneqGrid {
                degree,
                op,
                cells,
                idx,
                committed_all,
                cell_editor,
            } => {
                self.handle_ineq_grid(degree, op, cells, idx, committed_all, cell_editor, action);
            }
            ScreenState::RatioSelectType => self.handle_ratio_select_type(key_id, action),
            ScreenState::RatioGrid {
                ratio_type,
                cells,
                idx,
                committed_all,
                cell_editor,
            } => {
                self.handle_ratio_grid(ratio_type, cells, idx, committed_all, cell_editor, action);
            }
            ScreenState::NormalInput => self.handle_normal_input(key_id, action),
        }
    }

    fn handle_normal_input(&mut self, key_id: &str, action: KeyAction) {
        self.screen = ScreenState::NormalInput;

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

        match action {
            KeyAction::OpenOptn => {
                self.screen = ScreenState::OptnMenu {
                    page: 0,
                    return_to: Box::new(ScreenState::NormalInput),
                };
            }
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
                self.editor.clear();
                self.showing_result = false;
                self.last_error = None;
                self.sd_cycle.clear();
                self.sd_visited.clear();
                self.eng_exp = None;
                self.history_idx = None;
            }
            KeyAction::Del => {
                self.showing_result = false;
                self.eng_exp = None;
                self.editor.delete_back();
            }
            KeyAction::ToggleIns => {
                self.editor.toggle_overwrite();
            }
            KeyAction::Undo => {
                self.showing_result = false;
                self.editor.undo();
            }
            KeyAction::Up => {
                if !self.editor.move_up_slot() {
                    let len = self.state.memory.history.len();
                    if len > 0 {
                        let next_idx = match self.history_idx {
                            None => len - 1,
                            Some(0) => 0,
                            Some(i) => i - 1,
                        };
                        self.history_idx = Some(next_idx);
                        if let Some(entry) = self.state.memory.history.get(next_idx) {
                            self.editor.set_text(&entry.expression);
                            self.last_display = entry.result_display.clone();
                            self.showing_result = true;
                        }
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
                        if let Some(entry) = self.state.memory.history.get(next_idx) {
                            self.editor.set_text(&entry.expression);
                            self.last_display = entry.result_display.clone();
                            self.showing_result = true;
                        }
                    } else {
                        self.history_idx = None;
                        self.editor.clear();
                        self.showing_result = false;
                    }
                }
            }
            KeyAction::Left => {
                if self.showing_result {
                    self.showing_result = false;
                    self.eng_exp = None;
                    self.editor.jump_right();
                } else {
                    self.editor.move_left();
                }
            }
            KeyAction::Right => {
                if self.showing_result {
                    self.showing_result = false;
                    self.eng_exp = None;
                    self.editor.jump_left();
                } else {
                    self.editor.move_right();
                }
            }
            KeyAction::JumpLeft => {
                self.showing_result = false;
                self.editor.jump_left();
            }
            KeyAction::JumpRight => {
                self.showing_result = false;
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
                        Some(self.state.memory.ans.re)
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
            KeyAction::CalcPrompt => {
                if self.state.mode == CalcMode::Calculate {
                    let expr = self.editor.to_expression_string();
                    match collect_expression_vars(&expr) {
                        Ok(vars) if vars.is_empty() => {
                            self.execute_normal_expression(false);
                        }
                        Ok(vars) => {
                            let values = vars
                                .iter()
                                .map(|&v| self.state.memory.get_var(v).re_string())
                                .collect();
                            self.screen = ScreenState::CalcPrompt {
                                expression: expr,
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
            KeyAction::SolvePrompt => {
                if self.state.mode == CalcMode::Calculate {
                    let eq = self.editor.to_expression_string();
                    match find_first_equation_var(&eq) {
                        Ok(target) => {
                            let cur = self.state.memory.get_var(target).re_string();
                            self.screen = ScreenState::SolvePrompt {
                                equation: eq,
                                target,
                                seed_committed: false,
                                seed_value: cur,
                                cell_editor: ExprEditor::new(),
                            };
                        }
                        Err(e) => self.enter_error(e),
                    }
                }
            }
            KeyAction::MPlus | KeyAction::MMinus => {
                if self.state.mode == CalcMode::Calculate {
                    let line = if self.editor.is_empty() && self.showing_result {
                        self.state.memory.ans.re_string()
                    } else {
                        self.editor.to_expression_string()
                    };
                    let expr = split_store_target(&line).0;
                    match eval_expression(&mut self.state, expr, None) {
                        Ok(out) => {
                            let cur_m = self.state.memory.independent_m.re;
                            let next = if matches!(action, KeyAction::MPlus) {
                                cur_m.add(out.value.dec)
                            } else {
                                cur_m.sub(out.value.dec)
                            };
                            match next.and_then(Dec24::round_casio_15) {
                                Ok(nm) => {
                                    self.state.memory.independent_m = StoredScalar::from_dec(nm);
                                    self.last_display = out.display;
                                    self.last_decimal = Some(out.value.dec.to_f64());
                                    self.last_real = Some(out.value);
                                    self.showing_result = true;
                                }
                                Err(e) => self.enter_error(e),
                            }
                        }
                        Err(e) => self.enter_error(e),
                    }
                }
            }
            KeyAction::Execute | KeyAction::ApproxExecute => {
                let approx = matches!(action, KeyAction::ApproxExecute);
                self.execute_normal_expression(approx);
            }
            KeyAction::InsertTemplate(kind) => {
                if self.showing_result {
                    if matches!(
                        kind,
                        crate::controller::keymap::TemplateKind::Pow
                            | crate::controller::keymap::TemplateKind::Frac
                    ) {
                        self.editor.clear();
                        self.editor.insert_text("Ans");
                    } else {
                        self.editor.clear();
                    }
                    self.showing_result = false;
                    self.eng_exp = None;
                    self.history_idx = None;
                }
                self.editor
                    .insert_template(kind, self.state.setup.input_output.is_math_input());
            }
            KeyAction::InsertVar(slot) => {
                if self.showing_result {
                    self.editor.clear();
                    self.showing_result = false;
                    self.eng_exp = None;
                    self.history_idx = None;
                }
                self.editor.insert_text(slot.name());
            }
            KeyAction::InsertText(text) if !text.is_empty() => {
                if self.showing_result {
                    let continues_ans =
                        matches!(text, "+" | "-" | "×" | "÷" | "²" | "³" | "⁻¹" | "÷R");
                    self.editor.clear();
                    if continues_ans {
                        self.editor.insert_text("Ans");
                    }
                    self.showing_result = false;
                    self.eng_exp = None;
                    self.history_idx = None;
                }
                self.editor.insert_text(text);
            }
            _ => {}
        }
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
            // `RECALL` shows a variable without making it `Ans`
            match self.variable(&line) {
                Some(value) => self.set_variable(name, value),
                None => self.store_result(name),
            }
            return;
        }
        let expr = split_store_target(&line).0;
        self.editor.set_text(&format!("{expr}{STORE_ARROW}{name}"));
        self.execute_normal_expression(false);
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

    fn set_variable(&mut self, name: &str, value: StoredScalar) {
        match VarSlot::parse(name) {
            Some(slot) => self.state.memory.set_var(slot, value),
            None => self.state.memory.independent_m = value,
        }
    }

    fn execute_normal_expression(&mut self, approx_decimal: bool) {
        let line = self.editor.to_expression_string();
        let (expr, store_target) = split_store_target(&line);
        self.showing_result = false;
        self.last_error = None;
        self.sd_cycle.clear();
        self.sd_idx = 0;
        self.sd_visited.clear();
        self.eng_exp = None;

        match self.state.mode {
            CalcMode::Calculate => {
                let prev_io = self.state.setup.input_output;
                if approx_decimal {
                    self.state.setup.input_output = InputOutputFormat::MathIDecimalO;
                }
                let res = eval_expression(&mut self.state, expr, None);
                if approx_decimal {
                    self.state.setup.input_output = prev_io;
                }
                match res {
                    Ok(out) => {
                        self.last_display = out.display.clone();
                        self.last_decimal = Some(out.value.dec.to_f64());
                        self.last_real = Some(out.value.clone());
                        self.mixed_toggle_showing_mixed =
                            self.state.setup.fraction_result == FractionResult::Mixed;
                        self.showing_result = true;
                        self.push_history(&line, &out.display);
                        if let Ok(cycle) = sd_toggle_cycle(&out.value, &self.state.setup) {
                            self.sd_cycle = cycle;
                            self.sd_idx = 0;
                            self.sd_visited = vec![out.display];
                        }
                    }
                    Err(e) => self.enter_error(e),
                }
            }
            CalcMode::Complex => match eval_complex_expression(&mut self.state, expr) {
                Ok(out) => {
                    self.last_display = out.display.clone();
                    self.last_decimal = Some(out.value.re.to_f64());
                    self.last_real = None;
                    self.showing_result = true;
                    self.push_history(&line, &out.display);
                }
                Err(e) => self.enter_error(e),
            },
            CalcMode::BaseN => {
                let radix = self.state.memory.base_n_radix;
                match eval_base_n_expression(&mut self.state, expr, radix, None) {
                    Ok(out) => {
                        self.last_display = out.display.clone();
                        self.last_decimal = Some(f64::from(out.value));
                        self.last_real = None;
                        self.showing_result = true;
                        self.push_history(&line, &out.display);
                    }
                    Err(e) => self.enter_error(e),
                }
            }
            CalcMode::Matrix => match eval_matrix_expression(&mut self.state, expr) {
                Ok(out) => {
                    self.last_display = out.display;
                    self.last_decimal = match out.value {
                        crate::modes::m04_matrix::MatEvalValue::Scalar(s) => Some(s.to_f64()),
                        crate::modes::m04_matrix::MatEvalValue::Matrix(_) => None,
                    };
                    self.showing_result = true;
                }
                Err(e) => self.enter_error(e),
            },
            CalcMode::Vector => match eval_vector_expression(&mut self.state, expr) {
                Ok(out) => {
                    self.last_display = out.display;
                    self.last_decimal = match out.value {
                        crate::modes::m05_vector::VctEvalValue::Scalar(s) => Some(s.to_f64()),
                        crate::modes::m05_vector::VctEvalValue::Vector(_) => None,
                    };
                    self.showing_result = true;
                }
                Err(e) => self.enter_error(e),
            },
            CalcMode::Verify => match eval_verify_expression(&mut self.state, expr) {
                Ok(out) => {
                    self.last_display = out.display.to_string();
                    self.last_decimal = None;
                    self.showing_result = true;
                }
                Err(e) => self.enter_error(e),
            },
            _ => {}
        }
        if let Some(name) = store_target
            && self.showing_result
        {
            self.store_result(name);
        }
    }

    fn handle_setup_menu(&mut self, page: u8, key_id: &str, action: KeyAction) {
        match action {
            KeyAction::Down => {
                self.screen = ScreenState::SetupMenu {
                    page: (page + 1) % 4,
                };
            }
            KeyAction::Up => {
                self.screen = ScreenState::SetupMenu {
                    page: if page == 0 { 3 } else { page - 1 },
                };
            }
            KeyAction::Ac => self.screen = ScreenState::NormalInput,
            _ => {
                if let Some(d) = digit_key_value(key_id) {
                    let sub = match (page, d) {
                        (0, 1) => Some(SetupSubKind::InputOutput),
                        (0, 2) => Some(SetupSubKind::AngleUnit),
                        (0, 3) => Some(SetupSubKind::NumberFormat),
                        (0, 4) => Some(SetupSubKind::EngineerSymbol),
                        (1, 1) => Some(SetupSubKind::FractionResult),
                        (1, 2) => Some(SetupSubKind::ComplexFormat),
                        (1, 3) => Some(SetupSubKind::StatFreq),
                        (1, 4) => Some(SetupSubKind::EqnComplexRoots),
                        (2, 1) => Some(SetupSubKind::TableMode),
                        (2, 2) => Some(SetupSubKind::RecurringDec),
                        (2, 3) => Some(SetupSubKind::DecimalMark),
                        (2, 4) => Some(SetupSubKind::DigitSeparator),
                        (3, 1) => Some(SetupSubKind::MultiLineFont),
                        (3, 2) => Some(SetupSubKind::Language),
                        _ => None,
                    };
                    self.screen = match sub {
                        Some(kind) => ScreenState::SetupSubMenu { kind },
                        None => ScreenState::SetupMenu { page },
                    };
                } else {
                    self.screen = ScreenState::SetupMenu { page };
                }
            }
        }
    }

    fn handle_setup_submenu(&mut self, kind: SetupSubKind, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::NormalInput;
            return;
        }
        let Some(d) = digit_key_value(key_id) else {
            self.screen = ScreenState::SetupSubMenu { kind };
            return;
        };
        let mut done = true;
        match kind {
            SetupSubKind::InputOutput => match d {
                1 => self.state.setup.input_output = InputOutputFormat::MathIMathO,
                2 => self.state.setup.input_output = InputOutputFormat::MathIDecimalO,
                3 => self.state.setup.input_output = InputOutputFormat::LineILineO,
                4 => self.state.setup.input_output = InputOutputFormat::LineIDecimalO,
                _ => done = false,
            },
            SetupSubKind::AngleUnit => match d {
                1 => self.state.setup.angle_unit = AngleUnit::Degree,
                2 => self.state.setup.angle_unit = AngleUnit::Radian,
                3 => self.state.setup.angle_unit = AngleUnit::Gradian,
                _ => done = false,
            },
            SetupSubKind::NumberFormat => {
                match d {
                    1 => {
                        self.screen = ScreenState::SetupSubMenu {
                            kind: SetupSubKind::NumberFormatFix,
                        };
                        return;
                    }
                    2 => {
                        self.screen = ScreenState::SetupSubMenu {
                            kind: SetupSubKind::NumberFormatSci,
                        };
                        return;
                    }
                    3 => {
                        self.screen = ScreenState::SetupSubMenu {
                            kind: SetupSubKind::NumberFormatNorm,
                        };
                        return;
                    }
                    _ => done = false,
                }
            }
            SetupSubKind::NumberFormatFix => {
                if d <= 9 {
                    self.state.setup.number_format = NumberFormat::Fix(d);
                } else {
                    done = false;
                }
            }
            SetupSubKind::NumberFormatSci => {
                if d <= 9 {
                    self.state.setup.number_format = NumberFormat::Sci(d);
                } else {
                    done = false;
                }
            }
            SetupSubKind::NumberFormatNorm => match d {
                1 => self.state.setup.number_format = NumberFormat::Norm1,
                2 => self.state.setup.number_format = NumberFormat::Norm2,
                _ => done = false,
            },
            SetupSubKind::EngineerSymbol => match d {
                1 => self.state.setup.engineer_symbol = true,
                2 => self.state.setup.engineer_symbol = false,
                _ => done = false,
            },
            SetupSubKind::FractionResult => match d {
                1 => self.state.setup.fraction_result = FractionResult::Mixed,
                2 => self.state.setup.fraction_result = FractionResult::Improper,
                _ => done = false,
            },
            SetupSubKind::ComplexFormat => match d {
                1 => self.state.setup.complex_format = ComplexFormat::Rectangular,
                2 => self.state.setup.complex_format = ComplexFormat::Polar,
                _ => done = false,
            },
            SetupSubKind::StatFreq => match d {
                1 => self.state.setup.stat_freq = true,
                2 => self.state.setup.stat_freq = false,
                _ => done = false,
            },
            SetupSubKind::EqnComplexRoots => match d {
                1 => self.state.setup.eqn_complex_roots = true,
                2 => self.state.setup.eqn_complex_roots = false,
                _ => done = false,
            },
            SetupSubKind::TableMode => match d {
                1 => self.state.setup.table_mode = TableMode::SingleFx,
                2 => self.state.setup.table_mode = TableMode::DualFxGx,
                _ => done = false,
            },
            SetupSubKind::RecurringDec => match d {
                1 => self.state.setup.recurring_dec = true,
                2 => self.state.setup.recurring_dec = false,
                _ => done = false,
            },
            SetupSubKind::DecimalMark => match d {
                1 => self.state.setup.decimal_mark = DecimalMark::Dot,
                2 => self.state.setup.decimal_mark = DecimalMark::Comma,
                _ => done = false,
            },
            SetupSubKind::DigitSeparator => match d {
                1 => self.state.setup.digit_separator = true,
                2 => self.state.setup.digit_separator = false,
                _ => done = false,
            },
            SetupSubKind::MultiLineFont => match d {
                1 => self.state.setup.multiline_font = MultiLineFont::Normal,
                2 => self.state.setup.multiline_font = MultiLineFont::Small,
                _ => done = false,
            },
            SetupSubKind::Language => match d {
                1 => self.state.setup.language = UiLanguage::English,
                2 => self.state.setup.language = UiLanguage::Vietnamese,
                _ => done = false,
            },
        }
        self.screen = if done {
            ScreenState::NormalInput
        } else {
            ScreenState::SetupSubMenu { kind }
        };
    }

    fn handle_reset_menu(&mut self, pending: Option<u8>, key_id: &str, action: KeyAction) {
        match (pending, action) {
            (_, KeyAction::Ac) => self.screen = ScreenState::NormalInput,
            (None, _) => {
                if let Some(d @ 1..=3) = digit_key_value(key_id) {
                    self.screen = ScreenState::ResetMenu {
                        pending_confirm: Some(d),
                    };
                } else {
                    self.screen = ScreenState::ResetMenu {
                        pending_confirm: None,
                    };
                }
            }
            (Some(choice), KeyAction::Execute) => {
                match choice {
                    1 => self.state.reset(ResetKind::SetupData),
                    2 => self.state.reset(ResetKind::Memory),
                    _ => self.reset_all(),
                }
                self.screen = ScreenState::NormalInput;
            }
            (Some(choice), _) => {
                self.screen = ScreenState::ResetMenu {
                    pending_confirm: Some(choice),
                };
            }
        }
    }

    fn handle_optn_menu(
        &mut self,
        page: u8,
        return_to: ScreenState,
        key_id: &str,
        action: KeyAction,
    ) {
        match action {
            KeyAction::Down => {
                self.screen = ScreenState::OptnMenu {
                    page: page.saturating_add(1),
                    return_to: Box::new(return_to),
                };
                return;
            }
            KeyAction::Up => {
                self.screen = ScreenState::OptnMenu {
                    page: page.saturating_sub(1),
                    return_to: Box::new(return_to),
                };
                return;
            }
            KeyAction::Ac => {
                self.screen = return_to;
                return;
            }
            _ => {}
        }

        let Some(d) = digit_key_value(key_id) else {
            self.screen = ScreenState::OptnMenu {
                page,
                return_to: Box::new(return_to),
            };
            return;
        };

        if self.state.mode == CalcMode::Calculate {
            match (page, d) {
                (0, 1) => {
                    self.screen = ScreenState::CalcOptnSub {
                        kind: CalcOptnSubKind::Hyperbolic,
                        return_to: Box::new(return_to),
                    };
                }
                (0, 2) => {
                    self.screen = ScreenState::CalcOptnSub {
                        kind: CalcOptnSubKind::AngleUnit,
                        return_to: Box::new(return_to),
                    };
                }
                (0, 3) => {
                    self.screen = ScreenState::CalcOptnSub {
                        kind: CalcOptnSubKind::EngineerSymbol,
                        return_to: Box::new(return_to),
                    };
                }
                _ => self.screen = return_to,
            }
            return;
        }

        match self.state.mode {
            CalcMode::Complex => {
                let txt = match (page, d) {
                    (0, 1) => Some("Arg("),
                    (0, 2) => Some("Conjg("),
                    (0, 3) => Some("ReP("),
                    (0, 4) => Some("ImP("),
                    (1, 1) => Some("▶r∠θ"),
                    (1, 2) => Some("▶a+bi"),
                    _ => None,
                };
                self.screen = return_to;
                if let Some(t) = txt {
                    self.editor.insert_text(t);
                }
            }
            CalcMode::BaseN => {
                let txt = match (page, d) {
                    (0, 1) => Some("Neg("),
                    (0, 2) => Some("Not("),
                    (0, 3) => Some(" and "),
                    (0, 4) => Some(" or "),
                    (1, 1) => Some(" xor "),
                    (1, 2) => Some(" xnor "),
                    (1, 3) => Some("d"),
                    (1, 4) => Some("h"),
                    (2, 1) => Some("b"),
                    (2, 2) => Some("o"),
                    _ => None,
                };
                self.screen = return_to;
                if let Some(t) = txt {
                    self.editor.insert_text(t);
                }
            }
            CalcMode::Matrix => match (page, d) {
                (0, 1) => {
                    self.screen = ScreenState::MatrixSelectSlot {
                        edit_existing: false,
                    };
                }
                (0, 2) => {
                    self.screen = ScreenState::MatrixSelectSlot {
                        edit_existing: true,
                    };
                }
                (0, 3) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("MatA");
                }
                (0, 4) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("MatB");
                }
                (0, 5) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("MatC");
                }
                (0, 6) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("MatD");
                }
                (1, 1) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("MatAns");
                }
                (1, 2) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("Det(");
                }
                (1, 3) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("Trn(");
                }
                (1, 4) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("Identity(");
                }
                _ => self.screen = return_to,
            },
            CalcMode::Vector => match (page, d) {
                (0, 1) => {
                    self.screen = ScreenState::VectorSelectSlot {
                        edit_existing: false,
                    };
                }
                (0, 2) => {
                    self.screen = ScreenState::VectorSelectSlot {
                        edit_existing: true,
                    };
                }
                (0, 3) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("VctA");
                }
                (0, 4) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("VctB");
                }
                (0, 5) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("VctC");
                }
                (0, 6) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("VctD");
                }
                (1, 1) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("VctAns");
                }
                (1, 2) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("•");
                }
                (1, 3) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("Angle(");
                }
                (1, 4) => {
                    self.screen = ScreenState::NormalInput;
                    self.editor.insert_text("UnitV(");
                }
                _ => self.screen = return_to,
            },
            CalcMode::Statistics => match (page, d) {
                (0, 1) => self.screen = ScreenState::StatSelectType { page: 0 },
                (0, 2) => self.execute_stat_calc(&return_to, false),
                (0, 3) => self.execute_stat_calc(&return_to, true),
                (0, 4) => self.screen = return_to,
                _ => self.screen = return_to,
            },
            CalcMode::Verify => {
                let txt = match (page, d) {
                    (0, 1) => Some("="),
                    (0, 2) => Some("≠"),
                    (0, 3) => Some(">"),
                    (0, 4) => Some("<"),
                    (0, 5) | (1, 1) => Some("≥"),
                    (0, 6) | (1, 2) => Some("≤"),
                    _ => None,
                };
                self.screen = return_to;
                if let Some(t) = txt {
                    self.editor.insert_text(t);
                }
            }
            CalcMode::Equation => match d {
                1 => self.screen = ScreenState::EqnSimulSelectN,
                2 => self.screen = ScreenState::EqnPolySelectDeg,
                _ => self.screen = return_to,
            },
            CalcMode::Inequality => {
                if d == 1 {
                    self.screen = ScreenState::IneqSelectDeg;
                } else {
                    self.screen = return_to;
                }
            }
            CalcMode::Distribution => {
                if d == 1 {
                    self.screen = ScreenState::DistSelectType { page: 0 };
                } else {
                    self.screen = return_to;
                }
            }
            CalcMode::Ratio => {
                if d == 1 {
                    self.screen = ScreenState::RatioSelectType;
                } else {
                    self.screen = return_to;
                }
            }
            _ => self.screen = return_to,
        }
    }

    // --- SOLVE prompt ---
    fn handle_solve_prompt(
        &mut self,
        equation: String,
        target: VarSlot,
        mut seed_committed: bool,
        mut seed_value: String,
        mut cell_editor: ExprEditor,
        action: KeyAction,
    ) {
        match action {
            KeyAction::Ac => self.screen = ScreenState::NormalInput,
            KeyAction::Execute => {
                if !cell_editor.is_empty() {
                    seed_value = cell_editor.to_expression_string();
                    cell_editor.clear();
                    seed_committed = true;
                    self.screen = ScreenState::SolvePrompt {
                        equation,
                        target,
                        seed_committed,
                        seed_value,
                        cell_editor,
                    };
                } else if !seed_committed {
                    seed_committed = true;
                    self.screen = ScreenState::SolvePrompt {
                        equation,
                        target,
                        seed_committed,
                        seed_value,
                        cell_editor,
                    };
                } else {
                    let seed_dec = Dec24::parse_str(&seed_value).unwrap_or(Dec24::ZERO);
                    match eval_solve(&mut self.state, &equation, Some(target), &[(target, seed_dec)])
                    {
                        Ok(out) => {
                            let (root_dec, res_dec) = match out.special {
                                Some(SpecialOutput::Solve { root, residual, .. }) => {
                                    (root, residual)
                                }
                                _ => (out.value.dec, Dec24::ZERO),
                            };
                            let root_str = format_real(&RealValue::from_dec(root_dec), &self.state.setup)
                                .unwrap_or_else(|_| root_dec.to_plain_string(10));
                            let res_str = format_real(&RealValue::from_dec(res_dec), &self.state.setup)
                                .unwrap_or_else(|_| "0".to_string());
                            let screens = vec![
                                format!("{} = {root_str}", target.name()),
                                format!("L - R = {res_str}"),
                            ];
                            self.last_display = screens[0].clone();
                            self.last_decimal = Some(root_dec.to_f64());
                            self.showing_result = true;
                            self.screen = ScreenState::MultiScreenResult {
                                screens,
                                index: 0,
                                primary_decimal: Some(root_dec.to_f64()),
                            };
                        }
                        Err(e) => self.enter_error(e),
                    }
                }
            }
            other => {
                apply_cell_edit(&mut cell_editor, other);
                self.screen = ScreenState::SolvePrompt {
                    equation,
                    target,
                    seed_committed,
                    seed_value,
                    cell_editor,
                };
            }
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

    #[allow(clippy::too_many_arguments)]
    fn handle_matrix_grid(
        &mut self,
        slot: MatSlot,
        rows: u8,
        cols: u8,
        mut cells: Vec<String>,
        mut cursor: usize,
        mut cell_editor: ExprEditor,
        action: KeyAction,
    ) {
        let total = (rows as usize) * (cols as usize);
        match action {
            KeyAction::Ac => {
                self.state.memory.set_matrix(
                    slot,
                    MatrixData {
                        rows,
                        cols,
                        entries: cells,
                    },
                );
                self.editor.clear();
                self.screen = ScreenState::NormalInput;
            }
            KeyAction::OpenOptn => {
                self.state.memory.set_matrix(
                    slot,
                    MatrixData {
                        rows,
                        cols,
                        entries: cells.clone(),
                    },
                );
                self.screen = ScreenState::OptnMenu {
                    page: 0,
                    return_to: Box::new(ScreenState::MatrixGrid {
                        slot,
                        rows,
                        cols,
                        cells,
                        cursor,
                        cell_editor,
                    }),
                };
            }
            KeyAction::Execute => {
                if !cell_editor.is_empty() && cursor < total {
                    cells[cursor] = eval_cell_scalar(&mut self.state, &cell_editor.to_expression_string());
                    cell_editor.clear();
                }
                self.state.memory.set_matrix(
                    slot,
                    MatrixData {
                        rows,
                        cols,
                        entries: cells.clone(),
                    },
                );
                if cursor + 1 < total {
                    cursor += 1;
                }
                self.screen = ScreenState::MatrixGrid {
                    slot,
                    rows,
                    cols,
                    cells,
                    cursor,
                    cell_editor,
                };
            }
            other => {
                apply_cell_edit(&mut cell_editor, other);
                self.screen = ScreenState::MatrixGrid {
                    slot,
                    rows,
                    cols,
                    cells,
                    cursor,
                    cell_editor,
                };
            }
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

    fn handle_vector_grid(
        &mut self,
        slot: VctSlot,
        dim: u8,
        mut cells: Vec<String>,
        mut cursor: usize,
        mut cell_editor: ExprEditor,
        action: KeyAction,
    ) {
        let total = dim as usize;
        match action {
            KeyAction::Ac => {
                self.state.memory.set_vector(
                    slot,
                    VectorData {
                        dim,
                        entries: cells,
                    },
                );
                self.editor.clear();
                self.screen = ScreenState::NormalInput;
            }
            KeyAction::OpenOptn => {
                self.state.memory.set_vector(
                    slot,
                    VectorData {
                        dim,
                        entries: cells.clone(),
                    },
                );
                self.screen = ScreenState::OptnMenu {
                    page: 0,
                    return_to: Box::new(ScreenState::VectorGrid {
                        slot,
                        dim,
                        cells,
                        cursor,
                        cell_editor,
                    }),
                };
            }
            KeyAction::Execute => {
                if !cell_editor.is_empty() && cursor < total {
                    cells[cursor] = eval_cell_scalar(&mut self.state, &cell_editor.to_expression_string());
                    cell_editor.clear();
                }
                self.state.memory.set_vector(
                    slot,
                    VectorData {
                        dim,
                        entries: cells.clone(),
                    },
                );
                if cursor + 1 < total {
                    cursor += 1;
                }
                self.screen = ScreenState::VectorGrid {
                    slot,
                    dim,
                    cells,
                    cursor,
                    cell_editor,
                };
            }
            other => {
                apply_cell_edit(&mut cell_editor, other);
                self.screen = ScreenState::VectorGrid {
                    slot,
                    dim,
                    cells,
                    cursor,
                    cell_editor,
                };
            }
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
        let chosen = match (page, digit_key_value(key_id)) {
            (0, Some(1)) => Some(StatType::OneVar),
            (0, Some(2)) => Some(StatType::Linear),
            (0, Some(3)) => Some(StatType::Quadratic),
            (0, Some(4)) => Some(StatType::Logarithmic),
            (1, Some(1)) => Some(StatType::ExpE),
            (1, Some(2)) => Some(StatType::ExpAb),
            (1, Some(3)) => Some(StatType::Power),
            (1, Some(4)) => Some(StatType::Inverse),
            _ => None,
        };
        if let Some(st) = chosen {
            self.screen = ScreenState::StatTable {
                stat_type: st,
                rows: Vec::new(),
                row_idx: 0,
                col_idx: 0,
                cell_editor: ExprEditor::new(),
            };
        } else {
            self.screen = ScreenState::StatSelectType { page };
        }
    }

    fn handle_stat_table(
        &mut self,
        stat_type: StatType,
        mut rows: Vec<(String, String, String)>,
        mut row_idx: usize,
        mut col_idx: usize,
        mut cell_editor: ExprEditor,
        action: KeyAction,
    ) {
        let max_col = match (stat_type == StatType::OneVar, self.state.setup.stat_freq) {
            (true, false) => 0,
            (true, true) => 1,
            (false, false) => 1,
            (false, true) => 2,
        };

        match action {
            KeyAction::OpenOptn => {
                self.screen = ScreenState::OptnMenu {
                    page: 0,
                    return_to: Box::new(ScreenState::StatTable {
                        stat_type,
                        rows,
                        row_idx,
                        col_idx,
                        cell_editor,
                    }),
                };
            }
            KeyAction::Right => {
                if col_idx < max_col {
                    col_idx += 1;
                }
                self.screen = ScreenState::StatTable {
                    stat_type,
                    rows,
                    row_idx,
                    col_idx,
                    cell_editor,
                };
            }
            KeyAction::Left => {
                col_idx = col_idx.saturating_sub(1);
                self.screen = ScreenState::StatTable {
                    stat_type,
                    rows,
                    row_idx,
                    col_idx,
                    cell_editor,
                };
            }
            KeyAction::Up => {
                row_idx = row_idx.saturating_sub(1);
                self.screen = ScreenState::StatTable {
                    stat_type,
                    rows,
                    row_idx,
                    col_idx,
                    cell_editor,
                };
            }
            KeyAction::Down => {
                if row_idx < rows.len() {
                    row_idx += 1;
                }
                self.screen = ScreenState::StatTable {
                    stat_type,
                    rows,
                    row_idx,
                    col_idx,
                    cell_editor,
                };
            }
            KeyAction::Execute => {
                if !cell_editor.is_empty() {
                    let val = eval_cell_scalar(&mut self.state, &cell_editor.to_expression_string());
                    cell_editor.clear();
                    while rows.len() <= row_idx {
                        rows.push(("0".to_string(), "0".to_string(), "1".to_string()));
                    }
                    if stat_type == StatType::OneVar {
                        if col_idx == 0 {
                            rows[row_idx].0 = val;
                        } else {
                            rows[row_idx].2 = val;
                        }
                    } else if col_idx == 0 {
                        rows[row_idx].0 = val;
                    } else if col_idx == 1 {
                        rows[row_idx].1 = val;
                    } else {
                        rows[row_idx].2 = val;
                    }
                    row_idx += 1;
                }
                self.screen = ScreenState::StatTable {
                    stat_type,
                    rows,
                    row_idx,
                    col_idx,
                    cell_editor,
                };
            }
            other => {
                apply_cell_edit(&mut cell_editor, other);
                self.screen = ScreenState::StatTable {
                    stat_type,
                    rows,
                    row_idx,
                    col_idx,
                    cell_editor,
                };
            }
        }
    }

    fn execute_stat_calc(&mut self, return_to: &ScreenState, regression: bool) {
        let ScreenState::StatTable {
            stat_type, rows, ..
        } = return_to
        else {
            self.screen = ScreenState::NormalInput;
            return;
        };

        let mut xs = Vec::with_capacity(rows.len());
        let mut ys = Vec::with_capacity(rows.len());
        let mut fs = Vec::with_capacity(rows.len());
        for (rx, ry, rf) in rows {
            match (Dec24::parse_str(rx), Dec24::parse_str(ry), Dec24::parse_str(rf)) {
                (Ok(x), Ok(y), Ok(f)) => {
                    xs.push(x);
                    ys.push(y);
                    fs.push(f);
                }
                _ => {
                    self.enter_error(CasioError::new(CasioErrorCode::MathError));
                    return;
                }
            }
        }

        let freq_on = self.state.setup.stat_freq;
        if !regression && *stat_type == StatType::OneVar {
            match compute_one_var(&xs, if freq_on { Some(&fs) } else { None }, freq_on) {
                Ok(st) => {
                    let fmt = |d: Dec24| {
                        format_real(&RealValue::from_dec(d), &self.state.setup)
                            .unwrap_or_else(|_| d.to_plain_string(10))
                    };
                    let mut screens = vec![
                        format!("x̄ = {}", fmt(st.mean_x)),
                        format!("n = {}", fmt(st.n)),
                        format!("min(x) = {}", fmt(st.min_x)),
                    ];
                    if let Some(q1) = st.q1 {
                        screens.push(format!("Q1 = {}", fmt(q1)));
                    }
                    if let Some(med) = st.med {
                        screens.push(format!("Med = {}", fmt(med)));
                    }
                    if let Some(q3) = st.q3 {
                        screens.push(format!("Q3 = {}", fmt(q3)));
                    }
                    screens.push(format!("max(x) = {}", fmt(st.max_x)));
                    self.last_display = screens[0].clone();
                    self.last_decimal = Some(st.mean_x.to_f64());
                    self.showing_result = true;
                    self.screen = ScreenState::MultiScreenResult {
                        screens,
                        index: 0,
                        primary_decimal: Some(st.mean_x.to_f64()),
                    };
                }
                Err(e) => self.enter_error(e),
            }
        } else {
            match compute_regression(
                *stat_type,
                &xs,
                &ys,
                if freq_on { Some(&fs) } else { None },
                freq_on,
                None,
                None,
            ) {
                Ok(reg) => {
                    let fmt = |d: Dec24| {
                        format_real(&RealValue::from_dec(d), &self.state.setup)
                            .unwrap_or_else(|_| d.to_plain_string(10))
                    };
                    let mut screens = vec![
                        format!("a = {}", fmt(reg.a)),
                        format!("b = {}", fmt(reg.b)),
                    ];
                    if let Some(c) = reg.c {
                        screens.push(format!("c = {}", fmt(c)));
                    }
                    if let Some(r) = reg.r {
                        screens.push(format!("r = {}", fmt(r)));
                    }
                    self.last_display = screens[0].clone();
                    self.last_decimal = Some(reg.a.to_f64());
                    self.showing_result = true;
                    self.screen = ScreenState::MultiScreenResult {
                        screens,
                        index: 0,
                        primary_decimal: Some(reg.a.to_f64()),
                    };
                }
                Err(e) => self.enter_error(e),
            }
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
        let chosen = match (page, digit_key_value(key_id)) {
            (0, Some(1)) => Some(DistType::NormalPd),
            (0, Some(2)) => Some(DistType::NormalCd),
            (0, Some(3)) => Some(DistType::InverseNormal),
            (0, Some(4)) => Some(DistType::BinomialPd),
            (1, Some(1)) => Some(DistType::BinomialCd),
            (1, Some(2)) => Some(DistType::PoissonPd),
            (1, Some(3)) => Some(DistType::PoissonCd),
            _ => None,
        };
        if let Some(dt) = chosen {
            match dt {
                DistType::NormalPd => {
                    self.screen = ScreenState::DistParamForm {
                        dist_type: dt,
                        x_list: None,
                        field_names: vec!["x", "σ", "μ"],
                        values: vec!["0".into(), "1".into(), "0".into()],
                        idx: 0,
                        committed_all: false,
                        cell_editor: ExprEditor::new(),
                    };
                }
                DistType::NormalCd => {
                    self.screen = ScreenState::DistParamForm {
                        dist_type: dt,
                        x_list: None,
                        field_names: vec!["Lower", "Upper", "σ", "μ"],
                        values: vec!["0".into(), "0".into(), "1".into(), "0".into()],
                        idx: 0,
                        committed_all: false,
                        cell_editor: ExprEditor::new(),
                    };
                }
                DistType::InverseNormal => {
                    self.screen = ScreenState::DistParamForm {
                        dist_type: dt,
                        x_list: None,
                        field_names: vec!["Area", "σ", "μ"],
                        values: vec!["0.5".into(), "1".into(), "0".into()],
                        idx: 0,
                        committed_all: false,
                        cell_editor: ExprEditor::new(),
                    };
                }
                DistType::BinomialPd
                | DistType::BinomialCd
                | DistType::PoissonPd
                | DistType::PoissonCd => {
                    self.screen = ScreenState::DistListOrVar { dist_type: dt };
                }
            }
        } else {
            self.screen = ScreenState::DistSelectType { page };
        }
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
                    cell_editor: ExprEditor::new(),
                };
            }
            Some(2) => {
                let (field_names, values) = match dist_type {
                    DistType::BinomialPd | DistType::BinomialCd => {
                        (vec!["x", "N", "p"], vec!["0".into(), "1".into(), "0.5".into()])
                    }
                    _ => (vec!["x", "λ"], vec!["0".into(), "1".into()]),
                };
                self.screen = ScreenState::DistParamForm {
                    dist_type,
                    x_list: None,
                    field_names,
                    values,
                    idx: 0,
                    committed_all: false,
                    cell_editor: ExprEditor::new(),
                };
            }
            _ => self.screen = ScreenState::DistListOrVar { dist_type },
        }
    }

    fn handle_dist_list_editor(
        &mut self,
        dist_type: DistType,
        mut items: Vec<String>,
        mut cell_editor: ExprEditor,
        action: KeyAction,
    ) {
        match action {
            KeyAction::Execute => {
                if !cell_editor.is_empty() {
                    if items.len() >= MAX_DIST_LIST_LEN {
                        self.enter_error(CasioError::new(CasioErrorCode::RangeError));
                        return;
                    }
                    items.push(eval_cell_scalar(
                        &mut self.state,
                        &cell_editor.to_expression_string(),
                    ));
                    cell_editor.clear();
                    self.screen = ScreenState::DistListEditor {
                        dist_type,
                        items,
                        cell_editor,
                    };
                } else {
                    // Empty `=` advances from List editor to parameter form (`N, p` or `λ`)
                    let (field_names, values) = match dist_type {
                        DistType::BinomialPd | DistType::BinomialCd => {
                            (vec!["N", "p"], vec!["1".into(), "0.5".into()])
                        }
                        _ => (vec!["λ"], vec!["1".into()]),
                    };
                    self.screen = ScreenState::DistParamForm {
                        dist_type,
                        x_list: Some(items),
                        field_names,
                        values,
                        idx: 0,
                        committed_all: false,
                        cell_editor: ExprEditor::new(),
                    };
                }
            }
            other => {
                apply_cell_edit(&mut cell_editor, other);
                self.screen = ScreenState::DistListEditor {
                    dist_type,
                    items,
                    cell_editor,
                };
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn handle_dist_param_form(
        &mut self,
        dist_type: DistType,
        x_list: Option<Vec<String>>,
        field_names: Vec<&'static str>,
        mut values: Vec<String>,
        mut idx: usize,
        mut committed_all: bool,
        mut cell_editor: ExprEditor,
        action: KeyAction,
    ) {
        match action {
            KeyAction::Execute => {
                if !cell_editor.is_empty() && idx < values.len() {
                    values[idx] = eval_cell_scalar(&mut self.state, &cell_editor.to_expression_string());
                    cell_editor.clear();
                    if idx + 1 < values.len() {
                        idx += 1;
                    } else {
                        committed_all = true;
                    }
                    self.screen = ScreenState::DistParamForm {
                        dist_type,
                        x_list,
                        field_names,
                        values,
                        idx,
                        committed_all,
                        cell_editor,
                    };
                } else if !committed_all {
                    if idx + 1 < values.len() {
                        idx += 1;
                    } else {
                        committed_all = true;
                    }
                    self.screen = ScreenState::DistParamForm {
                        dist_type,
                        x_list,
                        field_names,
                        values,
                        idx,
                        committed_all,
                        cell_editor,
                    };
                } else {
                    self.execute_distribution_form(dist_type, x_list, &values);
                }
            }
            other => {
                apply_cell_edit(&mut cell_editor, other);
                self.screen = ScreenState::DistParamForm {
                    dist_type,
                    x_list,
                    field_names,
                    values,
                    idx,
                    committed_all,
                    cell_editor,
                };
            }
        }
    }

    fn execute_distribution_form(
        &mut self,
        dist_type: DistType,
        x_list: Option<Vec<String>>,
        values: &[String],
    ) {
        let parse_v = |i: usize| -> Result<Dec24, CasioError> {
            let s = values
                .get(i)
                .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
            Dec24::parse_str(s)
        };
        let fmt_prob = |p: Dec24, setup: &crate::state::SetupState| -> String {
            format_real(&RealValue::from_dec(p), setup).unwrap_or_else(|_| p.to_plain_string(10))
        };

        if let Some(xs_raw) = x_list {
            let mut screens = Vec::with_capacity(xs_raw.len());
            let mut first_dec = None;
            for x_str in xs_raw {
                let x = match Dec24::parse_str(&x_str) {
                    Ok(v) => v,
                    Err(e) => {
                        self.enter_error(e);
                        return;
                    }
                };
                let prob_res = match dist_type {
                    DistType::BinomialPd => parse_v(0).and_then(|n| parse_v(1).and_then(|p| binomial_pd(x, n, p))),
                    DistType::BinomialCd => parse_v(0).and_then(|n| parse_v(1).and_then(|p| binomial_cd(x, n, p))),
                    DistType::PoissonPd => parse_v(0).and_then(|lam| poisson_pd(x, lam)),
                    DistType::PoissonCd => parse_v(0).and_then(|lam| poisson_cd(x, lam)),
                    _ => Err(CasioError::new(CasioErrorCode::ArgumentError)),
                };
                match prob_res {
                    Ok(pr) => {
                        if first_dec.is_none() {
                            first_dec = Some(pr.to_f64());
                        }
                        // SSOT 07-distribution.md (official CASIO example): the List result
                        // `P` column shows `0.004701849846` in plain decimal, i.e. list cells
                        // use the Norm 2 switch-over threshold (|x| < 10^-9) for Norm 1/2.
                        let mut cell_setup = self.state.setup.clone();
                        if cell_setup.number_format == crate::types::NumberFormat::Norm1 {
                            cell_setup.number_format = crate::types::NumberFormat::Norm2;
                        }
                        screens.push(format!("{x_str}: {}", fmt_prob(pr, &cell_setup)));
                    }
                    Err(e) => {
                        self.enter_error(e);
                        return;
                    }
                }
            }
            self.last_display = screens.first().cloned().unwrap_or_default();
            self.last_decimal = first_dec;
            self.showing_result = true;
            self.screen = ScreenState::MultiScreenResult {
                screens,
                index: 0,
                primary_decimal: first_dec,
            };
            return;
        }

        let res = match dist_type {
            DistType::NormalPd => parse_v(0).and_then(|x| parse_v(1).and_then(|s| parse_v(2).and_then(|m| normal_pd(x, s, m)))),
            DistType::NormalCd => parse_v(0).and_then(|lo| parse_v(1).and_then(|hi| parse_v(2).and_then(|s| parse_v(3).and_then(|m| normal_cd(lo, hi, s, m))))),
            DistType::InverseNormal => parse_v(0).and_then(|a| parse_v(1).and_then(|s| parse_v(2).and_then(|m| inverse_normal(a, s, m)))),
            DistType::BinomialPd => parse_v(0).and_then(|x| parse_v(1).and_then(|n| parse_v(2).and_then(|p| binomial_pd(x, n, p)))),
            DistType::BinomialCd => parse_v(0).and_then(|x| parse_v(1).and_then(|n| parse_v(2).and_then(|p| binomial_cd(x, n, p)))),
            DistType::PoissonPd => parse_v(0).and_then(|x| parse_v(1).and_then(|lam| poisson_pd(x, lam))),
            DistType::PoissonCd => parse_v(0).and_then(|x| parse_v(1).and_then(|lam| poisson_cd(x, lam))),
        };
        match res {
            Ok(val) => {
                self.state.memory.ans = StoredScalar::from_dec(val);
                self.last_display = fmt_prob(val, &self.state.setup);
                self.last_decimal = Some(val.to_f64());
                self.showing_result = true;
                self.screen = ScreenState::NormalInput;
            }
            Err(e) => self.enter_error(e),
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
                    self.state.setup.input_output.is_math_input(),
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
                    self.state.setup.input_output.is_math_input(),
                );
                self.screen = ScreenState::TableInputGx { fx, editor };
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn handle_table_range_form(
        &mut self,
        fx: String,
        gx: Option<String>,
        mut values: [String; 3],
        mut idx: usize,
        mut committed_all: bool,
        mut cell_editor: ExprEditor,
        action: KeyAction,
    ) {
        match action {
            KeyAction::Execute => {
                if !cell_editor.is_empty() && idx < 3 {
                    values[idx] = eval_cell_scalar(&mut self.state, &cell_editor.to_expression_string());
                    cell_editor.clear();
                    if idx < 2 {
                        idx += 1;
                    } else {
                        committed_all = true;
                    }
                    self.screen = ScreenState::TableRangeForm {
                        fx,
                        gx,
                        values,
                        idx,
                        committed_all,
                        cell_editor,
                    };
                } else if !committed_all {
                    if idx < 2 {
                        idx += 1;
                    } else {
                        committed_all = true;
                    }
                    self.screen = ScreenState::TableRangeForm {
                        fx,
                        gx,
                        values,
                        idx,
                        committed_all,
                        cell_editor,
                    };
                } else {
                    let res = Dec24::parse_str(&values[0]).and_then(|start| {
                        Dec24::parse_str(&values[1]).and_then(|end| {
                            Dec24::parse_str(&values[2]).and_then(|step| {
                                generate_table(&mut self.state, &fx, gx.as_deref(), start, end, step)
                            })
                        })
                    });
                    match res {
                        Ok(tbl) => {
                            let fmt = |d: Dec24| {
                                format_real(&RealValue::from_dec(d), &self.state.setup)
                                    .unwrap_or_else(|_| d.to_plain_string(10))
                            };
                            let screens: Vec<String> = tbl
                                .rows
                                .iter()
                                .map(|r| {
                                    let xs = fmt(r.x);
                                    let fxs = match r.fx {
                                        TableCell::Value(v) => fmt(v),
                                        TableCell::Error => "ERROR".to_string(),
                                    };
                                    if let Some(g_cell) = &r.gx {
                                        let gxs = match g_cell {
                                            TableCell::Value(v) => fmt(*v),
                                            TableCell::Error => "ERROR".to_string(),
                                        };
                                        format!("x={xs} -> {fxs}, {gxs}")
                                    } else {
                                        format!("x={xs} -> {fxs}")
                                    }
                                })
                                .collect();
                            self.last_display = screens.first().cloned().unwrap_or_default();
                            self.last_decimal = None;
                            self.showing_result = true;
                            self.screen = ScreenState::MultiScreenResult {
                                screens,
                                index: 0,
                                primary_decimal: None,
                            };
                        }
                        Err(e) => self.enter_error(e),
                    }
                }
            }
            other => {
                apply_cell_edit(&mut cell_editor, other);
                self.screen = ScreenState::TableRangeForm {
                    fx,
                    gx,
                    values,
                    idx,
                    committed_all,
                    cell_editor,
                };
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

    fn handle_eqn_simul_grid(
        &mut self,
        unknowns: usize,
        mut cells: Vec<String>,
        mut idx: usize,
        mut committed_all: bool,
        mut cell_editor: ExprEditor,
        action: KeyAction,
    ) {
        let total = unknowns * (unknowns + 1);
        match action {
            KeyAction::Execute => {
                if !cell_editor.is_empty() && idx < total {
                    cells[idx] = eval_cell_scalar(&mut self.state, &cell_editor.to_expression_string());
                    cell_editor.clear();
                    if idx + 1 < total {
                        idx += 1;
                    } else {
                        committed_all = true;
                    }
                    self.screen = ScreenState::EqnSimulGrid {
                        unknowns,
                        cells,
                        idx,
                        committed_all,
                        cell_editor,
                    };
                } else if !committed_all {
                    if idx + 1 < total {
                        idx += 1;
                    } else {
                        committed_all = true;
                    }
                    self.screen = ScreenState::EqnSimulGrid {
                        unknowns,
                        cells,
                        idx,
                        committed_all,
                        cell_editor,
                    };
                } else {
                    let mut matrix = Vec::with_capacity(unknowns);
                    let cols = unknowns + 1;
                    for r in 0..unknowns {
                        let mut row = Vec::with_capacity(cols);
                        for c in 0..cols {
                            match Dec24::parse_str(&cells[r * cols + c]) {
                                Ok(v) => row.push(v),
                                Err(e) => {
                                    self.enter_error(e);
                                    return;
                                }
                            }
                        }
                        matrix.push(row);
                    }
                    match solve_simul(unknowns, &matrix) {
                        Ok(SimulSolution::Unique(vals)) => {
                            let names = ["x", "y", "z", "t"];
                            let screens: Vec<String> = vals
                                .iter()
                                .enumerate()
                                .map(|(i, &v)| {
                                    let s = format_real(&RealValue::from_dec(v), &self.state.setup)
                                        .unwrap_or_else(|_| v.to_plain_string(10));
                                    format!("{} = {s}", names[i])
                                })
                                .collect();
                            self.last_display = screens[0].clone();
                            self.last_decimal = Some(vals[0].to_f64());
                            self.showing_result = true;
                            self.screen = ScreenState::MultiScreenResult {
                                screens,
                                index: 0,
                                primary_decimal: Some(vals[0].to_f64()),
                            };
                        }
                        Ok(SimulSolution::NoSolution) => {
                            self.last_display = "No Solution".to_string();
                            self.showing_result = true;
                            self.screen = ScreenState::NormalInput;
                        }
                        Ok(SimulSolution::InfiniteSolutions) => {
                            self.last_display = "Infinite Sol".to_string();
                            self.showing_result = true;
                            self.screen = ScreenState::NormalInput;
                        }
                        Err(e) => self.enter_error(e),
                    }
                }
            }
            other => {
                apply_cell_edit(&mut cell_editor, other);
                self.screen = ScreenState::EqnSimulGrid {
                    unknowns,
                    cells,
                    idx,
                    committed_all,
                    cell_editor,
                };
            }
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

    fn handle_eqn_poly_grid(
        &mut self,
        degree: usize,
        mut cells: Vec<String>,
        mut idx: usize,
        mut committed_all: bool,
        mut cell_editor: ExprEditor,
        action: KeyAction,
    ) {
        let total = degree + 1;
        match action {
            KeyAction::Execute => {
                if !cell_editor.is_empty() && idx < total {
                    cells[idx] = eval_cell_scalar(&mut self.state, &cell_editor.to_expression_string());
                    cell_editor.clear();
                    if idx + 1 < total {
                        idx += 1;
                    } else {
                        committed_all = true;
                    }
                    self.screen = ScreenState::EqnPolyGrid {
                        degree,
                        cells,
                        idx,
                        committed_all,
                        cell_editor,
                    };
                } else if !committed_all {
                    if idx + 1 < total {
                        idx += 1;
                    } else {
                        committed_all = true;
                    }
                    self.screen = ScreenState::EqnPolyGrid {
                        degree,
                        cells,
                        idx,
                        committed_all,
                        cell_editor,
                    };
                } else {
                    let mut coeffs = Vec::with_capacity(total);
                    for s in &cells {
                        match Dec24::parse_str(s) {
                            Ok(v) => coeffs.push(v),
                            Err(e) => {
                                self.enter_error(e);
                                return;
                            }
                        }
                    }
                    match solve_polynomial(degree, &coeffs, self.state.setup.eqn_complex_roots) {
                        Ok(sol) => {
                            let fmt = |d: Dec24| {
                                format_real(&RealValue::from_dec(d), &self.state.setup)
                                    .unwrap_or_else(|_| d.to_plain_string(10))
                            };
                            let mut screens = Vec::new();
                            let multi_roots = sol.roots.len() > 1;
                            for (i, z) in sol.roots.iter().enumerate() {
                                let label = if multi_roots {
                                    format!("x{}", i + 1)
                                } else {
                                    "x".to_string()
                                };
                                let val_str = if z.is_real() {
                                    fmt(z.re)
                                } else {
                                    let im_abs = z.im.abs();
                                    let im_s = if im_abs == Dec24::ONE {
                                        "i".to_string()
                                    } else {
                                        format!("{}i", fmt(im_abs))
                                    };
                                    if z.re.is_zero() {
                                        if z.im.is_negative() {
                                            format!("-{im_s}")
                                        } else {
                                            im_s
                                        }
                                    } else {
                                        let sign = if z.im.is_negative() { "-" } else { "+" };
                                        format!("{}{sign}{im_s}", fmt(z.re))
                                    }
                                };
                                screens.push(format!("{label} = {val_str}"));
                            }
                            if let Some(ext) = sol.quad_extremum {
                                screens.push(format!("{} x = {}", ext.kind.as_str(), fmt(ext.x)));
                                screens.push(format!("{} y = {}", ext.kind.as_str(), fmt(ext.y)));
                            }
                            if let Some(lmax) = sol.local_max {
                                screens.push(format!("Local Max x = {}", fmt(lmax.x)));
                                screens.push(format!("Local Max y = {}", fmt(lmax.y)));
                            }
                            if let Some(lmin) = sol.local_min {
                                screens.push(format!("Local Min x = {}", fmt(lmin.x)));
                                screens.push(format!("Local Min y = {}", fmt(lmin.y)));
                            }
                            if screens.is_empty() {
                                screens.push("No Real Root".to_string());
                            }
                            let primary = sol.roots.first().map(|z| z.re.to_f64());
                            self.last_display = screens[0].clone();
                            self.last_decimal = primary;
                            self.showing_result = true;
                            self.screen = ScreenState::MultiScreenResult {
                                screens,
                                index: 0,
                                primary_decimal: primary,
                            };
                        }
                        Err(e) => self.enter_error(e),
                    }
                }
            }
            other => {
                apply_cell_edit(&mut cell_editor, other);
                self.screen = ScreenState::EqnPolyGrid {
                    degree,
                    cells,
                    idx,
                    committed_all,
                    cell_editor,
                };
            }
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

    #[allow(clippy::too_many_arguments)]
    fn handle_ineq_grid(
        &mut self,
        degree: usize,
        op: IneqOp,
        mut cells: Vec<String>,
        mut idx: usize,
        mut committed_all: bool,
        mut cell_editor: ExprEditor,
        action: KeyAction,
    ) {
        let total = degree + 1;
        match action {
            KeyAction::Execute => {
                if !cell_editor.is_empty() && idx < total {
                    cells[idx] = eval_cell_scalar(&mut self.state, &cell_editor.to_expression_string());
                    cell_editor.clear();
                    if idx + 1 < total {
                        idx += 1;
                    } else {
                        committed_all = true;
                    }
                    self.screen = ScreenState::IneqGrid {
                        degree,
                        op,
                        cells,
                        idx,
                        committed_all,
                        cell_editor,
                    };
                } else if !committed_all {
                    if idx + 1 < total {
                        idx += 1;
                    } else {
                        committed_all = true;
                    }
                    self.screen = ScreenState::IneqGrid {
                        degree,
                        op,
                        cells,
                        idx,
                        committed_all,
                        cell_editor,
                    };
                } else {
                    let mut coeffs = Vec::with_capacity(total);
                    for s in &cells {
                        match Dec24::parse_str(s) {
                            Ok(v) => coeffs.push(v),
                            Err(e) => {
                                self.enter_error(e);
                                return;
                            }
                        }
                    }
                    match solve_inequality(degree, op, &coeffs, &self.state.setup) {
                        Ok(sol) => {
                            self.last_display = sol.display;
                            self.last_decimal = None;
                            self.showing_result = true;
                            self.screen = ScreenState::NormalInput;
                        }
                        Err(e) => self.enter_error(e),
                    }
                }
            }
            other => {
                apply_cell_edit(&mut cell_editor, other);
                self.screen = ScreenState::IneqGrid {
                    degree,
                    op,
                    cells,
                    idx,
                    committed_all,
                    cell_editor,
                };
            }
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

    fn handle_ratio_grid(
        &mut self,
        ratio_type: RatioType,
        mut cells: [String; 3],
        mut idx: usize,
        mut committed_all: bool,
        mut cell_editor: ExprEditor,
        action: KeyAction,
    ) {
        match action {
            KeyAction::Execute => {
                if !cell_editor.is_empty() && idx < 3 {
                    cells[idx] = eval_cell_scalar(&mut self.state, &cell_editor.to_expression_string());
                    cell_editor.clear();
                    if idx < 2 {
                        idx += 1;
                    } else {
                        committed_all = true;
                    }
                    self.screen = ScreenState::RatioGrid {
                        ratio_type,
                        cells,
                        idx,
                        committed_all,
                        cell_editor,
                    };
                } else if !committed_all {
                    if idx < 2 {
                        idx += 1;
                    } else {
                        committed_all = true;
                    }
                    self.screen = ScreenState::RatioGrid {
                        ratio_type,
                        cells,
                        idx,
                        committed_all,
                        cell_editor,
                    };
                } else {
                    match solve_ratio(&mut self.state, ratio_type, &cells[0], &cells[1], &cells[2])
                    {
                        Ok(out) => {
                            self.last_display = out.display;
                            self.last_decimal = Some(out.value.dec.to_f64());
                            self.showing_result = true;
                            self.screen = ScreenState::NormalInput;
                        }
                        Err(e) => self.enter_error(e),
                    }
                }
            }
            other => {
                apply_cell_edit(&mut cell_editor, other);
                self.screen = ScreenState::RatioGrid {
                    ratio_type,
                    cells,
                    idx,
                    committed_all,
                    cell_editor,
                };
            }
        }
    }

    fn handle_calc_optn_sub(
        &mut self,
        kind: CalcOptnSubKind,
        return_to: ScreenState,
        key_id: &str,
        action: KeyAction,
    ) {
        if matches!(action, KeyAction::Ac) {
            self.screen = return_to;
            return;
        }
        match kind {
            CalcOptnSubKind::Hyperbolic => {
                let txt = match digit_key_value(key_id) {
                    Some(1) => Some("sinh("),
                    Some(2) => Some("cosh("),
                    Some(3) => Some("tanh("),
                    Some(4) => Some("asinh("),
                    Some(5) => Some("acosh("),
                    Some(6) => Some("atanh("),
                    _ => None,
                };
                if let Some(t) = txt {
                    self.screen = return_to;
                    self.editor.insert_text(t);
                } else {
                    self.screen = ScreenState::CalcOptnSub {
                        kind,
                        return_to: Box::new(return_to),
                    };
                }
            }
            CalcOptnSubKind::AngleUnit => {
                let txt = match digit_key_value(key_id) {
                    Some(1) => Some("°"),
                    Some(2) => Some("r"),
                    Some(3) => Some("g"),
                    _ => None,
                };
                if let Some(t) = txt {
                    self.screen = return_to;
                    self.editor.insert_text(t);
                } else {
                    self.screen = ScreenState::CalcOptnSub {
                        kind,
                        return_to: Box::new(return_to),
                    };
                }
            }
            CalcOptnSubKind::EngineerSymbol => {
                let index = match key_id {
                    "KEY_NEG" => Some(9),  // A
                    "KEY_DMS" => Some(10), // B
                    _ => digit_key_value(key_id).and_then(|d| usize::from(d).checked_sub(1)),
                };
                if let Some((symbol, _)) = index.and_then(|i| ENGINEER_SYMBOLS.get(i)) {
                    self.screen = return_to;
                    self.editor.insert_text(symbol.encode_utf8(&mut [0u8; 4]));
                } else {
                    self.screen = ScreenState::CalcOptnSub {
                        kind,
                        return_to: Box::new(return_to),
                    };
                }
            }
        }
    }

    fn handle_const_menu(&mut self, category: Option<u8>, page: u8, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::NormalInput;
            return;
        }
        let Some(cat) = category else {
            if let Some(d @ 1..=4) = digit_key_value(key_id) {
                self.screen = ScreenState::ConstMenu {
                    category: Some(d - 1),
                    page: 0,
                };
            } else {
                self.screen = ScreenState::ConstMenu {
                    category: None,
                    page: 0,
                };
            }
            return;
        };
        let (start, end) = const_category_range(cat);
        let count = end - start;
        let max_page = count.saturating_sub(1) / 4;
        match action {
            KeyAction::Down => {
                self.screen = ScreenState::ConstMenu {
                    category: Some(cat),
                    page: (usize::from(page) + 1).min(max_page) as u8,
                };
            }
            KeyAction::Up => {
                self.screen = ScreenState::ConstMenu {
                    category: Some(cat),
                    page: page.saturating_sub(1),
                };
            }
            _ => {
                if let Some(d @ 1..=4) = digit_key_value(key_id) {
                    let idx = start + usize::from(page) * 4 + usize::from(d - 1);
                    if idx < end
                        && let Some(spec) = SCIENTIFIC_CONSTANTS.get(idx)
                    {
                        self.editor.insert_text(&format!("CONST({})", spec.symbol));
                        self.screen = ScreenState::NormalInput;
                        return;
                    }
                }
                self.screen = ScreenState::ConstMenu {
                    category: Some(cat),
                    page,
                };
            }
        }
    }

    fn handle_conv_menu(&mut self, category: Option<u8>, page: u8, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::NormalInput;
            return;
        }
        let Some(cat) = category else {
            if let Some(d @ 1..=4) = digit_key_value(key_id) {
                self.screen = ScreenState::ConvMenu {
                    category: Some(d - 1),
                    page: 0,
                };
            } else {
                self.screen = ScreenState::ConvMenu {
                    category: None,
                    page: 0,
                };
            }
            return;
        };
        let (start, end) = conv_category_range(cat);
        let count = end - start;
        let max_page = count.saturating_sub(1) / 4;
        match action {
            KeyAction::Down => {
                self.screen = ScreenState::ConvMenu {
                    category: Some(cat),
                    page: (usize::from(page) + 1).min(max_page) as u8,
                };
            }
            KeyAction::Up => {
                self.screen = ScreenState::ConvMenu {
                    category: Some(cat),
                    page: page.saturating_sub(1),
                };
            }
            _ => {
                if let Some(d @ 1..=4) = digit_key_value(key_id) {
                    let idx = start + usize::from(page) * 4 + usize::from(d - 1);
                    if idx < end
                        && let Some(spec) = METRIC_CONVERSIONS.get(idx)
                    {
                        self.editor.insert_text(&format!(" CONV({})", spec.code));
                        self.screen = ScreenState::NormalInput;
                        return;
                    }
                }
                self.screen = ScreenState::ConvMenu {
                    category: Some(cat),
                    page,
                };
            }
        }
    }

    fn handle_recall_screen(&mut self, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::NormalInput;
            return;
        }
        if let Some(name) = sto_key_target(key_id)
            && let Some(val) = self.variable(name)
        {
            let disp = format_real(&RealValue::from_dec(val.re), &self.state.setup)
                .unwrap_or_else(|_| val.re_string());
            self.editor.set_text(name);
            self.last_display = disp;
            self.last_decimal = Some(val.re.to_f64());
            self.showing_result = true;
            self.screen = ScreenState::NormalInput;
        } else {
            self.screen = ScreenState::RecallScreen;
        }
    }

    fn handle_calc_prompt(
        &mut self,
        expression: String,
        vars: Vec<VarSlot>,
        mut idx: usize,
        mut values: Vec<String>,
        mut cell_editor: ExprEditor,
        action: KeyAction,
    ) {
        match action {
            KeyAction::Ac => self.screen = ScreenState::NormalInput,
            KeyAction::Execute => {
                if idx < vars.len() {
                    if !cell_editor.is_empty() {
                        values[idx] =
                            eval_cell_scalar(&mut self.state, &cell_editor.to_expression_string());
                        cell_editor.clear();
                    }
                    idx += 1;
                }
                if idx < vars.len() {
                    self.screen = ScreenState::CalcPrompt {
                        expression,
                        vars,
                        idx,
                        values,
                        cell_editor,
                    };
                } else {
                    let mut pairs = Vec::with_capacity(vars.len());
                    for (slot, val_s) in vars.iter().zip(values.iter()) {
                        let d = Dec24::parse_str(val_s).unwrap_or(Dec24::ZERO);
                        pairs.push((*slot, d));
                    }
                    match eval_calc(&mut self.state, &expression, &pairs) {
                        Ok(out) => {
                            self.last_display = out.display.clone();
                            self.last_decimal = Some(out.value.dec.to_f64());
                            self.last_real = Some(out.value.clone());
                            self.showing_result = true;
                            self.push_history(&expression, &out.display);
                            self.screen = ScreenState::NormalInput;
                        }
                        Err(e) => self.enter_error(e),
                    }
                }
            }
            other => {
                apply_cell_edit(&mut cell_editor, other);
                self.screen = ScreenState::CalcPrompt {
                    expression,
                    vars,
                    idx,
                    values,
                    cell_editor,
                };
            }
        }
    }
}

/// Separates an expression from its store target on the input line (`3+5→A`).
const STORE_ARROW: char = '→';

fn split_store_target(line: &str) -> (&str, Option<&str>) {
    match line.rsplit_once(STORE_ARROW) {
        Some((expr, name)) if name == "M" || VarSlot::parse(name).is_some() => (expr, Some(name)),
        _ => (line, None),
    }
}

/// Variable named by the key pressed after `STO`.
fn sto_key_target(key_id: &str) -> Option<&'static str> {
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

fn apply_cell_edit(editor: &mut ExprEditor, action: KeyAction) {
    apply_expr_edit(editor, action, true);
}

fn apply_expr_edit(editor: &mut ExprEditor, action: KeyAction, math_input: bool) {
    match action {
        KeyAction::InsertText(t) => editor.insert_text(t),
        KeyAction::InsertVar(slot) => editor.insert_text(slot.name()),
        KeyAction::InsertTemplate(k) => editor.insert_template(k, math_input),
        KeyAction::Del => editor.delete_back(),
        KeyAction::Left => editor.move_left(),
        KeyAction::Right => editor.move_right(),
        KeyAction::Undo => editor.undo(),
        KeyAction::Ac => editor.clear(),
        _ => {}
    }
}

fn eval_cell_scalar(state: &mut MachineState, raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "0".to_string();
    }
    if let Ok(d) = Dec24::parse_str(trimmed) {
        return d.to_plain_string(15);
    }
    if let Ok(prog) = parse_program(trimmed)
        && prog.statements.len() == 1
        && let Statement::Expr(root) = prog.statements[0]
        && let Ok(rv) = crate::modes::m01_calculate::eval_single_expr(state, &prog.arena, root, false, None)
    {
        return rv.dec.to_plain_string(15);
    }
    trimmed.to_string()
}

fn find_first_equation_var(equation: &str) -> Result<VarSlot, CasioError> {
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
    if vars.contains(&VarSlot::X) {
        Ok(VarSlot::X)
    } else {
        Ok(vars[0])
    }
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

fn setup_submenu_lines(kind: SetupSubKind) -> (String, Vec<String>) {
    match kind {
        SetupSubKind::InputOutput => (
            "Input/Output".to_string(),
            vec![
                "1:MathI/MathO".to_string(),
                "2:MathI/DecimalO".to_string(),
                "3:LineI/LineO".to_string(),
                "4:LineI/DecimalO".to_string(),
            ],
        ),
        SetupSubKind::AngleUnit => (
            "Angle Unit".to_string(),
            vec![
                "1:Degree".to_string(),
                "2:Radian".to_string(),
                "3:Gradian".to_string(),
            ],
        ),
        SetupSubKind::NumberFormat => (
            "Number Format".to_string(),
            vec!["1:Fix".to_string(), "2:Sci".to_string(), "3:Norm".to_string()],
        ),
        SetupSubKind::NumberFormatFix => (
            "Fix (0~9)?".to_string(),
            vec!["Select digit 0~9".to_string()],
        ),
        SetupSubKind::NumberFormatSci => (
            "Sci (0~9)?".to_string(),
            vec!["Select digit 0~9".to_string()],
        ),
        SetupSubKind::NumberFormatNorm => (
            "Norm (1~2)?".to_string(),
            vec!["1:Norm 1".to_string(), "2:Norm 2".to_string()],
        ),
        SetupSubKind::EngineerSymbol => (
            "Engineer Symbol".to_string(),
            vec!["1:On".to_string(), "2:Off".to_string()],
        ),
        SetupSubKind::FractionResult => (
            "Fraction Result".to_string(),
            vec!["1:ab/c".to_string(), "2:d/c".to_string()],
        ),
        SetupSubKind::ComplexFormat => (
            "Complex".to_string(),
            vec!["1:a+bi".to_string(), "2:r∠θ".to_string()],
        ),
        SetupSubKind::StatFreq => (
            "Statistics Frequency".to_string(),
            vec!["1:On".to_string(), "2:Off".to_string()],
        ),
        SetupSubKind::EqnComplexRoots => (
            "Complex Roots".to_string(),
            vec!["1:On".to_string(), "2:Off".to_string()],
        ),
        SetupSubKind::TableMode => (
            "Table".to_string(),
            vec!["1:f(x)".to_string(), "2:f(x),g(x)".to_string()],
        ),
        SetupSubKind::RecurringDec => (
            "Recurring Dec".to_string(),
            vec!["1:On".to_string(), "2:Off".to_string()],
        ),
        SetupSubKind::DecimalMark => (
            "Decimal Mark".to_string(),
            vec!["1:Dot".to_string(), "2:Comma".to_string()],
        ),
        SetupSubKind::DigitSeparator => (
            "Digit Separator".to_string(),
            vec!["1:On".to_string(), "2:Off".to_string()],
        ),
        SetupSubKind::MultiLineFont => (
            "MultiLine Font".to_string(),
            vec!["1:Normal Font".to_string(), "2:Small Font".to_string()],
        ),
        SetupSubKind::Language => (
            "Language".to_string(),
            vec!["1:English".to_string(), "2:Tiếng Việt".to_string()],
        ),
    }
}

fn optn_menu_lines(mode: CalcMode, page: u8) -> (Vec<String>, bool) {
    match mode {
        CalcMode::Calculate => (
            vec![
                "1:Hyperbolic Func".to_string(),
                "2:Angle Unit".to_string(),
                "3:Engineer Symbol".to_string(),
            ],
            false,
        ),
        CalcMode::Complex => {
            if page == 0 {
                (
                    vec![
                        "1:Argument".to_string(),
                        "2:Conjugate".to_string(),
                        "3:Real Part".to_string(),
                        "4:Imaginary Part".to_string(),
                    ],
                    true,
                )
            } else {
                (vec!["1:▶r∠θ".to_string(), "2:▶a+bi".to_string()], false)
            }
        }
        CalcMode::BaseN => match page {
            0 => (
                vec![
                    "1:Neg(".to_string(),
                    "2:Not(".to_string(),
                    "3:and".to_string(),
                    "4:or".to_string(),
                ],
                true,
            ),
            1 => (
                vec![
                    "1:xor".to_string(),
                    "2:xnor".to_string(),
                    "3:d (DEC)".to_string(),
                    "4:h (HEX)".to_string(),
                ],
                true,
            ),
            _ => (
                vec!["1:b (BIN)".to_string(), "2:o (OCT)".to_string()],
                false,
            ),
        },
        CalcMode::Matrix => {
            if page == 0 {
                (
                    vec![
                        "1:Define Matrix".to_string(),
                        "2:Edit Matrix".to_string(),
                        "3:MatA  4:MatB".to_string(),
                        "5:MatC  6:MatD".to_string(),
                    ],
                    true,
                )
            } else {
                (
                    vec![
                        "1:MatAns".to_string(),
                        "2:Determinant".to_string(),
                        "3:Transposition".to_string(),
                        "4:Identity".to_string(),
                    ],
                    false,
                )
            }
        }
        CalcMode::Vector => {
            if page == 0 {
                (
                    vec![
                        "1:Define Vector".to_string(),
                        "2:Edit Vector".to_string(),
                        "3:VctA  4:VctB".to_string(),
                        "5:VctC  6:VctD".to_string(),
                    ],
                    true,
                )
            } else {
                (
                    vec![
                        "1:VctAns".to_string(),
                        "2:Dot Product".to_string(),
                        "3:Angle".to_string(),
                        "4:Unit Vector".to_string(),
                    ],
                    false,
                )
            }
        }
        CalcMode::Statistics => (
            vec![
                "1:Select Type".to_string(),
                "2:1-Variable Calc".to_string(),
                "3:Regression Calc".to_string(),
                "4:Data".to_string(),
            ],
            false,
        ),
        CalcMode::Verify => (
            vec![
                "1:=  2:≠  3:>".to_string(),
                "4:<  5:≥  6:≤".to_string(),
            ],
            false,
        ),
        CalcMode::Equation => (
            vec!["1:Simul Equation".to_string(), "2:Polynomial".to_string()],
            false,
        ),
        CalcMode::Inequality => (vec!["1:Select Degree".to_string()], false),
        CalcMode::Distribution => (vec!["1:Select Type".to_string()], false),
        CalcMode::Ratio => (vec!["1:Select Type".to_string()], false),
        CalcMode::Table => (vec!["1:Table".to_string()], false),
    }
}

fn calc_optn_sub_lines(kind: CalcOptnSubKind) -> (String, Vec<String>, bool, bool) {
    match kind {
        CalcOptnSubKind::Hyperbolic => (
            "Hyperbolic Func".to_string(),
            vec![
                "1:sinh  2:cosh  3:tanh".to_string(),
                "4:sinh⁻¹ 5:cosh⁻¹ 6:tanh⁻¹".to_string(),
            ],
            false,
            false,
        ),
        CalcOptnSubKind::AngleUnit => (
            "Angle Unit".to_string(),
            vec!["1:°".to_string(), "2:r".to_string(), "3:g".to_string()],
            false,
            false,
        ),
        CalcOptnSubKind::EngineerSymbol => {
            // 1–9, A, B in rows of three, each cell six characters wide
            let cells: Vec<String> = ENGINEER_SYMBOLS
                .iter()
                .zip("123456789AB".chars())
                .map(|((symbol, _), key)| format!("{key}:{symbol}"))
                .collect();
            let rows = cells.chunks(3).map(|row| row.join("   ")).collect();
            ("Engineer Symbol".to_string(), rows, false, false)
        }
    }
}

fn const_category_range(cat: u8) -> (usize, usize) {
    let total = SCIENTIFIC_CONSTANTS.len();
    match cat {
        0 => (0, 9.min(total)),              // Universal (9)
        1 => (9.min(total), 16.min(total)),  // Electromagnetic (7)
        2 => (16.min(total), 33.min(total)), // Atomic & Nuclear (17)
        _ => (33.min(total), total),         // Physico-Chem, Adopted Values & Other (14)
    }
}

fn const_menu_lines(category: Option<u8>, page: u8) -> (String, Vec<String>, bool, bool) {
    let Some(cat) = category else {
        return (
            "Scientific Const".to_string(),
            vec![
                "1:Universal".to_string(),
                "2:Electromagnetic".to_string(),
                "3:Atomic&Nuclear".to_string(),
                "4:Physico-Chem/Other".to_string(),
            ],
            false,
            false,
        );
    };
    let (start, end) = const_category_range(cat);
    let page_start = start + usize::from(page) * 4;
    let page_end = (page_start + 4).min(end);
    let mut lines = Vec::new();
    for (offset, spec) in SCIENTIFIC_CONSTANTS[page_start..page_end].iter().enumerate() {
        lines.push(format!("{}:{} = {}", offset + 1, spec.symbol, spec.value_str));
    }
    (
        format!("CONST Cat {} (P{})", cat + 1, page + 1),
        lines,
        page > 0,
        page_end < end,
    )
}

fn conv_category_range(cat: u8) -> (usize, usize) {
    let total = METRIC_CONVERSIONS.len();
    match cat {
        0 => (0, 12.min(total)),             // Length (12)
        1 => (12.min(total), 18.min(total)), // Area & Volume (6)
        2 => (18.min(total), 24.min(total)), // Mass & Velocity (6)
        _ => (24.min(total), total),         // Pressure, Energy, Power & Temperature (16)
    }
}

fn conv_menu_lines(category: Option<u8>, page: u8) -> (String, Vec<String>, bool, bool) {
    let Some(cat) = category else {
        return (
            "Metric Conv".to_string(),
            vec![
                "1:Length".to_string(),
                "2:Area & Volume".to_string(),
                "3:Mass & Velocity".to_string(),
                "4:Press/Energy/Temp".to_string(),
            ],
            false,
            false,
        );
    };
    let (start, end) = conv_category_range(cat);
    let page_start = start + usize::from(page) * 4;
    let page_end = (page_start + 4).min(end);
    let mut lines = Vec::new();
    for (offset, spec) in METRIC_CONVERSIONS[page_start..page_end].iter().enumerate() {
        lines.push(format!("{}:{}", offset + 1, spec.code));
    }
    (
        format!("CONV Cat {} (P{})", cat + 1, page + 1),
        lines,
        page > 0,
        page_end < end,
    )
}

