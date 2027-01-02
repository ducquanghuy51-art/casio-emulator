//! Screens filled in cell by cell: matrices and vectors, coefficients, forms, tables, and the
//! questions of `CALC` and `SOLVE`. Results are in `results.rs`.

use crate::controller::editor::ExprEditor;
use crate::controller::engine::{CalcEngine, apply_expr_edit};
use crate::controller::keymap::KeyAction;
use crate::controller::menu_fsm::ScreenState;
use crate::formatter::format_decimal;
use crate::kernel::dec24::Dec24;
use crate::modes::m01_calculate::eval_single_expr;
use crate::modes::m02_complex::eval_complex_expression;
use crate::modes::m06_statistics::StatType;
use crate::modes::m07_distribution::{DistType, MAX_DIST_LIST_LEN};
use crate::modes::m08_table::{TableCell, eval_table_row_at};
use crate::modes::m10_inequality::IneqOp;
use crate::modes::m12_ratio::RatioType;
use crate::parser::parser::{Statement, parse_program};
use crate::state::{MachineState, MatrixData, StoredScalar, VectorData};
use crate::types::{
    CalcMode, CasioError, CasioErrorCode, CellsLayout, CellsView, LineSyntax, VarSlot,
};

/// Rows of a table on the screen.
const TABLE_ROWS: usize = 4;
/// Fields of a form on the screen, below its title.
const FORM_ROWS: usize = 3;
/// Characters in a cell.
const CELL_WIDTH: usize = 6;

/// Rows `(x, y, freq)` start out as this.
pub(super) fn empty_stat_row() -> (String, String, String) {
    ("0".into(), "0".into(), "1".into())
}

/// What a key did to a grid.
enum Step {
    Stay,
    /// A cell has a new value.
    Changed,
    /// `AC` with nothing typed.
    Leave,
    /// `=` after all cells were passed.
    Solve,
}

/// Cells filled in from left to right, top to bottom.
struct Grid<'a> {
    cells: &'a mut [String],
    cols: usize,
    idx: &'a mut usize,
    /// All cells were passed once, so `=` solves; `None` if there is nothing to solve.
    done: Option<&'a mut bool>,
    editor: &'a mut ExprEditor,
}

impl<'a> Grid<'a> {
    fn of(screen: &'a mut ScreenState) -> Option<Self> {
        let (cells, cols, idx, done, editor): (&mut [String], _, _, _, _) = match screen {
            ScreenState::MatrixGrid {
                cols,
                cells,
                cursor,
                cell_editor,
                ..
            } => (cells, usize::from(*cols), cursor, None, cell_editor),
            ScreenState::VectorGrid {
                cells,
                cursor,
                cell_editor,
                ..
            } => (cells, 1, cursor, None, cell_editor),
            ScreenState::DistParamForm {
                values,
                idx,
                committed_all,
                cell_editor,
                ..
            } => (values, 1, idx, Some(committed_all), cell_editor),
            ScreenState::TableRangeForm {
                values,
                idx,
                committed_all,
                cell_editor,
                ..
            } => (values, 1, idx, Some(committed_all), cell_editor),
            ScreenState::EqnSimulGrid {
                unknowns,
                cells,
                idx,
                committed_all,
                cell_editor,
            } => (cells, *unknowns + 1, idx, Some(committed_all), cell_editor),
            ScreenState::EqnPolyGrid {
                cells,
                idx,
                committed_all,
                cell_editor,
                ..
            }
            | ScreenState::IneqGrid {
                cells,
                idx,
                committed_all,
                cell_editor,
                ..
            } => (cells, POLY_COLUMNS, idx, Some(committed_all), cell_editor),
            ScreenState::RatioGrid {
                cells,
                idx,
                committed_all,
                cell_editor,
                ..
            } => (cells, 3, idx, Some(committed_all), cell_editor),
            _ => return None,
        };
        Some(Self {
            cells,
            cols,
            idx,
            done,
            editor,
        })
    }

