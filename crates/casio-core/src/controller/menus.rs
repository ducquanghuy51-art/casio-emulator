//! Menus and lists: `MENU`, `SETUP`, `RESET`, `OPTN`, `CONST`, `CONV`, type selection and the
//! "Select 1~4" questions. Labels come from the SSOT tables built out of `02-core-data/*.json`.

use crate::controller::editor::ExprEditor;
use crate::controller::engine::{CalcEngine, sto_key_target};
use crate::controller::grids::{dist_name, empty_stat_row};
use crate::controller::keymap::{KeyAction, digit_key_value, menu_shortcut_to_mode};
use crate::controller::menu_fsm::{ScreenState, initial_screen_for_mode};
use crate::modes::m06_statistics::StatType;
use crate::modes::m07_distribution::{DistType, MAX_DIST_LIST_LEN};
use crate::ssot::{
    METRIC_CONVERSIONS, MODES, MenuAction, MenuChoice, MenuSpec, SCIENTIFIC_CONSTANTS, SETUP_MENU,
    SUBMENU_STAT_REGRESSION, SUBMENU_STAT_REGRESSION_QUADRATIC, SetupId, SetupItem, find_optn_menu,
};
use crate::state::ResetKind;
use crate::types::{
    AngleUnit, CalcMode, ComplexFormat, DecimalMark, FractionResult, InputOutputFormat, ListView,
    NumberFormat, TableMode, UiLanguage,
};

/// Lines of full-size characters on one page.
const PAGE_ROWS: usize = 4;

/// Modes per line of the `MENU` grid.
const MENU_COLUMNS: usize = 4;

pub(super) const STAT_TYPES: [(StatType, &str); 8] = [
    (StatType::OneVar, "1-Variable"),
    (StatType::Linear, "y=a+bx"),
    (StatType::Quadratic, "y=a+bx+cx²"),
    (StatType::Logarithmic, "y=a+b·ln(x)"),
    (StatType::ExpE, "y=a·𝑒^(bx)"),
    (StatType::ExpAb, "y=a·b^x"),
    (StatType::Power, "y=a·x^b"),
    (StatType::Inverse, "y=a+b/x"),
];

pub(super) const DIST_TYPES: [DistType; 7] = [
    DistType::NormalPd,
    DistType::NormalCd,
    DistType::InverseNormal,
    DistType::BinomialPd,
    DistType::BinomialCd,
    DistType::PoissonPd,
    DistType::PoissonCd,
];

/// Keys that pick an item, as printed in front of it.
const ITEM_KEYS: [&str; 17] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C", "D", "E", "F", "M", "𝑥",
];

/// Item picked by a key: `1`–`9`, then the keys of `A`–`F`, `M`, `x`.
pub(super) fn chosen_item(key_id: &str) -> Option<usize> {
    if let Some(d) = digit_key_value(key_id) {
        return usize::from(d).checked_sub(1);
    }
    let name = sto_key_target(key_id)?;
    ITEM_KEYS
        .iter()
        .position(|k| *k == if name == "x" { "𝑥" } else { name })
}

/// Distinct categories of an SSOT table, in table order.
fn categories<T>(table: &'static [T], category: fn(&T) -> &'static str) -> Vec<&'static str> {
    let mut out = Vec::new();
    for item in table {
        if out.last() != Some(&category(item)) {
            out.push(category(item));
        }
    }
    out
}

fn const_categories() -> Vec<&'static str> {
    categories(&SCIENTIFIC_CONSTANTS, |c| c.category)
}

fn conv_categories() -> Vec<&'static str> {
    categories(&METRIC_CONVERSIONS, |c| c.category)
}

/// Single page of items `1:…`, `columns` per line.
fn numbered<'a>(labels: impl IntoIterator<Item = &'a str>, columns: usize) -> ListView {
    let cells: Vec<String> = labels
        .into_iter()
        .zip(ITEM_KEYS)
        .map(|(label, key)| format!("{key}:{label}"))
        .collect();
    ListView {
        rows: cells.chunks(columns).map(<[String]>::to_vec).collect(),
        columns,
        pages: 1,
        ..ListView::default()
    }
}

