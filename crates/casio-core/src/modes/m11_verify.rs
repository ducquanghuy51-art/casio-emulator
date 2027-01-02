//! Mode B: `Verify` evaluator (`=`, `≠`, `>`, `<`, `≥`, `≤`), chained same-direction relations,
//! strict syntax validation (no missing operator, no opposing directions, no nested relation
//! inside parentheses), without mutating `Ans` or variables.

use crate::kernel::exact_surd::RealValue;
use crate::modes::m01_calculate::eval_single_expr;
use crate::parser::ast::{BinOp, ExprArena, ExprId, ExprNode};
use crate::parser::parser::{Statement, parse_program};
use crate::state::MachineState;
use crate::types::{CasioError, CasioErrorCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelOp {
    Eq,
    Ne,
    Gt,
    Lt,
    Ge,
    Le,
}

#[derive(Debug, Clone)]
pub struct VerifyOutput {
    pub result: bool,
    pub display: &'static str,
}

/// Evaluates a Verify statement (`expr1 <op1> expr2 [<op2> expr3 ...]`) returning `TRUE`/`FALSE`.
pub fn eval_verify_expression(
    state: &mut MachineState,
    input: &str,
) -> Result<VerifyOutput, CasioError> {
    let (segments, ops) = split_relational_chain(input)?;
    if ops.is_empty() {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    }

    // Validate chained relation compatibility (`11-verify.md` §3 & §6):
    // - 1 operator: any of the 6 is valid.
    // - 2+ operators: must all belong to the SAME compatible group:
    //   all `=`, OR all in `{<, ≤}`, OR all in `{>, ≥}`.
    if ops.len() >= 2 {
        let all_eq = ops.iter().all(|&op| op == RelOp::Eq);
        let all_asc = ops.iter().all(|&op| matches!(op, RelOp::Lt | RelOp::Le));
        let all_desc = ops.iter().all(|&op| matches!(op, RelOp::Gt | RelOp::Ge));
        if !(all_eq || all_asc || all_desc) {
            return Err(CasioError::new(CasioErrorCode::SyntaxError));
        }
    }

    // Evaluate all sub-expressions first (validates syntax & math errors across the whole chain)
    let mut values: Vec<RealValue> = Vec::with_capacity(segments.len());
    for seg in &segments {
        let trimmed = seg.trim();
        if trimmed.is_empty() {
            return Err(CasioError::new(CasioErrorCode::SyntaxError));
        }
        let prog = parse_program(trimmed)?;
        if prog.statements.len() != 1 {
            return Err(CasioError::new(CasioErrorCode::SyntaxError));
        }
        let Statement::Expr(root) = prog.statements[0] else {
            return Err(CasioError::new(CasioErrorCode::SyntaxError));
        };
        if contains_forbidden_in_verify(&prog.arena, root) {
            return Err(CasioError::new(CasioErrorCode::SyntaxError));
        }
        values.push(eval_single_expr(state, &prog.arena, root, false, None)?);
    }

    // Compare each adjacent pair `(values[i], ops[i], values[i+1])`
    let mut all_true = true;
    for (i, &op) in ops.iter().enumerate() {
        let (a, b) = (&values[i], &values[i + 1]);
        // Two sides are equal when the calculator's own subtraction gives 0
        let equal = a.add_stored(&b.neg()).is_ok_and(|d| d.dec.is_zero());
        let ok = match op {
            RelOp::Eq => equal,
            RelOp::Ne => !equal,
            RelOp::Gt => !equal && a.dec > b.dec,
            RelOp::Lt => !equal && a.dec < b.dec,
            RelOp::Ge => equal || a.dec > b.dec,
            RelOp::Le => equal || a.dec < b.dec,
        };
        if !ok {
            all_true = false;
            break;
        }
    }

    Ok(VerifyOutput {
        result: all_true,
        display: if all_true { "TRUE" } else { "FALSE" },
    })
}

fn split_relational_chain(input: &str) -> Result<(Vec<String>, Vec<RelOp>), CasioError> {
    let chars: Vec<(usize, char)> = input.char_indices().collect();
    let mut segments = Vec::new();
    let mut ops = Vec::new();
    let mut seg_start = 0usize;
    let mut paren_depth: i32 = 0;
    let mut i = 0usize;

    while i < chars.len() {
        let (byte_pos, ch) = chars[i];
        match ch {
            '(' => {
                paren_depth += 1;
                i += 1;
                continue;
            }
            ')' => {
                paren_depth -= 1;
                if paren_depth < 0 {
                    return Err(CasioError::with_span(
                        CasioErrorCode::SyntaxError,
                        byte_pos,
                        byte_pos + 1,
                    ));
                }
                i += 1;
                continue;
            }
            _ => {}
        }

        let matched: Option<(RelOp, usize, usize)> = match ch {
            '=' => Some((RelOp::Eq, byte_pos + 1, i + 1)),
            '≠' => Some((RelOp::Ne, byte_pos + ch.len_utf8(), i + 1)),
            '≥' => Some((RelOp::Ge, byte_pos + ch.len_utf8(), i + 1)),
            '≤' => Some((RelOp::Le, byte_pos + ch.len_utf8(), i + 1)),
            '!' if i + 1 < chars.len() && chars[i + 1].1 == '=' => {
                Some((RelOp::Ne, chars[i + 1].0 + 1, i + 2))
            }
            '>' => {
                if i + 1 < chars.len() && chars[i + 1].1 == '=' {
                    Some((RelOp::Ge, chars[i + 1].0 + 1, i + 2))
                } else {
                    Some((RelOp::Gt, byte_pos + 1, i + 1))
                }
            }
            '<' => {
                if i + 1 < chars.len() && chars[i + 1].1 == '=' {
                    Some((RelOp::Le, chars[i + 1].0 + 1, i + 2))
                } else {
                    Some((RelOp::Lt, byte_pos + 1, i + 1))
                }
            }
            _ => None,
        };

        if let Some((op, next_byte, next_i)) = matched {
            // Relational operator inside parentheses is forbidden in Verify mode
            if paren_depth > 0 {
                return Err(CasioError::with_span(
                    CasioErrorCode::SyntaxError,
                    byte_pos,
                    next_byte,
                ));
            }
            segments.push(input[seg_start..byte_pos].to_string());
            ops.push(op);
            seg_start = next_byte;
            i = next_i;
        } else {
            i += 1;
        }
    }

    segments.push(input[seg_start..].to_string());
    Ok((segments, ops))
}

fn contains_forbidden_in_verify(arena: &ExprArena, id: ExprId) -> bool {
    let Some(node) = arena.get(id) else {
        return false;
    };
    match node {
        ExprNode::PreAns { .. } => true,
        ExprNode::Binary { op, lhs, rhs, .. } => {
            matches!(op, BinOp::DivRem)
                || contains_forbidden_in_verify(arena, *lhs)
                || contains_forbidden_in_verify(arena, *rhs)
        }
        ExprNode::Call { name, args, .. } => {
            matches!(name.as_str(), "Pol" | "Rec")
                || args.iter().any(|&a| contains_forbidden_in_verify(arena, a))
        }
        ExprNode::Unary { operand, .. }
        | ExprNode::Postfix { operand, .. }
        | ExprNode::Conv { operand, .. } => contains_forbidden_in_verify(arena, *operand),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::CalcMode;

    #[test]
    fn verify_chained_and_syntax_checks() {
        let mut st = MachineState::new();
        st.switch_mode(CalcMode::Verify);

        assert!(eval_verify_expression(&mut st, "sin(30)=0.5").unwrap().result);
        assert!(eval_verify_expression(&mut st, "1<√(2)<2").unwrap().result);
        assert!(!eval_verify_expression(&mut st, "1<3<2").unwrap().result);
        assert_eq!(
            eval_verify_expression(&mut st, "2+3").unwrap_err().code,
            CasioErrorCode::SyntaxError
        );
        assert_eq!(
            eval_verify_expression(&mut st, "1<3>2").unwrap_err().code,
            CasioErrorCode::SyntaxError
        );
        assert_eq!(
            eval_verify_expression(&mut st, "sin(1=1)").unwrap_err().code,
            CasioErrorCode::SyntaxError
        );
    }
}