    fn press(mut self, state: &mut MachineState, action: KeyAction) -> Result<Step, CasioError> {
        let last = self.cells.len().saturating_sub(1);
        if self.editor.is_empty() {
            let idx = *self.idx;
            match action {
                KeyAction::Left => *self.idx = idx.saturating_sub(1),
                KeyAction::Right => *self.idx = (idx + 1).min(last),
                KeyAction::Up if idx >= self.cols => *self.idx -= self.cols,
                // A short last row is entered at its end
                KeyAction::Down if idx / self.cols < last / self.cols => {
                    *self.idx = (idx + self.cols).min(last);
                }
                KeyAction::Ac => return Ok(Step::Leave),
                KeyAction::Execute if self.done.as_ref().is_some_and(|done| **done) => {
                    return Ok(Step::Solve);
                }
                KeyAction::Execute => self.advance(last),
                other => edit_cell(self.editor, other),
            }
            return Ok(Step::Stay);
        }
        if !matches!(action, KeyAction::Execute) {
            edit_cell(self.editor, action);
            return Ok(Step::Stay);
        }
        let value = eval_cell(state, self.editor)?;
        self.cells[*self.idx] = value;
        self.editor.clear();
        self.advance(last);
        Ok(Step::Changed)
    }

    fn advance(&mut self, last: usize) {
        if *self.idx < last {
            *self.idx += 1;
        } else if let Some(done) = &mut self.done {
            **done = true;
        }
    }
}

const POLY_COLUMNS: usize = 3;

/// Highlighted cell of a table that scrolls.
struct Cursor<'a> {
    row: &'a mut usize,
    col: &'a mut usize,
    top: &'a mut usize,
}

impl Cursor<'_> {
    /// Moves with an arrow key; false for any other key.
    fn press(&mut self, action: &KeyAction, rows: usize, cols: usize) -> bool {
        match action {
            KeyAction::Left => *self.col = self.col.saturating_sub(1),
            KeyAction::Right => *self.col = (*self.col + 1).min(cols - 1),
            KeyAction::Up => self.go(self.row.saturating_sub(1)),
            KeyAction::Down => self.go((*self.row + 1).min(rows.saturating_sub(1))),
            _ => return false,
        }
        true
    }

    fn go(&mut self, row: usize) {
        *self.row = row;
        *self.top = (*self.top).clamp((row + 1).saturating_sub(TABLE_ROWS), row);
    }
}

/// Fields of `(x, y, freq)` shown as columns.
pub(super) fn stat_columns(stat_type: StatType, freq: bool) -> &'static [usize] {
    match (stat_type == StatType::OneVar, freq) {
        (true, false) => &[0],
        (true, true) => &[0, 2],
        (false, false) => &[0, 1],
        (false, true) => &[0, 1, 2],
    }
}

impl CalcEngine {
    pub(super) fn handle_grid(&mut self, mut screen: ScreenState, action: KeyAction) {
        let Some(grid) = Grid::of(&mut screen) else {
            self.screen = screen;
            return;
        };
        match grid.press(&mut self.state, action) {
            Err(e) => self.fail_on(screen, e),
            Ok(Step::Solve) => self.solve_grid(screen),
            Ok(Step::Leave) => self.leave_grid(screen),
            Ok(Step::Changed) => {
                self.keep_cells(&screen);
                self.screen = screen;
            }
            Ok(Step::Stay) => self.screen = screen,
        }
    }

    /// `MatA`–`MatD`, `VctA`–`VctD` follow their editor.
    fn keep_cells(&mut self, screen: &ScreenState) {
        match screen {
            ScreenState::MatrixGrid {
                slot,
                rows,
                cols,
                cells,
                ..
            } => self.state.memory.set_matrix(
                *slot,
                MatrixData {
                    rows: *rows,
                    cols: *cols,
                    entries: cells.clone(),
                },
            ),
            ScreenState::VectorGrid {
                slot, dim, cells, ..
            } => self.state.memory.set_vector(
                *slot,
                VectorData {
                    dim: *dim,
                    entries: cells.clone(),
                },
            ),
            _ => {}
        }
    }