/// Page `page` of a one-column list that spreads over several pages.
fn paged(labels: &[&str], page: u8) -> ListView {
    let page = usize::from(page);
    let shown = labels
        .iter()
        .skip(page * PAGE_ROWS)
        .take(PAGE_ROWS)
        .copied();
    ListView {
        page,
        pages: labels.len().div_ceil(PAGE_ROWS),
        ..numbered(shown, 1)
    }
}

fn with_heading(heading: &str, mut list: ListView) -> ListView {
    list.rows.insert(0, vec![heading.to_string()]);
    list
}

fn question(lines: &[&str], prompt: &'static str) -> ListView {
    ListView {
        rows: lines.iter().map(|l| vec![(*l).to_string()]).collect(),
        columns: 1,
        pages: 1,
        prompt: Some(prompt),
        ..ListView::default()
    }
}

/// Title and content of `screen` when it is a menu or list. The title is not drawn on the LCD;
/// it only tells text shells where they are.
pub(super) fn list_of(screen: &ScreenState) -> Option<(String, ListView)> {
    let (title, list) = match screen {
        ScreenState::SetupMenu { page } => {
            let items = SETUP_MENU.get(usize::from(*page))?;
            let list = ListView {
                page: usize::from(*page),
                pages: SETUP_MENU.len(),
                ..numbered(items.iter().map(|i| i.label), 1)
            };
            ("SETUP", list)
        }
        ScreenState::SetupSubMenu { item, asking } => {
            let mut list = numbered(item.options.iter().map(|o| o.label), 1);
            if let Some(q) = item.question {
                list = with_heading(q, list);
            }
            list.prompt = asking.and_then(|i| item.options.get(i)?.prompt);
            (item.label, list)
        }
        ScreenState::ResetMenu {
            pending_confirm: None,
        } => ("RESET", with_heading("Reset?", numbered(RESET_TARGETS, 1))),
        ScreenState::OptnMenu { menu, page, .. } => {
            let shown = menu.pages.get(usize::from(*page))?;
            let mut cells = numbered(shown.items.iter().map(|i| i.label), 1)
                .rows
                .into_iter()
                .flatten();
            let list = ListView {
                rows: shown
                    .rows
                    .iter()
                    .map(|n| cells.by_ref().take(*n).collect())
                    .collect(),
                columns: shown.rows.iter().copied().max().unwrap_or(1),
                page: usize::from(*page),
                pages: menu.pages.len(),
                ..ListView::default()
            };
            (menu.title, list)
        }
        ScreenState::ConstMenu {
            category: None,
            page,
        } => ("CONST", paged(&const_categories(), *page)),
        ScreenState::ConstMenu {
            category: Some(cat),
            ..
        } => {
            let name = *const_categories().get(usize::from(*cat))?;
            let symbols = SCIENTIFIC_CONSTANTS
                .iter()
                .filter(|c| c.category == name)
                .map(|c| c.lcd);
            let list = ListView {
                small: true,
                ..numbered(symbols, 3)
            };
            (name, list)
        }
        ScreenState::ConvMenu {
            category: None,
            page,
        } => ("CONV", paged(&conv_categories(), *page)),
        ScreenState::ConvMenu {
            category: Some(cat),
            ..
        } => {
            let name = *conv_categories().get(usize::from(*cat))?;
            let labels = METRIC_CONVERSIONS
                .iter()
                .filter(|c| c.category == name)
                .map(|c| c.label);
            let list = ListView {
                small: true,
                ..numbered(labels, 2)
            };
            (name, list)
        }
        ScreenState::MatrixSelectSlot { edit_existing } => {
            let title = if *edit_existing {
                "Edit Matrix"
            } else {
                "Define Matrix"
            };
            let slots = numbered(["MatA", "MatB", "MatC", "MatD"], 2);
            (title, with_heading(title, slots))
        }
        ScreenState::MatrixSelectRows { slot } => (
            "Number of Rows",
            question(&[slot.name(), "Number of Rows?"], "Select 1~4"),
        ),
        ScreenState::MatrixSelectCols { slot, .. } => (
            "Number of Columns",
            question(&[slot.name(), "Number of", "     Columns?"], "Select 1~4"),
        ),
        ScreenState::VectorSelectSlot { edit_existing } => {
            let title = if *edit_existing {
                "Edit Vector"
            } else {
                "Define Vector"
            };
            let slots = numbered(["VctA", "VctB", "VctC", "VctD"], 2);
            (title, with_heading(title, slots))
        }
        ScreenState::VectorSelectDim { slot } => (
            "Dimension",
            question(&[slot.name(), "Dimension?"], "Select 2~3"),
        ),
        ScreenState::StatSelectType { page } => (
            "Statistics",
            paged(&STAT_TYPES.map(|(_, label)| label), *page),
        ),
        ScreenState::DistSelectType { page } => {
            ("Distribution", paged(&DIST_TYPES.map(dist_name), *page))
        }
        ScreenState::DistListOrVar { .. } => ("Distribution", numbered(["List", "Variable"], 1)),
        ScreenState::EqnSelectType => (
            "Equation/Func",
            numbered(["Simul Equation", "Polynomial"], 1),
        ),
        ScreenState::EqnSimulSelectN => (
            "Number of Unknowns",
            question(
                &["Simul Equation", "Number of", "     Unknowns?"],
                "Select 2~4",
            ),
        ),
        ScreenState::EqnPolySelectDeg | ScreenState::IneqSelectDeg => (
            "Polynomial Degree",
            question(&["Polynomial", "Degree?"], "Select 2~4"),
        ),
        ScreenState::IneqSelectOp { degree } => {
            let poly = match degree {
                2 => "ax²+bx+c",
                3 => "ax³+bx²+cx+d",
                _ => "ax⁴+bx³+•••+e",
            };
            let choices = [">", "<", "≥", "≤"].map(|op| format!("{poly}{op}0"));
            (
                "Inequality",
                numbered(choices.iter().map(String::as_str), 1),
            )
        }
        ScreenState::RatioSelectType => ("Ratio", numbered(["A:B=X:D", "A:B=C:X"], 1)),
        _ => return None,
    };
    let title = if list.pages > 1 {
        format!("{title} ({}/{})", list.page + 1, list.pages)
    } else {
        title.to_string()
    };
    Some((title, list))
}

