//! Mode 8: `Table` evaluator (`f(x)` up to 45 rows, `f(x), g(x)` up to 30 rows,
//! `Range ERROR` on overflow/invalid step, per-cell `"ERROR"` without aborting other rows,
//! and direct `x`-cell editing without mutating variable `x`).

use crate::kernel::dec24::Dec24;
use crate::modes::m01_calculate::eval_single_expr;
use crate::parser::ast::{BinOp, ExprArena, ExprId, ExprNode};
use crate::parser::parser::{Statement, parse_program};
use crate::state::MachineState;
use crate::types::{CasioError, CasioErrorCode, TableMode, VarSlot};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableCell {
    Value(Dec24),
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableRow {
    pub x: Dec24,
    pub fx: TableCell,
    pub gx: Option<TableCell>,
}

#[derive(Debug, Clone)]
pub struct TableOutput {
    pub rows: Vec<TableRow>,
}

/// Generates a Casio fx-580VN X function table for `f(x)` and optional `g(x)`.
/// Enforces exact hardware limits: 45 rows for `TableMode::SingleFx`, 30 rows for `TableMode::DualFxGx`.
pub fn generate_table(
    state: &mut MachineState,
    f_expr: &str,
    g_expr: Option<&str>,
    start: Dec24,
    end: Dec24,
    step: Dec24,
) -> Result<TableOutput, CasioError> {
    if step.is_zero() {
        return Err(CasioError::new(CasioErrorCode::RangeError));
    }

    let diff = end.sub(start)?;
    if !diff.is_zero() && (diff.is_negative() != step.is_negative()) {
        return Err(CasioError::new(CasioErrorCode::RangeError));
    }

    // Exact row count: floor((end - start) / step) + 1 with tiny tolerance for decimal division
    let ratio = diff.div(step)?;
    let eps = Dec24::from_i128_exp(1, -14)?;
    let count_dec = ratio.add(eps)?.floor()?;
    let Some(count_i64) = count_dec.to_i64_exact() else {
        return Err(CasioError::new(CasioErrorCode::RangeError));
    };
    if count_i64 < 0 {
        return Err(CasioError::new(CasioErrorCode::RangeError));
    }
    let n_rows = (count_i64 as usize).saturating_add(1);

    let max_rows = match state.setup.table_mode {
        TableMode::SingleFx => 45,
        TableMode::DualFxGx => 30,
    };
    if n_rows > max_rows {
        return Err(CasioError::new(CasioErrorCode::RangeError));
    }

    // Parse `f(x)` (and optional `g(x)`) ONCE before iterating rows
    let (f_arena, f_root) = parse_table_expr(f_expr, state.setup.engineer_symbol)?;
    let g_parsed = match (state.setup.table_mode, g_expr) {
        (TableMode::DualFxGx, Some(ge)) if !ge.trim().is_empty() => {
            Some(parse_table_expr(ge, state.setup.engineer_symbol)?)
        }
        _ => None,
    };

    state.memory.table_fx = Some(f_expr.to_string());
    state.memory.table_gx = g_expr.map(str::to_string);

    let mut rows = Vec::with_capacity(n_rows);
    for i in 0..n_rows {
        let x_val = start
            .add(step.mul(Dec24::from_i64(i as i64))?)?
            .round_casio_15()?;
        let fx = eval_table_cell(state, &f_arena, f_root, x_val);
        let gx = g_parsed
            .as_ref()
            .map(|(ga, gr)| eval_table_cell(state, ga, *gr, x_val));
        rows.push(TableRow { x: x_val, fx, gx });
    }

    Ok(TableOutput { rows })
}

/// Evaluates a single edited `x` value for an existing table row (direct `x`-column editing).
pub fn eval_table_row_at(
    state: &mut MachineState,
    f_expr: &str,
    g_expr: Option<&str>,
    x_val: Dec24,
) -> Result<TableRow, CasioError> {
    let (f_arena, f_root) = parse_table_expr(f_expr, state.setup.engineer_symbol)?;
    let fx = eval_table_cell(state, &f_arena, f_root, x_val);
    let gx = match g_expr {
        Some(ge) if !ge.trim().is_empty() => {
            let (ga, gr) = parse_table_expr(ge, state.setup.engineer_symbol)?;
            Some(eval_table_cell(state, &ga, gr, x_val))
        }
        _ => None,
    };
    Ok(TableRow { x: x_val, fx, gx })
}

fn parse_table_expr(
    input: &str,
    engineer_symbol: bool,
) -> Result<(ExprArena, ExprId), CasioError> {
    let prog = parse_program(input, engineer_symbol)?;
    if prog.statements.len() != 1 {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    }
    let Statement::Expr(root) = prog.statements[0] else {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    };
    if contains_forbidden_in_table(&prog.arena, root) {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    }
    Ok((prog.arena, root))
}

fn eval_table_cell(
    state: &mut MachineState,
    arena: &ExprArena,
    root: ExprId,
    x_val: Dec24,
) -> TableCell {
    match eval_single_expr(state, arena, root, false, Some((VarSlot::X, x_val))) {
        Ok(rv) => match rv.dec.round_casio_15() {
            Ok(d) => TableCell::Value(d),
            Err(_) => TableCell::Error,
        },
        Err(_) => TableCell::Error,
    }
}

fn contains_forbidden_in_table(arena: &ExprArena, id: ExprId) -> bool {
    let Some(node) = arena.get(id) else {
        return false;
    };
    match node {
        ExprNode::Binary { op, lhs, rhs, .. } => {
            matches!(op, BinOp::DivRem)
                || contains_forbidden_in_table(arena, *lhs)
                || contains_forbidden_in_table(arena, *rhs)
        }
        ExprNode::Call { name, args, .. } => {
            matches!(name.as_str(), "Pol" | "Rec")
                || args.iter().any(|&a| contains_forbidden_in_table(arena, a))
        }
        ExprNode::Unary { operand, .. }
        | ExprNode::Postfix { operand, .. }
        | ExprNode::Conv { operand, .. } => contains_forbidden_in_table(arena, *operand),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::CalcMode;

    #[test]
    fn table_per_cell_error_and_row_boundaries() {
        let mut st = MachineState::new();
        st.switch_mode(CalcMode::Table);
        st.setup.table_mode = TableMode::SingleFx;

        let t = generate_table(
            &mut st,
            "1/x",
            None,
            Dec24::from_i64(-1),
            Dec24::ONE,
            Dec24::ONE,
        )
        .unwrap();
        assert_eq!(t.rows.len(), 3);
        assert_eq!(t.rows[0].fx, TableCell::Value(Dec24::from_i64(-1)));
        assert_eq!(t.rows[1].fx, TableCell::Error);
        assert_eq!(t.rows[2].fx, TableCell::Value(Dec24::ONE));

        // 45 rows exact -> OK; 46 rows -> Range ERROR
        let ok45 = generate_table(
            &mut st,
            "x^2",
            None,
            Dec24::ZERO,
            Dec24::from_i64(44),
            Dec24::ONE,
        )
        .unwrap();
        assert_eq!(ok45.rows.len(), 45);

        let err46 = generate_table(
            &mut st,
            "x^2",
            None,
            Dec24::ZERO,
            Dec24::from_i64(45),
            Dec24::ONE,
        )
        .unwrap_err();
        assert_eq!(err46.code, CasioErrorCode::RangeError);
    }
}