    /// `AC` on an editor with nothing typed.
    fn leave_grid(&mut self, mut screen: ScreenState) {
        // Coefficients go back to 0, the terms of a proportion to 1 (manual pp. 165, 172, 178)
        let initial = match &screen {
            ScreenState::MatrixGrid { .. } | ScreenState::VectorGrid { .. } => {
                self.editor.clear();
                self.screen = ScreenState::NormalInput;
                return;
            }
            ScreenState::TableRangeForm { fx, .. } => {
                self.screen = table_function(fx, self.state.line_syntax());
                return;
            }
            ScreenState::DistParamForm { .. } => None,
            ScreenState::RatioGrid { .. } => Some("1"),
            _ => Some("0"),
        };
        if let (Some(initial), Some(grid)) = (initial, Grid::of(&mut screen)) {
            grid.cells.fill(initial.to_string());
            *grid.idx = 0;
            if let Some(done) = grid.done {
                *done = false;
            }
        }
        self.screen = screen;
    }

    pub(super) fn handle_stat_table(&mut self, mut screen: ScreenState, action: KeyAction) {
        let ScreenState::StatTable {
            stat_type,
            rows,
            row_idx,
            col_idx,
            top,
            cell_editor,
        } = &mut screen
        else {
            return;
        };
        let freq = self.state.setup.stat_freq;
        let columns = stat_columns(*stat_type, freq);
        let mut cursor = Cursor {
            row: row_idx,
            col: col_idx,
            top,
        };
        if cell_editor.is_empty() {
            match action {
                // Calculation screen; the data stays and OPTN › Data brings the table back
                KeyAction::Ac => {
                    self.state.memory.clear_history();
                    self.editor.clear();
                    self.showing_result = false;
                    self.screen = ScreenState::NormalInput;
                    return;
                }
                KeyAction::Del if *cursor.row < rows.len() => {
                    rows.remove(*cursor.row);
                    self.state.memory.stat_rows = rows.clone();
                }
                _ if cursor.press(&action, rows.len() + 1, columns.len()) => {}
                other => edit_cell(cell_editor, other),
            }
        } else if matches!(action, KeyAction::Execute) {
            let row = *cursor.row;
            if row >= rows.len() && rows.len() >= stat_type.max_rows(freq) {
                self.fail_on(screen, CasioError::new(CasioErrorCode::InsufficientMem));
                return;
            }
            let value = match eval_cell(&mut self.state, cell_editor) {
                Ok(value) => value,
                Err(e) => return self.fail_on(screen, e),
            };
            if row >= rows.len() {
                rows.push(empty_stat_row());
            }
            let fields = &mut rows[row];
            *[&mut fields.0, &mut fields.1, &mut fields.2][columns[*cursor.col]] = value;
            self.state.memory.stat_rows = rows.clone();
            cell_editor.clear();
            cursor.go(row + 1);
        } else {
            edit_cell(cell_editor, action);
        }
        self.screen = screen;
    }

