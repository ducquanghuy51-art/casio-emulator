//! Mode 2: `Complex` evaluator (`a+bi`, `r∠θ`, `Arg`, `Conjg`, `ReP`, `ImP`, `Abs`,
//! `▶r∠θ`, `▶a+bi`, effective 5-slot numeric stack, `z^n` limited to `n ∈ {-1, 0, 1, 2, 3}`,
//! `√(negative real)` allowed while `√(non-real)` raises `Math ERROR`).

use crate::formatter::format_real;
use crate::kernel::arithmetic_ext::{apply_metric_conversion, dms_to_dec, scientific_constant_dec};
use crate::kernel::dec24::Dec24;
use crate::kernel::exact_rational::ExactRational;
use crate::kernel::exact_surd::RealValue;
use crate::kernel::exact_trig::{acos_val, asin_val, atan_val, cos_val, sin_val, tan_val};
use crate::kernel::power_root::{nth_root, pow_real};
use crate::kernel::transcendental;
use crate::parser::ast::{BinOp, ExprArena, ExprId, ExprNode, PostfixOp, UnaryOp};
use crate::parser::parser::{Statement, parse_program};
use crate::parser::stack_tracker::StackTracker;
use crate::state::{MachineState, StoredScalar};
use crate::types::{AngleUnit, CalcMode, CasioError, CasioErrorCode, ComplexFormat};

/// Stack-only high-precision complex number over `Dec24`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComplexVal {
    pub re: Dec24,
    pub im: Dec24,
}

impl ComplexVal {
    pub const ZERO: Self = Self {
        re: Dec24::ZERO,
        im: Dec24::ZERO,
    };
    pub const ONE: Self = Self {
        re: Dec24::ONE,
        im: Dec24::ZERO,
    };
    pub const I: Self = Self {
        re: Dec24::ZERO,
        im: Dec24::ONE,
    };

    #[inline]
    pub const fn new(re: Dec24, im: Dec24) -> Self {
        Self { re, im }
    }

    #[inline]
    pub const fn from_real(re: Dec24) -> Self {
        Self {
            re,
            im: Dec24::ZERO,
        }
    }

    #[inline]
    pub const fn is_real(self) -> bool {
        self.im.is_zero()
    }