pub(super) const RESET_TARGETS: [&str; 3] = ["Setup Data", "Memory", "Initialize All"];

pub(super) fn reset_target(choice: u8) -> &'static str {
    RESET_TARGETS
        .get(usize::from(choice).wrapping_sub(1))
        .copied()
        .unwrap_or(RESET_TARGETS[2])
}

/// Previous or next page; the calculator wraps around (`SETUP ▲ 1` reaches Language).
fn turn_page(page: u8, pages: usize, action: &KeyAction) -> Option<u8> {
    let pages = u8::try_from(pages).ok().filter(|p| *p > 0)?;
    match action {
        KeyAction::Down => Some((page + 1) % pages),
        KeyAction::Up => Some((page + pages - 1) % pages),
        _ => None,
    }
}

/// Editor of a screen reference, shared or mutable.
macro_rules! editor_of {
    ($screen:expr) => {
        match $screen {
            ScreenState::TableInputFx { editor } | ScreenState::TableInputGx { editor, .. } => {
                Some(editor)
            }
            ScreenState::CalcPrompt { cell_editor, .. }
            | ScreenState::SolvePrompt { cell_editor, .. }
            | ScreenState::MatrixGrid { cell_editor, .. }
            | ScreenState::VectorGrid { cell_editor, .. }
            | ScreenState::StatTable { cell_editor, .. }
            | ScreenState::DistListEditor { cell_editor, .. }
            | ScreenState::DistParamForm { cell_editor, .. }
            | ScreenState::TableRangeForm { cell_editor, .. }
            | ScreenState::TableResult { cell_editor, .. }
            | ScreenState::EqnSimulGrid { cell_editor, .. }
            | ScreenState::EqnPolyGrid { cell_editor, .. }
            | ScreenState::IneqGrid { cell_editor, .. }
            | ScreenState::RatioGrid { cell_editor, .. } => Some(cell_editor),
            _ => None,
        }
    };
}