    pub(super) fn handle_dist_list_editor(&mut self, mut screen: ScreenState, action: KeyAction) {
        let ScreenState::DistListEditor {
            dist_type,
            items,
            probs,
            row,
            col,
            top,
            cell_editor,
        } = &mut screen
        else {
            return;
        };
        let mut cursor = Cursor { row, col, top };
        if cell_editor.is_empty() {
            match action {
                // From the list to N, p or λ
                KeyAction::Execute => {
                    self.screen = param_form(*dist_type, Some(std::mem::take(items)));
                    return;
                }
                KeyAction::Ac if !probs.is_empty() => {
                    self.screen = param_form(*dist_type, Some(std::mem::take(items)));
                    return;
                }
                KeyAction::Del if *cursor.row < items.len() => {
                    items.remove(*cursor.row);
                    probs.clear();
                    *cursor.col = 0;
                }
                _ if cursor.press(&action, items.len() + 1, 2) => {}
                // Only x can be typed
                other if *cursor.col == 0 => edit_cell(cell_editor, other),
                _ => {}
            }
        } else if matches!(action, KeyAction::Execute) {
            let row = *cursor.row;
            if row >= items.len() && items.len() >= MAX_DIST_LIST_LEN {
                self.fail_on(screen, CasioError::new(CasioErrorCode::RangeError));
                return;
            }
            let value = match eval_cell(&mut self.state, cell_editor) {
                Ok(value) => value,
                Err(e) => return self.fail_on(screen, e),
            };
            match items.get_mut(row) {
                Some(item) => *item = value,
                None => items.push(value),
            }
            probs.clear();
            cell_editor.clear();
            cursor.go(row + 1);
        } else {
            edit_cell(cell_editor, action);
        }
        self.screen = screen;
    }

    pub(super) fn handle_table_result(&mut self, mut screen: ScreenState, action: KeyAction) {
        let ScreenState::TableResult {
            fx,
            gx,
            step,
            rows,
            row,
            col,
            top,
            cell_editor,
        } = &mut screen
        else {
            return;
        };
        let columns = if gx.is_some() { 3 } else { 2 };
        let mut cursor = Cursor { row, col, top };
        let at = *cursor.row;
        let new_x = if cell_editor.is_empty() {
            // `=` or `+` continues from the row above by one step, `-` the other way (manual p. 163)
            let above = at.checked_sub(1).map(|i| rows[i].x);
            let step = Dec24::parse_str(step).unwrap_or(Dec24::ONE);
            match (action, above) {
                (KeyAction::Ac, _) => {
                    self.showing_result = false;
                    self.screen = table_function(fx, self.state.line_syntax());
                    return;
                }
                (KeyAction::Execute | KeyAction::InsertText("+"), Some(x)) if *cursor.col == 0 => {
                    x.add(step)
                }
                (KeyAction::InsertText("-"), Some(x)) if *cursor.col == 0 => x.sub(step),
                (action, _) => {
                    if !cursor.press(&action, rows.len(), columns) && *cursor.col == 0 {
                        edit_cell(cell_editor, action);
                    }
                    self.screen = screen;
                    return;
                }
            }
        } else if matches!(action, KeyAction::Execute) {
            eval_cell(&mut self.state, cell_editor).and_then(|v| Dec24::parse_str(&v))
        } else {
            edit_cell(cell_editor, action);
            self.screen = screen;
            return;
        };
        match new_x.and_then(|x| eval_table_row_at(&mut self.state, fx, gx.as_deref(), x)) {
            Ok(line) => {
                rows[at] = line;
                cell_editor.clear();
                cursor.press(&KeyAction::Down, rows.len(), columns);
                self.screen = screen;
            }
            Err(e) => self.fail_on(screen, e),
        }
    }