    #[inline]
    pub fn is_zero(self) -> bool {
        self.re.is_zero() && self.im.is_zero()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn neg(self) -> Self {
        Self {
            re: self.re.neg(),
            im: self.im.neg(),
        }
    }

    pub fn conjg(self) -> Self {
        Self {
            re: self.re,
            im: self.im.neg(),
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn add(self, rhs: Self) -> Result<Self, CasioError> {
        let re = self.re.add(rhs.re)?.check_casio_range()?;
        let im = self.im.add(rhs.im)?.check_casio_range()?;
        Ok(Self { re, im }.snap_tiny_noise())
    }

    #[allow(clippy::should_implement_trait)]
    pub fn sub(self, rhs: Self) -> Result<Self, CasioError> {
        let re = self.re.sub(rhs.re)?.check_casio_range()?;
        let im = self.im.sub(rhs.im)?.check_casio_range()?;
        Ok(Self { re, im }.snap_tiny_noise())
    }

    /// [`Dec24::without_residue`] of both parts.
    fn without_residue(self, rhs: Self, sum: Self) -> Self {
        Self {
            re: self.re.without_residue(rhs.re, sum.re),
            im: self.im.without_residue(rhs.im, sum.im),
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn mul(self, rhs: Self) -> Result<Self, CasioError> {
        let re = self
            .re
            .mul(rhs.re)?
            .sub(self.im.mul(rhs.im)?)?
            .check_casio_range()?;
        let im = self
            .re
            .mul(rhs.im)?
            .add(self.im.mul(rhs.re)?)?
            .check_casio_range()?;
        Ok(Self { re, im }.snap_tiny_noise())
    }

    /// Overflow-safe Smith's formula for complex division `(a+bi) / (c+di)`.
    #[allow(clippy::should_implement_trait)]
    pub fn div(self, rhs: Self) -> Result<Self, CasioError> {
        if rhs.is_zero() {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        let (re, im) = if rhs.im.abs() <= rhs.re.abs() {
            let r = rhs.im.div(rhs.re)?;
            let den = rhs.re.add(rhs.im.mul(r)?)?;
            let re = self.re.add(self.im.mul(r)?)?.div(den)?;
            let im = self.im.sub(self.re.mul(r)?)?.div(den)?;
            (re, im)
        } else {
            let r = rhs.re.div(rhs.im)?;
            let den = rhs.im.add(rhs.re.mul(r)?)?;
            let re = self.re.mul(r)?.add(self.im)?.div(den)?;
            let im = self.im.mul(r)?.sub(self.re)?.div(den)?;
            (re, im)
        };
        Ok(Self {
            re: re.check_casio_range()?,
            im: im.check_casio_range()?,
        }
        .snap_tiny_noise())
    }

    /// Overflow-safe Euclidean modulus `|z| = sqrt(re^2 + im^2)`.
    pub fn abs_mod(self) -> Result<Dec24, CasioError> {
        let ax = self.re.abs();
        let ay = self.im.abs();
        if ax.is_zero() && ay.is_zero() {
            return Ok(Dec24::ZERO);
        }
        let (big, small) = if ax >= ay { (ax, ay) } else { (ay, ax) };
        let ratio = small.div(big)?;
        let h = big.mul(transcendental::sqrt(Dec24::ONE.add(ratio.mul(ratio)?)?)?)?;
        h.check_casio_range()
    }

    /// Principal argument `Arg(z)` in `(-180°, 180°]` (or Rad/Gra equivalent).
    /// `Arg(0) -> Math ERROR`.
    pub fn arg(self, unit: AngleUnit) -> Result<Dec24, CasioError> {
        if self.is_zero() {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        let rad = transcendental::atan2_rad(self.im, self.re)?;
        let angle = transcendental::rad_to_angle(rad, unit)?;
        angle.check_casio_range()
    }

    /// Constructs a complex number from polar coordinates `r ∠ θ`.
    pub fn from_polar(r: Dec24, theta: Dec24, unit: AngleUnit) -> Result<Self, CasioError> {
        let th = RealValue::from_dec(theta);
        let cos_t = cos_val(&th, unit)?.dec;
        let sin_t = sin_val(&th, unit)?.dec;
        let re = r.mul(cos_t)?.check_casio_range()?;
        let im = r.mul(sin_t)?.check_casio_range()?;
        Ok(Self { re, im }.snap_tiny_noise())
    }

    /// Snaps trig/arithmetic cancellation residue smaller than `1e-21 * |other|` (3 ULPs of `Dec24`).
    fn snap_tiny_noise(mut self) -> Self {
        if !self.re.is_zero() && !self.im.is_zero() {
            let eps = Dec24::from_i128_exp(1, -21).unwrap_or(Dec24::ZERO);
            if let Ok(thresh_re) = self.im.abs().mul(eps)
                && self.re.abs() <= thresh_re
            {
                self.re = Dec24::ZERO;
            }
            if let Ok(thresh_im) = self.re.abs().mul(eps)
                && self.im.abs() <= thresh_im
            {
                self.im = Dec24::ZERO;
            }
        }
        self
    }

    pub fn round_casio_15(self) -> Result<Self, CasioError> {
        Ok(Self {
            re: self.re.round_casio_15()?,
            im: self.im.round_casio_15()?,
        })
    }
}

#[derive(Debug, Clone)]
pub enum ComplexDisplayKind {
    Rectangular { re: Dec24, im: Dec24 },
    Polar { r: Dec24, theta: Dec24 },
}

#[derive(Debug, Clone)]
pub struct ComplexEvalOutput {
    pub value: ComplexVal,
    pub format: ComplexFormat,
    pub display: String,
    pub kind: ComplexDisplayKind,
}

/// Evaluates an expression in Mode 2 (`Complex`), updating `Ans` (and NOT `PreAns`).
pub fn eval_complex_expression(
    state: &mut MachineState,
    input: &str,
) -> Result<ComplexEvalOutput, CasioError> {
    let prog = parse_program(input)?;
    if prog.statements.len() != 1 {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    }
    let Statement::Expr(root) = prog.statements[0] else {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    };

    // Unwrap top-level display conversion postfix (`▶r∠θ` / `▶a+bi`) if present
    let (eval_root, format_override) = match prog.arena.get(root) {
        Some(ExprNode::Postfix {
            op: PostfixOp::ToPolar,
            operand,
            ..
        }) => (*operand, Some(ComplexFormat::Polar)),
        Some(ExprNode::Postfix {
            op: PostfixOp::ToRect,
            operand,
            ..
        }) => (*operand, Some(ComplexFormat::Rectangular)),
        _ => (root, None),
    };

    let mut stack = StackTracker::new(CalcMode::Complex);
    let raw_val = eval_node(state, &prog.arena, eval_root, &mut stack)?;
    let val = raw_val.round_casio_15()?;

    // Update `Ans` only (Casio fx-580VN X Complex mode does NOT support `PreAns`)
    state.memory.ans = StoredScalar::from_complex_dec(val.re, val.im);

    let effective_format = format_override.unwrap_or(state.setup.complex_format);
    let (display, kind) = match effective_format {
        ComplexFormat::Polar => {
            let (r, theta) = if val.is_zero() {
                (Dec24::ZERO, Dec24::ZERO)
            } else {
                let r = val.abs_mod()?.round_casio_15()?;
                let th = val.arg(state.setup.angle_unit)?.round_casio_15()?;
                (r, th)
            };
            let r_str = format_complex_component(r, &state.setup)?;
            let th_str = format_real(&RealValue::from_dec(theta), &state.setup)?;
            (
                format!("{r_str}∠{th_str}"),
                ComplexDisplayKind::Polar { r, theta },
            )
        }
        ComplexFormat::Rectangular => {
            let disp = format_rect_display(val, &state.setup)?;
            (
                disp,
                ComplexDisplayKind::Rectangular {
                    re: val.re,
                    im: val.im,
                },
            )
        }
    };

    Ok(ComplexEvalOutput {
        value: val,
        format: effective_format,
        display,
        kind,
    })
}

fn format_complex_component(
    v: Dec24,
    setup: &crate::state::SetupState,
) -> Result<String, CasioError> {
    if setup.input_output.is_math_output() {
        return format_real(&RealValue::recover(v), setup);
    }
    format_real(&RealValue::from_dec(v), setup)
}

pub(crate) fn format_rect_display(
    val: ComplexVal,
    setup: &crate::state::SetupState,
) -> Result<String, CasioError> {
    if val.im.is_zero() {
        return format_complex_component(val.re, setup);
    }
    let im_abs = val.im.abs();
    let im_part = if im_abs == Dec24::ONE {
        "i".to_string()
    } else {
        format!("{}i", format_complex_component(im_abs, setup)?)
    };
    if val.re.is_zero() {
        if val.im.is_negative() {
            Ok(format!("-{im_part}"))
        } else {
            Ok(im_part)
        }
    } else {
        let re_str = format_complex_component(val.re, setup)?;
        let sign = if val.im.is_negative() { "-" } else { "+" };
        Ok(format!("{re_str}{sign}{im_part}"))
    }
}

fn read_stored_complex(s: &StoredScalar) -> Result<ComplexVal, CasioError> {
    Ok(ComplexVal::new(s.re, s.im))
}

fn require_real(v: ComplexVal) -> Result<Dec24, CasioError> {
    if !v.is_real() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    Ok(v.re)
}

fn eval_node(
    state: &MachineState,
    arena: &ExprArena,
    id: ExprId,
    stack: &mut StackTracker,
) -> Result<ComplexVal, CasioError> {
    stack.open_brackets(arena, id)?;
    let value = eval_unbracketed(state, arena, id, stack)?;
    stack.close_brackets(arena, id);
    Ok(value)
}

fn eval_unbracketed(
    state: &MachineState,
    arena: &ExprArena,
    id: ExprId,
    stack: &mut StackTracker,
) -> Result<ComplexVal, CasioError> {
    let node = arena
        .get(id)
        .ok_or_else(|| CasioError::new(CasioErrorCode::SyntaxError))?;
    match node {
        ExprNode::Number { raw, .. } => Ok(ComplexVal::from_real(Dec24::parse_str(raw)?)),
        ExprNode::Recurring {
            int_part,
            non_repeat,
            repeat,
            ..
        } => {
            let rat = ExactRational::from_recurring(false, int_part, non_repeat, repeat)?;
            Ok(ComplexVal::from_real(rat.to_dec24()?))
        }
        ExprNode::Sexagesimal { deg, min, sec, .. } => {
            let d = Dec24::parse_str(deg)?;
            let m = Dec24::parse_str(min)?;
            let s = Dec24::parse_str(sec)?;
            Ok(ComplexVal::from_real(dms_to_dec(d, m, s)?.dec))
        }
        ExprNode::Pi { .. } => Ok(ComplexVal::from_real(transcendental::PI)),
        ExprNode::EulerE { .. } => Ok(ComplexVal::from_real(transcendental::STORED_E)),
        ExprNode::ImagI { .. } => Ok(ComplexVal::I),
        ExprNode::ConstRef { symbol, .. } => {
            Ok(ComplexVal::from_real(scientific_constant_dec(symbol)?))
        }
        ExprNode::Var { slot, .. } => read_stored_complex(state.memory.get_var(*slot)),
        ExprNode::MemM { .. } => read_stored_complex(&state.memory.independent_m),
        ExprNode::Ans { .. } => read_stored_complex(&state.memory.ans),
        ExprNode::PreAns { span }
        | ExprNode::Mat { span, .. }
        | ExprNode::MatAns { span }
        | ExprNode::Vct { span, .. }
        | ExprNode::VctAns { span }
        | ExprNode::Stat { span, .. } => Err(CasioError::with_span(
            CasioErrorCode::SyntaxError,
            span.0,
            span.1,
        )),
        ExprNode::Unary { op, operand, span } => {
            stack.push_command(*span)?;
            let v = eval_node(state, arena, *operand, stack)?;
            stack.pop_command();
            match op {
                UnaryOp::Neg => Ok(v.neg()),
                UnaryOp::Pos => Ok(v),
            }
        }
        ExprNode::Postfix { op, operand, span } => {
            stack.enter_left(*span)?;
            let v = eval_node(state, arena, *operand, stack)?;
            stack.leave_left();
            match op {
                PostfixOp::Square => v.mul(v),
                PostfixOp::Cube => v.mul(v)?.mul(v),
                PostfixOp::Reciprocal => ComplexVal::ONE.div(v),
                PostfixOp::Percent => v.div(ComplexVal::from_real(Dec24::from_i64(100))),
                PostfixOp::Factorial => {
                    let r = require_real(v)?;
                    Ok(ComplexVal::from_real(
                        crate::kernel::arithmetic_ext::factorial(r)?.dec,
                    ))
                }
                PostfixOp::AngleOverride(from_unit) => {
                    let r = require_real(v)?;
                    let rad = transcendental::angle_to_rad(r, *from_unit)?;
                    let converted = transcendental::rad_to_angle(rad, state.setup.angle_unit)?;
                    Ok(ComplexVal::from_real(converted.check_casio_range()?))
                }
                PostfixOp::EngPrefix(exp10) => {
                    let r = require_real(v)?;
                    let factor = Dec24::from_i128_exp(1, *exp10)?;
                    Ok(ComplexVal::from_real(r.mul(factor)?.check_casio_range()?))
                }
                PostfixOp::ToPolar | PostfixOp::ToRect | PostfixOp::StatEstimate(_) => Err(CasioError::with_span(
                    CasioErrorCode::SyntaxError,
                    span.0,
                    span.1,
                )),
            }
        }
        ExprNode::Conv {
            code,
            operand,
            span,
        } => {
            stack.enter_left(*span)?;
            let v = eval_node(state, arena, *operand, stack)?;
            stack.leave_left();
            let r = require_real(v)?;
            Ok(ComplexVal::from_real(
                apply_metric_conversion(&RealValue::from_dec(r), code)?.dec,
            ))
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
            stack.push_numeric(*span)?;
            let rv = eval_node(state, arena, *rhs, stack)?;
            stack.push_numeric(*span)?;
            stack.pop_numeric();
            stack.pop_numeric();
            stack.pop_command();

            match op {
                BinOp::Add => lv.add(rv).map(|sum| lv.without_residue(rv, sum)),
                BinOp::Sub => lv.sub(rv).map(|sum| lv.without_residue(rv, sum)),
                BinOp::Mul | BinOp::ImplicitMul => lv.mul(rv),
                BinOp::Div | BinOp::Frac => lv.div(rv),
                BinOp::PolarAngle => {
                    let r = require_real(lv)?;
                    let th = require_real(rv)?;
                    ComplexVal::from_polar(r, th, state.setup.angle_unit)
                }
                BinOp::Pow => complex_pow(lv, rv),
                BinOp::DivRem | BinOp::NPr | BinOp::NCr | BinOp::DotProd => Err(
                    CasioError::with_span(CasioErrorCode::SyntaxError, span.0, span.1),
                ),
            }
        }
        ExprNode::Call { name, args, span } => eval_call(state, arena, name, args, *span, stack),
    }
}

/// Complex power obeying Casio fx-580VN X hardware limits:
/// - Real base & real exponent -> real `pow_real`.
/// - Non-real exponent (`e^i`, `2^i`) -> `Math ERROR`.
/// - Non-real base -> integer exponent restricted to `{-1, 0, 1, 2, 3}` (`(1+i)^4 -> Math ERROR`).
fn complex_pow(base: ComplexVal, exp: ComplexVal) -> Result<ComplexVal, CasioError> {
    if !exp.is_real() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if base.is_real() {
        let res = pow_real(&RealValue::from_dec(base.re), &RealValue::from_dec(exp.re))?;
        return Ok(ComplexVal::from_real(res.dec));
    }
    match exp.re.to_i64_exact() {
        Some(-1) => ComplexVal::ONE.div(base),
        Some(0) => Ok(ComplexVal::ONE),
        Some(1) => Ok(base),
        Some(2) => base.mul(base),
        Some(3) => base.mul(base)?.mul(base),
        _ => Err(CasioError::new(CasioErrorCode::MathError)),
    }
}

fn eval_call(
    state: &MachineState,
    arena: &ExprArena,
    name: &str,
    args: &[ExprId],
    span: (usize, usize),
    stack: &mut StackTracker,
) -> Result<ComplexVal, CasioError> {
    stack.push_command(span)?;
    let res = match name {
        "Arg" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let z = eval_node(state, arena, args[0], stack)?;
            Ok(ComplexVal::from_real(z.arg(state.setup.angle_unit)?))
        }
        "Conjg" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let z = eval_node(state, arena, args[0], stack)?;
            Ok(z.conjg())
        }
        "ReP" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let z = eval_node(state, arena, args[0], stack)?;
            Ok(ComplexVal::from_real(z.re))
        }
        "ImP" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let z = eval_node(state, arena, args[0], stack)?;
            Ok(ComplexVal::from_real(z.im))
        }
        "Abs" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let z = eval_node(state, arena, args[0], stack)?;
            Ok(ComplexVal::from_real(z.abs_mod()?))
        }
        "sqrt" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let z = eval_node(state, arena, args[0], stack)?;
            // Casio fx-580VN X: √(real < 0) = i√|x|, √(non-real) -> Math ERROR!
            if !z.is_real() {
                return Err(CasioError::new(CasioErrorCode::MathError));
            }
            if z.re.is_negative() {
                let im = transcendental::sqrt(z.re.abs())?.check_casio_range()?;
                Ok(ComplexVal::new(Dec24::ZERO, im))
            } else {
                let re = transcendental::sqrt(z.re)?.check_casio_range()?;
                Ok(ComplexVal::from_real(re))
            }
        }
        "cbrt" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let z = eval_node(state, arena, args[0], stack)?;
            let r = require_real(z)?;
            Ok(ComplexVal::from_real(
                nth_root(&RealValue::from_int(3), &RealValue::from_dec(r))?.dec,
            ))
        }
        "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "sinh" | "cosh" | "tanh"
        | "asinh" | "acosh" | "atanh" | "ln" | "log" => {
            if args.len() != 1 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let z = eval_node(state, arena, args[0], stack)?;
            let r = require_real(z)?;
            let unit = state.setup.angle_unit;
            let rv = RealValue::from_dec(r);
            let out = match name {
                "sin" => sin_val(&rv, unit)?.dec,
                "cos" => cos_val(&rv, unit)?.dec,
                "tan" => tan_val(&rv, unit)?.dec,
                "asin" => asin_val(&rv, unit)?.dec,
                "acos" => acos_val(&rv, unit)?.dec,
                "atan" => atan_val(&rv, unit)?.dec,
                "sinh" => transcendental::sinh(r)?,
                "cosh" => transcendental::cosh(r)?,
                "tanh" => transcendental::tanh(r)?,
                "asinh" => transcendental::asinh(r)?,
                "acosh" => transcendental::acosh(r)?,
                "atanh" => transcendental::atanh(r)?,
                "ln" => transcendental::ln(r)?,
                "log" => transcendental::log10(r)?,
                _ => return Err(CasioError::new(CasioErrorCode::SyntaxError)),
            };
            Ok(ComplexVal::from_real(out.check_casio_range()?))
        }
        "log_base" => {
            if args.len() != 2 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let b = require_real(eval_node(state, arena, args[0], stack)?)?;
            let x = require_real(eval_node(state, arena, args[1], stack)?)?;
            Ok(ComplexVal::from_real(
                transcendental::log_base(b, x)?.check_casio_range()?,
            ))
        }
        // Explicitly forbidden in Mode 2 (`02-complex.md` §6)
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
    use crate::state::MachineState;

    #[test]
    fn complex_polar_and_precedence() {
        let mut st = MachineState::new();
        st.switch_mode(CalcMode::Complex);
        let out = eval_complex_expression(&mut st, "2∠30×3∠60").unwrap();
        assert!(out.value.re.abs().to_f64() < 1e-12);
        assert!((out.value.im.to_f64() - 6.0).abs() < 1e-12);
    }

    #[test]
    fn complex_power_limit_and_sqrt_rules() {
        let mut st = MachineState::new();
        st.switch_mode(CalcMode::Complex);

        let sq = eval_complex_expression(&mut st, "√(-4)").unwrap();
        assert_eq!(sq.value.re, Dec24::ZERO);
        assert_eq!(sq.value.im, Dec24::from_i64(2));

        let err_sq = eval_complex_expression(&mut st, "√(i)").unwrap_err();
        assert_eq!(err_sq.code, CasioErrorCode::MathError);

        let cube = eval_complex_expression(&mut st, "(1+i)^3").unwrap();
        assert_eq!(cube.value.re, Dec24::from_i64(-2));
        assert_eq!(cube.value.im, Dec24::from_i64(2));

        let err_pow = eval_complex_expression(&mut st, "(1+i)^4").unwrap_err();
        assert_eq!(err_pow.code, CasioErrorCode::MathError);
    }
}