/// Editor that receives typed text on screens other than `NormalInput`.
fn entry_editor(screen: &mut ScreenState) -> Option<&mut ExprEditor> {
    editor_of!(screen)
}

impl CalcEngine {
    /// Editor that takes what is typed now, and whether it takes templates.
    fn typing_editor(&self) -> (&ExprEditor, bool) {
        let math_input = self.state.is_math_input();
        match &self.screen {
            ScreenState::TableInputFx { editor } | ScreenState::TableInputGx { editor, .. } => {
                (editor, math_input)
            }
            screen => match editor_of!(screen) {
                Some(cell) => (cell, false),
                None => (&self.editor, math_input),
            },
        }
    }

    /// The cursor is the one of `INS`: `_` in `LineI`, `▸` in `MathI`.
    pub fn is_overwrite(&self) -> bool {
        let (editor, math_input) = self.typing_editor();
        editor.is_overwrite(math_input)
    }

    /// 10 bytes or less are left in the line: the cursor is a block.
    pub fn is_line_nearly_full(&self) -> bool {
        self.typing_editor().0.is_nearly_full()
    }

    /// Routes a key to the current screen and keeps the trail that `LEFT` follows back through lists.
    pub(super) fn dispatch(&mut self, key_id: &str, action: KeyAction) {
        if matches!(action, KeyAction::OpenOptn)
            && (self.screen == ScreenState::NormalInput || entry_editor(&mut self.screen).is_some())
        {
            self.open_optn();
            return;
        }
        if list_of(&self.screen).is_none() {
            self.dispatch_on_screen(key_id, action);
            return;
        }
        if matches!(action, KeyAction::Left) {
            if let Some(previous) = self.menu_stack.pop() {
                self.screen = previous;
            }
            return;
        }
        let before = self.screen.clone();
        let deeper = !matches!(action, KeyAction::Up | KeyAction::Down | KeyAction::Ac);
        let cancelled = matches!(action, KeyAction::Ac);
        self.dispatch_on_screen(key_id, action);
        if cancelled || list_of(&self.screen).is_none() {
            self.menu_stack.clear();
        } else if deeper && self.screen != before {
            self.menu_stack.push(before);
        }
    }

    pub(super) fn handle_main_menu(&mut self, selected: usize, key_id: &str, action: &KeyAction) {
        let last = MODES.len() - 1;
        let selected = match action {
            // Sideways the grid is one ring
            KeyAction::Right => (selected + 1) % MODES.len(),
            KeyAction::Left => (selected + last) % MODES.len(),
            KeyAction::Down if selected + MENU_COLUMNS <= last => selected + MENU_COLUMNS,
            KeyAction::Up if selected >= MENU_COLUMNS => selected - MENU_COLUMNS,
            KeyAction::Ac => {
                self.screen = ScreenState::NormalInput;
                return;
            }
            _ => selected,
        };
        let mode = menu_shortcut_to_mode(key_id).or_else(|| {
            matches!(action, KeyAction::Execute)
                .then(|| CalcMode::parse(MODES.get(selected)?.menu_code))
                .flatten()
        });
        match mode {
            Some(mode) => {
                self.set_mode_direct(mode);
                self.screen = initial_screen_for_mode(mode);
            }
            None => self.screen = ScreenState::MainMenu { selected },
        }
    }

    pub(super) fn handle_setup_menu(&mut self, page: u8, key_id: &str, action: &KeyAction) {
        if matches!(action, KeyAction::Ac) {
            self.screen = ScreenState::NormalInput;
            return;
        }
        if let Some(page) = turn_page(page, SETUP_MENU.len(), action) {
            self.screen = ScreenState::SetupMenu { page };
            return;
        }
        let chosen = chosen_item(key_id).and_then(|i| SETUP_MENU.get(usize::from(page))?.get(i));
        self.screen = match chosen {
            Some(item) if item.id == SetupId::Contrast => ScreenState::Contrast,
            Some(item) => ScreenState::SetupSubMenu { item, asking: None },
            None => ScreenState::SetupMenu { page },
        };
    }