    pub(super) fn handle_calc_prompt(&mut self, mut screen: ScreenState, action: KeyAction) {
        let solving = matches!(screen, ScreenState::SolvePrompt { .. });
        let (ScreenState::CalcPrompt {
            vars,
            idx,
            values,
            cell_editor,
            ..
        }
        | ScreenState::SolvePrompt {
            vars,
            idx,
            values,
            cell_editor,
            ..
        }) = &mut screen
        else {
            return;
        };
        let last = vars.len() - 1;
        let typed = !cell_editor.is_empty();
        let run = match action {
            KeyAction::Ac => {
                self.screen = ScreenState::NormalInput;
                return;
            }
            KeyAction::Execute if typed => {
                let value = match eval_scalar(&mut self.state, cell_editor) {
                    Ok(value) => value,
                    Err(e) => return self.fail_on(screen, e),
                };
                if solving {
                    values[*idx] = value.re_string();
                } else {
                    self.state.memory.set_var(vars[*idx], value);
                    values[*idx] = self.variable_text(vars[*idx]);
                }
                cell_editor.clear();
                // `=` on the shown value of the last variable starts the calculation: manual, p. 75
                *idx = (*idx + 1).min(last);
                false
            }
            KeyAction::Execute if solving || *idx == last => true,
            KeyAction::Execute => {
                *idx += 1;
                false
            }
            KeyAction::Up if !typed => {
                *idx = idx.saturating_sub(1);
                false
            }
            KeyAction::Down if !typed => {
                *idx = (*idx + 1).min(last);
                false
            }
            other => {
                edit_cell(cell_editor, other);
                false
            }
        };
        if !run {
            self.screen = screen;
            return;
        }
        if !solving {
            self.screen = ScreenState::NormalInput;
            self.start_line(true, false);
            return;
        }
        let seeds: Vec<(VarSlot, Dec24)> = vars
            .iter()
            .zip(values.iter())
            .map(|(slot, v)| (*slot, Dec24::parse_str(v).unwrap_or(Dec24::ZERO)))
            .collect();
        self.solve_for(&seeds, screen);
    }

