//! Mode 5: `Vector` evaluator (`VctA–VctD` 2D/3D, `VctAns`, dot product `•` Level 9,
//! cross product `×` Level 10 with Casio 2D→3D auto-promotion, `Abs`, `Angle`, `UnitV`,
//! `Dimension ERROR`, `Math ERROR`, 5-level vector stack).

use crate::formatter::format_real;
use crate::kernel::arithmetic_ext::scientific_constant_dec;
use crate::kernel::dec24::Dec24;
use crate::kernel::exact_rational::ExactRational;
use crate::kernel::exact_surd::RealValue;
use crate::kernel::exact_trig::{acos_val, asin_val, atan_val, cos_val, sin_val, tan_val};
use crate::kernel::power_root::{nth_root, pow_real};
use crate::kernel::transcendental;
use crate::parser::ast::{BinOp, ExprArena, ExprId, ExprNode, PostfixOp, UnaryOp};
use crate::parser::parser::{Statement, parse_program};
use crate::parser::stack_tracker::StackTracker;
use crate::state::{MachineState, StoredScalar, VectorData};
use crate::types::{AngleUnit, CalcMode, CasioError, CasioErrorCode};

/// Stack-only 2D or 3D real vector over `Dec24`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VctVal {
    pub dim: u8, // 2 or 3
    pub data: [Dec24; 3],
}