    pub(super) fn handle_setup_submenu(
        &mut self,
        item: &'static SetupItem,
        asking: Option<usize>,
        key_id: &str,
        action: &KeyAction,
    ) {
        self.screen = ScreenState::NormalInput;
        if matches!(action, KeyAction::Ac) {
            return;
        }
        let setup = &mut self.state.setup;
        if let Some(format) = asking {
            let digits = match (format, digit_key_value(key_id)) {
                (0, Some(d)) => Some(NumberFormat::Fix(d)),
                (1, Some(d)) => Some(NumberFormat::Sci(d)),
                (2, Some(1)) => Some(NumberFormat::Norm1),
                (2, Some(2)) => Some(NumberFormat::Norm2),
                _ => None,
            };
            match digits {
                Some(number_format) => setup.number_format = number_format,
                None => self.screen = ScreenState::SetupSubMenu { item, asking },
            }
            return;
        }
        let Some((i, option)) = chosen_item(key_id).and_then(|i| Some((i, item.options.get(i)?)))
        else {
            self.screen = ScreenState::SetupSubMenu { item, asking };
            return;
        };
        if option.prompt.is_some() {
            self.screen = ScreenState::SetupSubMenu {
                item,
                asking: Some(i),
            };
            return;
        }
        let first = i == 0;
        match item.id {
            SetupId::InputOutput => {
                let format = match i {
                    0 => InputOutputFormat::MathIMathO,
                    1 => InputOutputFormat::MathIDecimalO,
                    2 => InputOutputFormat::LineILineO,
                    _ => InputOutputFormat::LineIDecimalO,
                };
                // Manual, p. 45
                if std::mem::replace(&mut setup.input_output, format) != format {
                    self.state.memory.clear_history();
                    self.forget_former_result();
                }
            }
            SetupId::AngleUnit => {
                setup.angle_unit = match i {
                    0 => AngleUnit::Degree,
                    1 => AngleUnit::Radian,
                    _ => AngleUnit::Gradian,
                }
            }
            SetupId::EngineerSymbol => setup.engineer_symbol = first,
            SetupId::FractionResult => {
                setup.fraction_result = if first {
                    FractionResult::Mixed
                } else {
                    FractionResult::Improper
                }
            }
            SetupId::Complex => {
                setup.complex_format = if first {
                    ComplexFormat::Rectangular
                } else {
                    ComplexFormat::Polar
                }
            }
            SetupId::Statistics => setup.stat_freq = first,
            SetupId::EquationFunc => setup.eqn_complex_roots = first,
            SetupId::Table => {
                setup.table_mode = if first {
                    TableMode::SingleFx
                } else {
                    TableMode::DualFxGx
                }
            }
            SetupId::RecurringDec => setup.recurring_dec = first,
            SetupId::DecimalMark => {
                setup.decimal_mark = if first {
                    DecimalMark::Dot
                } else {
                    DecimalMark::Comma
                }
            }
            SetupId::DigitSeparator => setup.digit_separator = first,
            SetupId::Language => {
                setup.language = if first {
                    UiLanguage::English
                } else {
                    UiLanguage::Vietnamese
                }
            }
            // Number Format always asks for a digit; Contrast has its own screen
            SetupId::NumberFormat | SetupId::Contrast => {}
        }
    }

    pub(super) fn handle_reset_menu(
        &mut self,
        pending: Option<u8>,
        key_id: &str,
        action: &KeyAction,
    ) {
        self.screen = match (pending, action) {
            (_, KeyAction::Ac) => ScreenState::NormalInput,
            (None, _) => ScreenState::ResetMenu {
                pending_confirm: digit_key_value(key_id).filter(|d| (1..=3).contains(d)),
            },
            (Some(choice), KeyAction::Execute) => {
                match choice {
                    1 => self.state.reset(ResetKind::SetupData),
                    2 => self.state.reset(ResetKind::Memory),
                    _ => self.reset_all(),
                }
                ScreenState::ResetDone { choice }
            }
            (Some(_), _) => ScreenState::ResetMenu {
                pending_confirm: pending,
            },
        };
    }