    /// The grid on the screen, for shells that draw it.
    pub(super) fn cells_view(&self, screen: &ScreenState) -> Option<CellsView> {
        let number = |v: &str| self.full_value(v);
        let view = |layout, title: &str, cells: Vec<Vec<String>>, at: (usize, usize)| CellsView {
            layout,
            title: title.to_string(),
            labels: Vec::new(),
            cells,
            start: 0,
            more: false,
            row: at.0,
            col: at.1,
            value: String::new(),
            typing: None,
        };
        let split = |cells: &[String], cols: usize| -> Vec<Vec<String>> {
            cells
                .chunks(cols)
                .map(|row| row.iter().map(|v| cell_text(v)).collect())
                .collect()
        };
        let in_grid = |layout,
                       title: &str,
                       cells: &[String],
                       cols: usize,
                       idx: usize,
                       editor: &ExprEditor| {
            CellsView {
                value: number(&cells[idx]),
                typing: editor.typed(),
                ..view(layout, title, split(cells, cols), (idx / cols, idx % cols))
            }
        };
        let form = |title: &str,
                    labels: &[&'static str],
                    values: &[String],
                    idx: usize,
                    editor: &ExprEditor| {
            let start = (idx + 1).saturating_sub(FORM_ROWS);
            let end = values.len().min(start + FORM_ROWS);
            CellsView {
                labels: labels[start..end].to_vec(),
                start,
                more: end < values.len(),
                value: number(&values[idx]),
                typing: editor.typed(),
                // The line has room for the whole value
                ..view(
                    CellsLayout::Form,
                    title,
                    values[start..end].iter().map(|v| vec![number(v)]).collect(),
                    (idx - start, 0),
                )
            }
        };
        let table =
            |title: &str, labels: Vec<&'static str>, rows: Vec<Vec<String>>, at: [usize; 3]| {
                let [row, col, top] = at;
                let shown = rows.iter().skip(top).take(TABLE_ROWS);
                CellsView {
                    labels,
                    start: top,
                    more: top + TABLE_ROWS < rows.len(),
                    value: rows.get(row).map_or(String::new(), |r| number(&r[col])),
                    ..view(
                        CellsLayout::Table,
                        title,
                        shown
                            .map(|r| r.iter().map(|v| cell_text(v)).collect())
                            .collect(),
                        (row - top, col),
                    )
                }
            };
        Some(match screen {
            ScreenState::MatrixGrid {
                slot,
                cols,
                cells,
                cursor,
                cell_editor,
                ..
            } => in_grid(
                CellsLayout::Matrix,
                &format!("{}=", slot.name()),
                cells,
                usize::from(*cols),
                *cursor,
                cell_editor,
            ),
            ScreenState::VectorGrid {
                slot,
                cells,
                cursor,
                cell_editor,
                ..
            } => in_grid(
                CellsLayout::Matrix,
                &format!("{}=", slot.name()),
                cells,
                1,
                *cursor,
                cell_editor,
            ),
            ScreenState::EqnSimulGrid {
                unknowns,
                cells,
                idx,
                cell_editor,
                ..
            } => in_grid(
                CellsLayout::Simul,
                "",
                cells,
                unknowns + 1,
                *idx,
                cell_editor,
            ),
            ScreenState::EqnPolyGrid {
                degree,
                cells,
                idx,
                cell_editor,
                ..
            } => in_grid(
                CellsLayout::Poly,
                polynomial(*degree),
                cells,
                POLY_COLUMNS,
                *idx,
                cell_editor,
            ),
            ScreenState::IneqGrid {
                degree,
                op,
                cells,
                idx,
                cell_editor,
                ..
            } => CellsView {
                labels: vec![relation(*op)],
                ..in_grid(
                    CellsLayout::Poly,
                    polynomial(*degree),
                    cells,
                    POLY_COLUMNS,
                    *idx,
                    cell_editor,
                )
            },
            ScreenState::RatioGrid {
                ratio_type,
                cells,
                idx,
                cell_editor,
                ..
            } => {
                let title = match ratio_type {
                    RatioType::UnknownC => "A:B=X:D",
                    RatioType::UnknownD => "A:B=C:X",
                };
                in_grid(CellsLayout::Ratio, title, cells, 3, *idx, cell_editor)
            }
            ScreenState::DistParamForm {
                dist_type,
                field_names,
                values,
                idx,
                cell_editor,
                ..
            } => form(
                dist_name(*dist_type),
                field_names,
                values,
                *idx,
                cell_editor,
            ),
            ScreenState::TableRangeForm {
                values,
                idx,
                cell_editor,
                ..
            } => form(
                "Table Range",
                &["Start", "End", "Step"],
                values,
                *idx,
                cell_editor,
            ),
            ScreenState::StatTable {
                stat_type,
                rows,
                row_idx,
                col_idx,
                top,
                cell_editor,
            } => {
                let columns = stat_columns(*stat_type, self.state.setup.stat_freq);
                let shown = rows
                    .iter()
                    .map(|r| {
                        columns
                            .iter()
                            .map(|c| [&r.0, &r.1, &r.2][*c].clone())
                            .collect()
                    })
                    .collect();
                let labels = columns.iter().map(|c| ["x", "y", "Freq"][*c]).collect();
                CellsView {
                    typing: cell_editor.typed(),
                    ..table("", labels, shown, [*row_idx, *col_idx, *top])
                }
            }
            ScreenState::DistListEditor {
                dist_type,
                items,
                probs,
                row,
                col,
                top,
                cell_editor,
            } => {
                let prob = |i: usize| match probs.get(i) {
                    Some(Some(p)) => p.clone(),
                    Some(None) => ERROR_CELL.to_string(),
                    None => String::new(),
                };
                let rows = items
                    .iter()
                    .enumerate()
                    .map(|(i, x)| vec![x.clone(), prob(i)])
                    .collect();
                CellsView {
                    typing: cell_editor.typed(),
                    ..table(
                        dist_name(*dist_type),
                        vec!["x", "P"],
                        rows,
                        [*row, *col, *top],
                    )
                }
            }
            ScreenState::TableResult {
                gx,
                rows,
                row,
                col,
                top,
                cell_editor,
                ..
            } => {
                let value = |cell: &TableCell| match cell {
                    TableCell::Value(v) => v.to_plain_string(15),
                    TableCell::Error => ERROR_CELL.to_string(),
                };
                let shown = rows
                    .iter()
                    .map(|r| {
                        let x = TableCell::Value(r.x);
                        let cells = [Some(&x), Some(&r.fx), r.gx.as_ref()];
                        cells.into_iter().flatten().map(value).collect()
                    })
                    .collect();
                let mut labels = vec!["𝑥", "f(𝑥)"];
                labels.extend(gx.as_ref().map(|_| "g(𝑥)"));
                CellsView {
                    typing: cell_editor.typed(),
                    ..table("", labels, shown, [*row, *col, *top])
                }
            }
            _ => return None,
        })
    }