impl VctVal {
    pub fn new(dim: u8) -> Result<Self, CasioError> {
        if dim != 2 && dim != 3 {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        Ok(Self {
            dim,
            data: [Dec24::ZERO; 3],
        })
    }

    pub fn from_vector_data(vd: &VectorData) -> Result<Self, CasioError> {
        let mut v = Self::new(vd.dim)?;
        if vd.entries.len() != vd.dim as usize {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        for (i, s) in vd.entries.iter().enumerate() {
            v.data[i] = Dec24::parse_str(s)?;
        }
        Ok(v)
    }

    pub fn to_vector_data(self) -> VectorData {
        let mut entries = Vec::with_capacity(self.dim as usize);
        for &val in &self.data[..(self.dim as usize)] {
            let v = val.round_casio_15().unwrap_or(val);
            entries.push(v.to_plain_string(15));
        }
        VectorData {
            dim: self.dim,
            entries,
        }
    }

    pub fn to_vec_f64(self) -> Vec<f64> {
        self.data[..(self.dim as usize)]
            .iter()
            .map(|d| d.to_f64())
            .collect()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn neg(mut self) -> Self {
        for v in &mut self.data[..(self.dim as usize)] {
            *v = v.neg();
        }
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn add(self, rhs: Self) -> Result<Self, CasioError> {
        if self.dim != rhs.dim {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        let mut out = Self::new(self.dim)?;
        for i in 0..(self.dim as usize) {
            out.data[i] = self.data[i].add(rhs.data[i])?.check_casio_range()?;
        }
        Ok(out)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn sub(self, rhs: Self) -> Result<Self, CasioError> {
        if self.dim != rhs.dim {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        let mut out = Self::new(self.dim)?;
        for i in 0..(self.dim as usize) {
            out.data[i] = self.data[i].sub(rhs.data[i])?.check_casio_range()?;
        }
        Ok(out)
    }

    pub fn scale(self, k: Dec24) -> Result<Self, CasioError> {
        let mut out = Self::new(self.dim)?;
        for i in 0..(self.dim as usize) {
            out.data[i] = self.data[i].mul(k)?.check_casio_range()?;
        }
        Ok(out)
    }

    pub fn div_scalar(self, k: Dec24) -> Result<Self, CasioError> {
        if k.is_zero() {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        let mut out = Self::new(self.dim)?;
        for i in 0..(self.dim as usize) {
            out.data[i] = self.data[i].div(k)?.check_casio_range()?;
        }
        Ok(out)
    }

    pub fn dot(self, rhs: Self) -> Result<Dec24, CasioError> {
        if self.dim != rhs.dim {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        let mut acc = Dec24::ZERO;
        for i in 0..(self.dim as usize) {
            acc = acc.add(self.data[i].mul(rhs.data[i])?)?;
        }
        acc.check_casio_range()
    }

    /// Cross product: requires `self.dim == rhs.dim` (`2D × 3D -> Dimension ERROR`).
    /// On Casio fx-580VN X, `2D × 2D` auto-promotes `(u1, u2, 0) × (v1, v2, 0)` -> 3D `(0, 0, u1*v2 - u2*v1)`.
    pub fn cross(self, rhs: Self) -> Result<Self, CasioError> {
        if self.dim != rhs.dim {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        let mut out = Self::new(3)?;
        if self.dim == 2 {
            let z = self.data[0]
                .mul(rhs.data[1])?
                .sub(self.data[1].mul(rhs.data[0])?)?
                .check_casio_range()?;
            out.data = [Dec24::ZERO, Dec24::ZERO, z];
            return Ok(out);
        }
        let x = self.data[1]
            .mul(rhs.data[2])?
            .sub(self.data[2].mul(rhs.data[1])?)?
            .check_casio_range()?;
        let y = self.data[2]
            .mul(rhs.data[0])?
            .sub(self.data[0].mul(rhs.data[2])?)?
            .check_casio_range()?;
        let z = self.data[0]
            .mul(rhs.data[1])?
            .sub(self.data[1].mul(rhs.data[0])?)?
            .check_casio_range()?;
        out.data = [x, y, z];
        Ok(out)
    }

    /// Overflow-safe Euclidean norm `|u|`.
    pub fn norm(self) -> Result<Dec24, CasioError> {
        let mut max_c = Dec24::ZERO;
        for &val in &self.data[..(self.dim as usize)] {
            let a = val.abs();
            if a > max_c {
                max_c = a;
            }
        }
        if max_c.is_zero() {
            return Ok(Dec24::ZERO);
        }
        let mut sum_sq = Dec24::ZERO;
        for &val in &self.data[..(self.dim as usize)] {
            let r = val.div(max_c)?;
            sum_sq = sum_sq.add(r.mul(r)?)?;
        }
        max_c.mul(transcendental::sqrt(sum_sq)?)?.check_casio_range()
    }

    pub fn unit(self) -> Result<Self, CasioError> {
        let n = self.norm()?;
        if n.is_zero() {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        self.div_scalar(n)
    }

    pub fn angle(self, rhs: Self, unit: AngleUnit) -> Result<Dec24, CasioError> {
        if self.dim != rhs.dim {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        let na = self.norm()?;
        let nb = rhs.norm()?;
        if na.is_zero() || nb.is_zero() {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        let mut cos_t = self.dot(rhs)?.div(na.mul(nb)?)?;
        // Clamp tiny numerical overshoot outside [-1, 1]
        let neg_one = Dec24::ONE.neg();
        if cos_t > Dec24::ONE {
            cos_t = Dec24::ONE;
        } else if cos_t < neg_one {
            cos_t = neg_one;
        }
        acos_val(&RealValue::from_dec(cos_t), unit)?.dec.check_casio_range()
    }

    pub fn round_casio_15(mut self) -> Result<Self, CasioError> {
        for v in &mut self.data[..(self.dim as usize)] {
            *v = v.round_casio_15()?;
        }
        Ok(self)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum VctEvalValue {
    Scalar(Dec24),
    Vector(VctVal),
}

#[derive(Debug, Clone)]
pub struct VectorEvalOutput {
    pub value: VctEvalValue,
    pub display: String,
}

/// Evaluates an expression in Mode 5 (`Vector`), updating `VctAns` (for vectors) or `Ans` (for scalars).
pub fn eval_vector_expression(
    state: &mut MachineState,
    input: &str,
) -> Result<VectorEvalOutput, CasioError> {
    let prog = parse_program(input)?;
    if prog.statements.len() != 1 {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    }
    let Statement::Expr(root) = prog.statements[0] else {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    };

    let mut stack = StackTracker::new(CalcMode::Vector);
    let raw = eval_node(state, &prog.arena, root, &mut stack)?;
    match raw {
        VctEvalValue::Vector(v) => {
            let v15 = v.round_casio_15()?;
            state.memory.vct_ans = Some(v15.to_vector_data());
            let disp = format_vector_display(v15, &state.setup)?;
            Ok(VectorEvalOutput {
                value: VctEvalValue::Vector(v15),
                display: disp,
            })
        }
        VctEvalValue::Scalar(s) => {
            let s15 = s.round_casio_15()?;
            state.memory.ans = StoredScalar::from_dec(s15);
            let disp = format_real(&RealValue::from_dec(s15), &state.setup)?;
            Ok(VectorEvalOutput {
                value: VctEvalValue::Scalar(s15),
                display: disp,
            })
        }
    }
}

fn format_vector_display(
    v: VctVal,
    setup: &crate::state::SetupState,
) -> Result<String, CasioError> {
    let mut parts = Vec::with_capacity(v.dim as usize);
    for &val in &v.data[..(v.dim as usize)] {
        parts.push(format_real(&RealValue::from_dec(val), setup)?);
    }
    Ok(format!("[{}]", parts.join(", ")))
}

fn eval_node(
    state: &MachineState,
    arena: &ExprArena,
    id: ExprId,
    stack: &mut StackTracker,
) -> Result<VctEvalValue, CasioError> {
    stack.open_brackets(arena, id)?;
    let value = eval_bare(state, arena, id, stack)?;
    stack.close_brackets(arena, id);
    Ok(match value {
        VctEvalValue::Scalar(s) => VctEvalValue::Scalar(s.round_casio_15()?),
        other => other,
    })
}

/// `eval_node` without the brackets typed around the node and the rounding of its value.
fn eval_bare(
    state: &MachineState,
    arena: &ExprArena,
    id: ExprId,
    stack: &mut StackTracker,
) -> Result<VctEvalValue, CasioError> {
    let node = arena
        .get(id)
        .ok_or_else(|| CasioError::new(CasioErrorCode::SyntaxError))?;
    match node {
        ExprNode::Number { raw, .. } => Ok(VctEvalValue::Scalar(Dec24::parse_str(raw)?)),
        ExprNode::Recurring {
            int_part,
            non_repeat,
            repeat,
            ..
        } => {
            let rat = ExactRational::from_recurring(false, int_part, non_repeat, repeat)?;
            Ok(VctEvalValue::Scalar(rat.to_dec24()?))
        }
        ExprNode::Pi { .. } => Ok(VctEvalValue::Scalar(transcendental::STORED_PI)),
        ExprNode::EulerE { .. } => Ok(VctEvalValue::Scalar(transcendental::E)),
        ExprNode::ConstRef { symbol, .. } => {
            Ok(VctEvalValue::Scalar(scientific_constant_dec(symbol)?))
        }
        ExprNode::Var { slot, .. } => Ok(VctEvalValue::Scalar(state.memory.get_var(*slot).re)),
        ExprNode::MemM { .. } => Ok(VctEvalValue::Scalar(state.memory.independent_m.re)),
        ExprNode::Ans { .. } => Ok(VctEvalValue::Scalar(state.memory.ans.re)),
        ExprNode::Vct { slot, span } => {
            let vd = state.memory.get_vector(*slot).ok_or_else(|| {
                CasioError::with_span(CasioErrorCode::DimensionError, span.0, span.1)
            })?;
            Ok(VctEvalValue::Vector(VctVal::from_vector_data(vd)?))
        }
        ExprNode::VctAns { span } => {
            let vd = state.memory.vct_ans.as_ref().ok_or_else(|| {
                CasioError::with_span(CasioErrorCode::DimensionError, span.0, span.1)
            })?;
            Ok(VctEvalValue::Vector(VctVal::from_vector_data(vd)?))
        }
        ExprNode::Unary { op, operand, span } => {
            stack.push_command(*span)?;
            let v = eval_node(state, arena, *operand, stack)?;
            stack.pop_command();
            match (op, v) {
                (UnaryOp::Pos, v) => Ok(v),
                (UnaryOp::Neg, VctEvalValue::Scalar(s)) => Ok(VctEvalValue::Scalar(s.neg())),
                (UnaryOp::Neg, VctEvalValue::Vector(u)) => Ok(VctEvalValue::Vector(u.neg())),
            }
        }
        ExprNode::Postfix { op, operand, span } => {
            stack.enter_left(*span)?;
            let v = eval_node(state, arena, *operand, stack)?;
            stack.leave_left();
            match (op, v) {
                (PostfixOp::Square, VctEvalValue::Scalar(s)) => Ok(VctEvalValue::Scalar(
                    pow_real(&RealValue::from_dec(s), &RealValue::from_int(2))?.dec,
                )),
                (PostfixOp::Cube, VctEvalValue::Scalar(s)) => Ok(VctEvalValue::Scalar(
                    pow_real(&RealValue::from_dec(s), &RealValue::from_int(3))?.dec,
                )),
                (PostfixOp::Reciprocal, VctEvalValue::Scalar(s)) => {
                    Ok(VctEvalValue::Scalar(Dec24::ONE.div(s)?.check_casio_range()?))
                }
                (PostfixOp::Percent, VctEvalValue::Scalar(s)) => Ok(VctEvalValue::Scalar(
                    s.div(Dec24::from_i64(100))?.check_casio_range()?,
                )),
                _ => Err(CasioError::with_span(
                    CasioErrorCode::SyntaxError,
                    span.0,
                    span.1,
                )),
            }
        }
        ExprNode::Binary {
            op,
            lhs,
            rhs,
            span,
        } => {
            stack.enter_left(*span)?;
            let lv = eval_node(state, arena, *lhs, stack)?;
            stack.leave_left();
            stack.push_command(*span)?;
            match lv {
                VctEvalValue::Vector(_) => stack.push_vector(*span)?,
                VctEvalValue::Scalar(_) => stack.push_numeric(*span)?,
            }
            let rv = eval_node(state, arena, *rhs, stack)?;
            match rv {
                VctEvalValue::Vector(_) => {
                    stack.push_vector(*span)?;
                    stack.pop_vector();
                }
                VctEvalValue::Scalar(_) => {
                    stack.push_numeric(*span)?;
                    stack.pop_numeric();
                }
            }
            match lv {
                VctEvalValue::Vector(_) => stack.pop_vector(),
                VctEvalValue::Scalar(_) => stack.pop_numeric(),
            }
            stack.pop_command();

            eval_binary(*op, lv, rv, *span)
        }
        ExprNode::Call { name, args, span } => eval_call(state, arena, name, args, *span, stack),
        _ => Err(CasioError::with_span(
            CasioErrorCode::SyntaxError,
            node.span().0,
            node.span().1,
        )),
    }
}

fn eval_binary(
    op: BinOp,
    lv: VctEvalValue,
    rv: VctEvalValue,
    span: (usize, usize),
) -> Result<VctEvalValue, CasioError> {
    match (op, lv, rv) {
        (BinOp::Add, VctEvalValue::Vector(u), VctEvalValue::Vector(v)) => {
            Ok(VctEvalValue::Vector(u.add(v)?))
        }
        (BinOp::Sub, VctEvalValue::Vector(u), VctEvalValue::Vector(v)) => {
            Ok(VctEvalValue::Vector(u.sub(v)?))
        }
        (BinOp::DotProd, VctEvalValue::Vector(u), VctEvalValue::Vector(v)) => {
            Ok(VctEvalValue::Scalar(u.dot(v)?))
        }
        (BinOp::Mul | BinOp::ImplicitMul, VctEvalValue::Vector(u), VctEvalValue::Vector(v)) => {
            Ok(VctEvalValue::Vector(u.cross(v)?))
        }
        (BinOp::Mul | BinOp::ImplicitMul, VctEvalValue::Scalar(k), VctEvalValue::Vector(u))
        | (BinOp::Mul | BinOp::ImplicitMul, VctEvalValue::Vector(u), VctEvalValue::Scalar(k)) => {
            Ok(VctEvalValue::Vector(u.scale(k)?))
        }
        (BinOp::Div | BinOp::Frac, VctEvalValue::Vector(u), VctEvalValue::Scalar(k)) => {
            Ok(VctEvalValue::Vector(u.div_scalar(k)?))
        }
        (BinOp::Add, VctEvalValue::Scalar(a), VctEvalValue::Scalar(b)) => {
            Ok(VctEvalValue::Scalar(a.without_residue(b, a.add(b)?)))
        }
        (BinOp::Sub, VctEvalValue::Scalar(a), VctEvalValue::Scalar(b)) => {
            Ok(VctEvalValue::Scalar(a.without_residue(b, a.sub(b)?)))
        }
        (BinOp::Mul | BinOp::ImplicitMul, VctEvalValue::Scalar(a), VctEvalValue::Scalar(b)) => {
            Ok(VctEvalValue::Scalar(a.mul(b)?.check_casio_range()?))
        }
        (BinOp::Div | BinOp::Frac, VctEvalValue::Scalar(a), VctEvalValue::Scalar(b)) => {
            Ok(VctEvalValue::Scalar(a.div(b)?.check_casio_range()?))
        }
        (BinOp::Pow, VctEvalValue::Scalar(a), VctEvalValue::Scalar(b)) => Ok(VctEvalValue::Scalar(
            pow_real(&RealValue::from_dec(a), &RealValue::from_dec(b))?.dec,
        )),
        (BinOp::Add | BinOp::Sub | BinOp::DotProd, VctEvalValue::Vector(_), VctEvalValue::Scalar(_))
        | (
            BinOp::Add | BinOp::Sub | BinOp::DotProd,
            VctEvalValue::Scalar(_),
            VctEvalValue::Vector(_),
        ) => Err(CasioError::new(CasioErrorCode::DimensionError)),
        (BinOp::Div | BinOp::Frac, VctEvalValue::Scalar(_), VctEvalValue::Vector(_))
        | (BinOp::Div | BinOp::Frac, VctEvalValue::Vector(_), VctEvalValue::Vector(_)) => {
            Err(CasioError::new(CasioErrorCode::MathError))
        }
        _ => Err(CasioError::with_span(
            CasioErrorCode::SyntaxError,
            span.0,
            span.1,
        )),
    }
}

fn eval_call(
    state: &MachineState,
    arena: &ExprArena,
    name: &str,
    args: &[ExprId],
    span: (usize, usize),
    stack: &mut StackTracker,
) -> Result<VctEvalValue, CasioError> {
    stack.push_command(span)?;
    let res = match name {
        "Abs" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            match eval_node(state, arena, args[0], stack)? {
                VctEvalValue::Vector(u) => Ok(VctEvalValue::Scalar(u.norm()?)),
                VctEvalValue::Scalar(s) => Ok(VctEvalValue::Scalar(s.abs())),
            }
        }
        "UnitV" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            match eval_node(state, arena, args[0], stack)? {
                VctEvalValue::Vector(u) => Ok(VctEvalValue::Vector(u.unit()?)),
                VctEvalValue::Scalar(_) => Err(CasioError::new(CasioErrorCode::DimensionError)),
            }
        }
        "Angle" => {
            if args.len() != 2 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let a = eval_node(state, arena, args[0], stack)?;
            stack.push_vector(span)?;
            let b = eval_node(state, arena, args[1], stack)?;
            stack.pop_vector();
            match (a, b) {
                (VctEvalValue::Vector(u), VctEvalValue::Vector(v)) => {
                    Ok(VctEvalValue::Scalar(u.angle(v, state.setup.angle_unit)?))
                }
                _ => Err(CasioError::new(CasioErrorCode::DimensionError)),
            }
        }
        "sqrt" | "cbrt" | "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "ln" | "log" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let VctEvalValue::Scalar(s) = eval_node(state, arena, args[0], stack)? else {
                return Err(CasioError::new(CasioErrorCode::MathError));
            };
            let u = state.setup.angle_unit;
            let rv = RealValue::from_dec(s);
            let out = match name {
                "sqrt" => transcendental::sqrt(s)?,
                "cbrt" => nth_root(&RealValue::from_int(3), &rv)?.dec,
                "sin" => sin_val(&rv, u)?.dec,
                "cos" => cos_val(&rv, u)?.dec,
                "tan" => tan_val(&rv, u)?.dec,
                "asin" => asin_val(&rv, u)?.dec,
                "acos" => acos_val(&rv, u)?.dec,
                "atan" => atan_val(&rv, u)?.dec,
                "ln" => transcendental::ln(s)?,
                "log" => transcendental::log10(s)?,
                _ => return Err(CasioError::new(CasioErrorCode::SyntaxError)),
            };
            Ok(VctEvalValue::Scalar(out.check_casio_range()?))
        }
        _ => Err(CasioError::with_span(
            CasioErrorCode::SyntaxError,
            span.0,
            span.1,
        )),
    };
    stack.pop_command();
    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::VctSlot;

    #[test]
    fn vector_cross_2d_promotion_dot_precedence_and_stack_limit() {
        let mut st = MachineState::new();
        st.switch_mode(CalcMode::Vector);
        let a = VctVal {
            dim: 2,
            data: [Dec24::from_i64(2), Dec24::from_i64(3), Dec24::ZERO],
        };
        let b = VctVal {
            dim: 2,
            data: [Dec24::from_i64(4), Dec24::from_i64(5), Dec24::ZERO],
        };
        st.memory.set_vector(VctSlot::VctA, a.to_vector_data());
        st.memory.set_vector(VctSlot::VctB, b.to_vector_data());

        let out = eval_vector_expression(&mut st, "VctA×VctB").unwrap();
        let VctEvalValue::Vector(v) = out.value else {
            panic!("expected vector");
        };
        assert_eq!(v.dim, 3);
        assert_eq!(v.data[2], Dec24::from_i64(-2));

        // Dot product L9 binds tighter than cross/scalar mul L10:
        // (VctA•VctB)×VctA = (2*4 + 3*5) * (2,3) = 23 * (2,3) = (46, 69)
        let prec = eval_vector_expression(&mut st, "VctA•VctB×VctA").unwrap();
        let VctEvalValue::Vector(vp) = prec.value else {
            panic!("expected vector");
        };
        assert_eq!(vp.dim, 2);
        assert_eq!(vp.data[0], Dec24::from_i64(46));
        assert_eq!(vp.data[1], Dec24::from_i64(69));

        // Vector stack limit = 5 -> 6 nested additions trigger Stack ERROR
        let err = eval_vector_expression(
            &mut st,
            "VctA+(VctA+(VctA+(VctA+(VctA+VctA))))",
        )
        .unwrap_err();
        assert_eq!(err.code, CasioErrorCode::StackError);
    }
}