    fn open_optn(&mut self) {
        let one_var = matches!(self.state.memory.stat_type, None | Some(StatType::OneVar));
        let context = match &self.screen {
            ScreenState::MatrixGrid { .. } => "matrix_editor",
            ScreenState::VectorGrid { .. } => "vector_editor",
            ScreenState::StatTable { .. } if one_var => "stat_editor_1var",
            ScreenState::StatTable { .. } => "stat_editor_2var",
            ScreenState::DistListEditor { .. } => "distribution_list",
            _ => match self.state.mode {
                CalcMode::Matrix => "matrix_calculation_screen",
                CalcMode::Vector => "vector_calculation_screen",
                CalcMode::Statistics if one_var => "stat_calc_1var",
                CalcMode::Statistics => "stat_calc_2var",
                _ => "",
            },
        };
        if let Some(menu) = find_optn_menu(self.state.mode.mode_id(), context) {
            let return_to = std::mem::replace(&mut self.screen, ScreenState::NormalInput);
            self.screen = ScreenState::OptnMenu {
                menu,
                page: 0,
                return_to: Box::new(return_to),
            };
        }
    }

    pub(super) fn handle_optn_menu(
        &mut self,
        menu: &'static MenuSpec,
        page: u8,
        return_to: Box<ScreenState>,
        key_id: &str,
        action: &KeyAction,
    ) {
        if matches!(action, KeyAction::Ac) {
            self.screen = *return_to;
            return;
        }
        if let Some(page) = turn_page(page, menu.pages.len(), action) {
            self.screen = ScreenState::OptnMenu {
                menu,
                page,
                return_to,
            };
            return;
        }
        let item =
            chosen_item(key_id).and_then(|i| menu.pages.get(usize::from(page))?.items.get(i));
        match item.map(|i| i.choice) {
            None => {
                self.screen = ScreenState::OptnMenu {
                    menu,
                    page,
                    return_to,
                };
            }
            Some(MenuChoice::Token(token)) => {
                self.screen = *return_to;
                match entry_editor(&mut self.screen) {
                    Some(editor) => editor.insert_text(token),
                    None => self.handle_normal_input("", KeyAction::InsertText(token)),
                }
            }
            Some(MenuChoice::Submenu(submenu)) => {
                let quadratic = self.state.memory.stat_type == Some(StatType::Quadratic);
                let menu = if quadratic && *submenu == SUBMENU_STAT_REGRESSION {
                    &SUBMENU_STAT_REGRESSION_QUADRATIC
                } else {
                    submenu
                };
                self.screen = ScreenState::OptnMenu {
                    menu,
                    page: 0,
                    return_to,
                };
            }
            Some(MenuChoice::Action(action)) => self.run_menu_action(action, *return_to),
        }
    }

    fn run_menu_action(&mut self, action: MenuAction, return_to: ScreenState) {
        self.screen = match action {
            MenuAction::DefineMatrix | MenuAction::EditMatrix => ScreenState::MatrixSelectSlot {
                edit_existing: action == MenuAction::EditMatrix,
            },
            MenuAction::DefineVector | MenuAction::EditVector => ScreenState::VectorSelectSlot {
                edit_existing: action == MenuAction::EditVector,
            },
            MenuAction::CalcScreen => {
                self.editor.clear();
                ScreenState::NormalInput
            }
            MenuAction::StatSelectType => ScreenState::StatSelectType { page: 0 },
            MenuAction::StatVariableCalc | MenuAction::StatRegressionCalc => {
                self.execute_stat_calc(action == MenuAction::StatRegressionCalc);
                return;
            }
            MenuAction::StatData => match self.state.memory.stat_type {
                Some(stat_type) => ScreenState::StatTable {
                    stat_type,
                    rows: self.state.memory.stat_rows.clone(),
                    row_idx: 0,
                    col_idx: 0,
                    top: 0,
                    cell_editor: ExprEditor::new(),
                },
                None => ScreenState::StatSelectType { page: 0 },
            },
            MenuAction::StatInsertRow | MenuAction::StatDeleteAll => {
                let clear = action == MenuAction::StatDeleteAll;
                let mut table = return_to;
                match &mut table {
                    ScreenState::StatTable {
                        stat_type,
                        rows,
                        row_idx,
                        top,
                        cell_editor,
                        ..
                    } => {
                        cell_editor.clear();
                        let capacity = stat_type.max_rows(self.state.setup.stat_freq);
                        edit_rows(rows, clear, row_idx, top, capacity, empty_stat_row());
                        self.state.memory.stat_rows = rows.clone();
                    }
                    ScreenState::DistListEditor {
                        items,
                        probs,
                        row,
                        col,
                        top,
                        cell_editor,
                        ..
                    } => {
                        cell_editor.clear();
                        probs.clear();
                        *col = 0;
                        edit_rows(items, clear, row, top, MAX_DIST_LIST_LEN, "0".to_string());
                    }
                    _ => {}
                }
                table
            }
            MenuAction::DistSelectType => ScreenState::DistSelectType { page: 0 },
            MenuAction::EqnSimul => ScreenState::EqnSimulSelectN,
            MenuAction::EqnPoly => ScreenState::EqnPolySelectDeg,
            MenuAction::IneqPoly => ScreenState::IneqSelectDeg,
            MenuAction::RatioSelectType => ScreenState::RatioSelectType,
        };
    }