    /// `MatAns` or `VctAns` as it is shown after a calculation.
    pub(super) fn answer_cells(&self) -> Option<(String, usize, &[String])> {
        if !self.showing_result || self.last_decimal.is_some() {
            return None;
        }
        let memory = &self.state.memory;
        match self.state.mode {
            CalcMode::Matrix => memory
                .mat_ans
                .as_ref()
                .map(|m| ("MatAns=".to_string(), usize::from(m.cols), &m.entries[..])),
            CalcMode::Vector => memory
                .vct_ans
                .as_ref()
                .map(|v| ("VctAns=".to_string(), 1, &v.entries[..])),
            _ => None,
        }
    }

    pub(super) fn answer_view(&self) -> Option<CellsView> {
        let (title, cols, cells) = self.answer_cells()?;
        let idx = self.answer_idx.min(cells.len() - 1);
        Some(CellsView {
            layout: CellsLayout::Matrix,
            title,
            labels: Vec::new(),
            cells: cells
                .chunks(cols)
                .map(|row| row.iter().map(|v| cell_text(v)).collect())
                .collect(),
            start: 0,
            more: false,
            row: idx / cols,
            col: idx % cols,
            value: self.full_value(&cells[idx]),
            typing: None,
        })
    }

    /// Moves the highlight in `MatAns` or `VctAns`.
    pub(super) fn move_in_answer(&mut self, action: &KeyAction) -> bool {
        let Some((_, cols, cells)) = self.answer_cells() else {
            return false;
        };
        let (idx, last) = (self.answer_idx, cells.len() - 1);
        self.answer_idx = match action {
            KeyAction::Left => idx.saturating_sub(1),
            KeyAction::Right => (idx + 1).min(last),
            KeyAction::Up if idx >= cols => idx - cols,
            KeyAction::Down if idx + cols <= last => idx + cols,
            KeyAction::Up | KeyAction::Down => idx,
            _ => return false,
        };
        true
    }

    pub(super) fn full_value(&self, v: &str) -> String {
        Dec24::parse_str(v)
            .and_then(|d| format_decimal(d, &self.state.setup))
            .unwrap_or_else(|_| v.to_string())
    }
}

pub(super) const ERROR_CELL: &str = "ERROR";

fn table_function(fx: &str, syntax: LineSyntax) -> ScreenState {
    let mut editor = ExprEditor::new();
    editor.set_text(fx, syntax);
    ScreenState::TableInputFx { editor }
}

const fn polynomial(degree: usize) -> &'static str {
    match degree {
        2 => "ax²+bx+c",
        3 => "ax³+bx²+cx+d",
        _ => "ax⁴+bx³+cx²+dx+e",
    }
}

const fn relation(op: IneqOp) -> &'static str {
    match op {
        IneqOp::Gt => ">",
        IneqOp::Lt => "<",
        IneqOp::Ge => "≥",
        IneqOp::Le => "≤",
    }
}

pub(super) const fn dist_name(dist_type: DistType) -> &'static str {
    match dist_type {
        DistType::NormalPd => "Normal PD",
        DistType::NormalCd => "Normal CD",
        DistType::InverseNormal => "Inverse Normal",
        DistType::BinomialPd => "Binomial PD",
        DistType::BinomialCd => "Binomial CD",
        DistType::PoissonPd => "Poisson PD",
        DistType::PoissonCd => "Poisson CD",
    }
}

/// Form for the parameters with their initial values (pictures in the manual, p. 157). With a list, `x` is in the list.
pub(super) fn param_form(dist_type: DistType, x_list: Option<Vec<String>>) -> ScreenState {
    let fields: &[(&'static str, &str)] = match dist_type {
        DistType::NormalPd => &[("x", "0"), ("σ", "1"), ("μ", "0")],
        DistType::NormalCd => &[("Lower", "0"), ("Upper", "0"), ("σ", "1"), ("μ", "0")],
        DistType::InverseNormal => &[("Area", "0"), ("σ", "1"), ("μ", "0")],
        DistType::BinomialPd | DistType::BinomialCd => &[("x", "0"), ("N", "0"), ("p", "0")],
        DistType::PoissonPd | DistType::PoissonCd => &[("x", "0"), ("λ", "0")],
    };
    let fields = &fields[usize::from(x_list.is_some())..];
    ScreenState::DistParamForm {
        dist_type,
        x_list,
        field_names: fields.iter().map(|f| f.0).collect(),
        values: fields.iter().map(|f| f.1.to_string()).collect(),
        idx: 0,
        committed_all: false,
        cell_editor: ExprEditor::new(),
    }
}

/// Cells take one line of text, so a fraction is typed as `1⌟2` there.
fn edit_cell(editor: &mut ExprEditor, action: KeyAction) {
    // The cursor of a cell has no overwrite form
    if action != KeyAction::ToggleIns {
        apply_expr_edit(editor, action, false);
    }
}

/// Value typed for a variable: in Complex it can be a complex number.
fn eval_scalar(state: &mut MachineState, editor: &ExprEditor) -> Result<StoredScalar, CasioError> {
    if state.mode != CalcMode::Complex {
        return eval_cell(state, editor).map(StoredScalar::real);
    }
    let ans = state.memory.ans;
    let out = eval_complex_expression(state, &editor.to_expression_string());
    state.memory.ans = ans;
    out.map(|out| StoredScalar::from_complex_dec(out.value.re, out.value.im))
}

/// Value of the text typed into a cell. An error leaves the cell as it was.
fn eval_cell(state: &mut MachineState, editor: &ExprEditor) -> Result<String, CasioError> {
    let text = editor.to_expression_string();
    let prog = parse_program(&text)?;
    let [Statement::Expr(root)] = prog.statements[..] else {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    };
    let value = eval_single_expr(state, &prog.arena, root, false, None)?;
    Ok(value.dec.round_casio_15()?.to_plain_string(15))
}

/// A value cut to what fits in a cell: `0.12678` is `0.1267`, `0.0047` is `4.7×10^-3`.
fn cell_text(value: &str) -> String {
    let Ok(number) = Dec24::parse_str(value) else {
        return value.to_string();
    };
    if number.is_zero() {
        return "0".to_string();
    }
    let plain = number.to_plain_string(15);
    let whole = plain.split('.').next().unwrap_or("").chars().count();
    let exp = number.sci_exp();
    if exp >= -2 && whole <= CELL_WIDTH {
        return cut(&plain, CELL_WIDTH);
    }
    let digits = number
        .abs()
        .round_casio_15()
        .unwrap_or(number)
        .mantissa()
        .unsigned_abs()
        .to_string();
    let sign = if number.is_negative() { "-" } else { "" };
    let mantissa = format!("{sign}{}.{}", &digits[..1], &digits[1..]);
    // ×10 and the exponent take the room of three characters, `-10` and below a little more
    let room = if exp > -10 { 3 } else { 2 };
    format!("{}×10^{exp}", cut(&mantissa, room))
}

fn cut(text: &str, width: usize) -> String {
    let short: String = text.chars().take(width).collect();
    match short.split_once('.') {
        Some((whole, rest)) if rest.chars().all(|c| c == '0') => whole.to_string(),
        _ => short,
    }
}