    pub(super) fn handle_const_menu(
        &mut self,
        category: Option<u8>,
        page: u8,
        key_id: &str,
        action: &KeyAction,
    ) {
        self.screen = ScreenState::NormalInput;
        if matches!(action, KeyAction::Ac) {
            return;
        }
        let names = const_categories();
        let chosen = match category {
            None => match pick_category(names.len(), page, key_id, action) {
                Ok(category) => Err((Some(category), 0)),
                Err(page) => Err((None, page)),
            },
            Some(cat) => chosen_item(key_id)
                .and_then(|i| {
                    let name = names.get(usize::from(cat))?;
                    SCIENTIFIC_CONSTANTS
                        .iter()
                        .filter(|c| c.category == *name)
                        .nth(i)
                })
                .ok_or((category, page)),
        };
        match chosen {
            Ok(constant) => self
                .editor
                .insert_text(&format!("CONST({})", constant.lcd)),
            Err((category, page)) => self.screen = ScreenState::ConstMenu { category, page },
        }
    }

    pub(super) fn handle_conv_menu(
        &mut self,
        category: Option<u8>,
        page: u8,
        key_id: &str,
        action: &KeyAction,
    ) {
        self.screen = ScreenState::NormalInput;
        if matches!(action, KeyAction::Ac) {
            return;
        }
        let names = conv_categories();
        let chosen = match category {
            None => match pick_category(names.len(), page, key_id, action) {
                Ok(category) => Err((Some(category), 0)),
                Err(page) => Err((None, page)),
            },
            Some(cat) => chosen_item(key_id)
                .and_then(|i| {
                    let name = names.get(usize::from(cat))?;
                    METRIC_CONVERSIONS
                        .iter()
                        .filter(|c| c.category == *name)
                        .nth(i)
                })
                .ok_or((category, page)),
        };
        match chosen {
            Ok(conversion) => self
                .editor
                .insert_text(&format!("CONV({})", conversion.label)),
            Err((category, page)) => self.screen = ScreenState::ConvMenu { category, page },
        }
    }
}

/// `Insert Row` above the highlighted one, or `Delete All`.
fn edit_rows<T>(
    rows: &mut Vec<T>,
    clear: bool,
    row: &mut usize,
    top: &mut usize,
    capacity: usize,
    empty: T,
) {
    if clear {
        rows.clear();
        (*row, *top) = (0, 0);
    } else if *row < rows.len() && rows.len() < capacity {
        rows.insert(*row, empty);
    }
}

/// Category picked on a `CONST`/`CONV` page, or the page to show next.
fn pick_category(count: usize, page: u8, key_id: &str, action: &KeyAction) -> Result<u8, u8> {
    if let Some(page) = turn_page(page, count.div_ceil(PAGE_ROWS), action) {
        return Err(page);
    }
    chosen_item(key_id)
        .filter(|i| *i < PAGE_ROWS)
        .map(|i| usize::from(page) * PAGE_ROWS + i)
        .filter(|i| *i < count)
        .and_then(|i| u8::try_from(i).ok())
        .ok_or(page)
}
