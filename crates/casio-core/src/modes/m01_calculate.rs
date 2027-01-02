//! Mode 1: `Calculate` evaluator supporting 13-level precedence, `StackTracker`,
//! exact `MathO`, `∫`, `d/dx`, `Σ`, `∏`, `CALC`, `SOLVE`, `Pol`/`Rec`, `÷R`, `FACT`,
//! `CONST`, `CONV`, `Ans`/`PreAns`/`M`/`A–F, x, y, z`, and multi-statement `:`.

use crate::formatter::{format_decimal, format_real, format_sexagesimal, rnd_value, sd_toggle_cycle};
use crate::kernel::arithmetic_ext::{
    apply_metric_conversion, div_rem, dms_to_dec, factorial, gcd_casio, int_trunc,
    intg_floor, lcm_casio, ncr, npr, percent_add_sub, percent_unary, pol, rec,
    scientific_constant_dec,
};
use crate::kernel::dec24::{CASIO_INTERNAL_DIGITS, Dec24};
use crate::kernel::exact_rational::ExactRational;
use crate::kernel::exact_surd::{ExactValue, RealValue};
use crate::kernel::exact_trig::{acos_val, asin_val, atan_val, cos_val, sin_val, tan_val};
use crate::kernel::numerical::{differentiate_richardson, integrate_gk15, solve_root};
use crate::kernel::power_root::{nth_root, pow_real};
use crate::kernel::rng::SeedableRng;
use crate::kernel::transcendental;
use crate::parser::ast::{BinOp, ExprArena, ExprId, ExprNode, PostfixOp, UnaryOp};
use crate::modes::m06_statistics::{normal_area, statistic, statistical_estimate};
use crate::parser::parser::{Statement, parse_program, parse_program_in};
use crate::parser::stack_tracker::StackTracker;
use crate::state::{MachineState, StoredForm, StoredScalar};
use crate::types::{InputOutputFormat, AngleUnit, CasioError, CasioErrorCode, FractionResult, VarSlot};

#[derive(Debug, Clone)]
pub enum SpecialOutput {
    DivRem { quotient: i64, remainder: Dec24 },
    Pol { r: Dec24, theta: Dec24 },
    Rec { x: Dec24, y: Dec24 },
    MultiSteps(Vec<Dec24>),
    Solve { var_name: String, root: Dec24, residual: Dec24 },
    Sexagesimal(String),
}

#[derive(Debug, Clone)]
pub struct CalcEvalOutput {
    pub value: RealValue,
    pub display: String,
    pub exact: Option<String>,
    pub toggled_displays: Option<Vec<String>>,
    pub special: Option<SpecialOutput>,
}

/// Evaluates an expression or multi-statement (`:`) string in `Calculate` (or checks stack in `Complex`).
pub fn eval_expression(
    state: &mut MachineState,
    input: &str,
    sd_toggles: Option<usize>,
) -> Result<CalcEvalOutput, CasioError> {
    let prog = parse_program_in(input, state.mode)?;
    if prog.statements.len() > 1 {
        let mut step_vals = Vec::with_capacity(prog.statements.len());
        let mut last_val = RealValue::ZERO;
        for stmt in &prog.statements {
            let Statement::Expr(root) = stmt else {
                return Err(CasioError::new(CasioErrorCode::SyntaxError));
            };
            let v = eval_single_expr(state, &prog.arena, *root, false, None)?;
            let dec = v.dec.round_casio_15()?;
            state
                .memory
                .push_ans_calculate(StoredScalar::from_dec(dec));
            step_vals.push(dec);
            last_val = v;
        }
        let display = format_real(&last_val, &state.setup)?;
        return Ok(CalcEvalOutput {
            value: last_val,
            display,
            exact: None,
            toggled_displays: None,
            special: Some(SpecialOutput::MultiSteps(step_vals)),
        });
    }

    let Statement::Expr(root) = prog.statements[0] else {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    };

    // Detect top-level special expressions (`÷R`, `Pol`, `Rec`, sexagesimal)
    let mut stack = StackTracker::new(state.mode);
    stack.open_brackets(&prog.arena, root)?;
    let mut ordinary = None;
    if let Some(ExprNode::Binary {
        op: BinOp::DivRem,
        lhs,
        rhs,
        span,
    }) = prog.arena.get(root)
    {
        let lv = eval_node(state, &prog.arena, *lhs, &mut stack, false, None)?;
        stack.push_command(*span)?;
        stack.push_numeric(*span)?;
        let rv = eval_node(state, &prog.arena, *rhs, &mut stack, false, None)?;
        if let Some((q, r)) = quotient_and_remainder(&lv, &rv) {
            let q_val = RealValue::from_int(q);
            let remainder = r.to_dec24()?.round_casio_15()?;
            // A remainder is never a fraction: 5.5÷R2 is `2, R=1.5`
            let r_text = if r.is_integer() {
                r.num().to_string()
            } else {
                format_real(&RealValue::from_dec(remainder), &state.setup)?
            };
            state.memory.push_ans_calculate(StoredScalar::from_dec(q_val.dec));
            // Manual, p. 43: the quotient is kept in E and the remainder in F
            for (slot, number) in [(VarSlot::E, q_val.dec), (VarSlot::F, remainder)] {
                state.memory.set_var(slot, StoredScalar::from_dec(number));
            }
            return Ok(CalcEvalOutput {
                value: q_val,
                display: format!("{q}, R={r_text}"),
                exact: None,
                toggled_displays: None,
                special: Some(SpecialOutput::DivRem { quotient: q, remainder }),
            });
        }
        ordinary = Some(lv.div(&rv)?);
    }

    if let Some(ExprNode::Call { name, args, span }) = prog.arena.get(root)
        && (name == "Pol" || name == "Rec")
    {
        stack.push_command(*span)?;
        let (a, b) = require_2_args(state, &prog.arena, args, &mut stack, false, None)?;
        if name == "Pol" {
            let (r, th) = pol(a.dec, b.dec, state.setup.angle_unit)?;
            let r15 = r.round_casio_15()?;
            let th15 = th.round_casio_15()?;
            state.memory.set_var(VarSlot::X, StoredScalar::from_dec(r15));
            state.memory.set_var(VarSlot::Y, StoredScalar::from_dec(th15));
            state
                .memory
                .push_ans_calculate(StoredScalar::from_dec(r15));
            return Ok(CalcEvalOutput {
                value: RealValue::from_dec(r15),
                display: format!("r={}, θ={}", r15, th15),
                exact: None,
                toggled_displays: None,
                special: Some(SpecialOutput::Pol { r: r15, theta: th15 }),
            });
        } else {
            let (x, y) = rec(a.dec, b.dec, state.setup.angle_unit)?;
            let x15 = x.round_casio_15()?;
            let y15 = y.round_casio_15()?;
            state.memory.set_var(VarSlot::X, StoredScalar::from_dec(x15));
            state.memory.set_var(VarSlot::Y, StoredScalar::from_dec(y15));
            state
                .memory
                .push_ans_calculate(StoredScalar::from_dec(x15));
            return Ok(CalcEvalOutput {
                value: RealValue::from_dec(x15),
                display: format!("x={}, y={}", x15, y15),
                exact: None,
                toggled_displays: None,
                special: Some(SpecialOutput::Rec { x: x15, y: y15 }),
            });
        }
    }

    let has_sexagesimal =
        any_node(&prog.arena, root, false, &mut |node| match memory_read(state, node) {
            Some(stored) => stored.form == StoredForm::Sexagesimal,
            None => matches!(node, ExprNode::Sexagesimal { .. }),
        });
    let val = match ordinary {
        Some(quotient) => quotient,
        None => eval_single_expr(state, &prog.arena, root, false, None)?,
    };
    let dec15 = val.dec.round_casio_15()?;
    // `LineO` shows a fraction first only when one was typed: 1⌟7, but 1÷7 is 0.1428571429 (p. 28)
    let as_decimal = matches!(
        state.setup.input_output,
        InputOutputFormat::LineILineO | InputOutputFormat::LineIDecimalO
    ) && !any_node(&prog.arena, root, true, &mut |node| match memory_read(state, node) {
            Some(stored) => stored.is_fraction(),
            None => matches!(
                node,
                ExprNode::Binary { op: BinOp::Frac, .. }
            ),
        });
    state.memory.push_ans_calculate(if has_sexagesimal {
        StoredScalar { form: StoredForm::Sexagesimal, ..StoredScalar::from_dec(dec15) }
    } else if as_decimal {
        StoredScalar::from_dec(dec15)
    } else {
        StoredScalar::from_real(&val)?
    });

    let exact_str = if state.setup.input_output.is_math_output() {
        val.exact
            .as_ref()
            .and_then(|e| e.format_matho(state.setup.fraction_result))
    } else {
        None
    };

    let (display, special) = if has_sexagesimal {
        let dms = format_sexagesimal(dec15, &state.setup)?;
        (dms.clone(), Some(SpecialOutput::Sexagesimal(dms)))
    } else if as_decimal {
        (format_decimal(dec15, &state.setup)?, None)
    } else {
        (format_real(&val, &state.setup)?, None)
    };

    let toggled_displays = if let Some(count) = sd_toggles
        && count > 0
    {
        let full_cycle = sd_toggle_cycle(&val, &state.setup)?;
        // Subsequent presses after initial display (cycle[1..], wrapping if needed)
        let mut toggles = Vec::with_capacity(count);
        let shown = full_cycle.iter().position(|form| *form == display).unwrap_or(0);
        for step in shown + 1..=shown + count {
            if !full_cycle.is_empty() {
                toggles.push(full_cycle[step % full_cycle.len()].clone());
            }
        }
        Some(toggles)
    } else {
        None
    };

    Ok(CalcEvalOutput {
        value: RealValue {
            dec: dec15,
            exact: val.exact,
        },
        display,
        exact: exact_str,
        toggled_displays,
        special,
    })
}

/// Evaluates `CALC` with variable assignments (`y = x^2 + 2A`) and explicit variable map.
pub fn eval_calc(
    state: &mut MachineState,
    input: &str,
    vars: &[(VarSlot, Dec24)],
) -> Result<CalcEvalOutput, CasioError> {
    for &(slot, v) in vars {
        state.memory.set_var(slot, StoredScalar::from_dec(v));
    }
    let prog = parse_program(input)?;
    let mut last_val = RealValue::ZERO;
    for stmt in &prog.statements {
        match stmt {
            Statement::Expr(root) => {
                last_val = eval_single_expr(state, &prog.arena, *root, false, None)?;
            }
            Statement::Equation {
                rhs,
                assign_var: Some(slot),
                ..
            } => {
                last_val = eval_single_expr(state, &prog.arena, *rhs, false, None)?;
                let d15 = last_val.dec.round_casio_15()?;
                state.memory.set_var(*slot, StoredScalar::from_dec(d15));
            }
            Statement::Equation { assign_var: None, .. } => {
                return Err(CasioError::new(CasioErrorCode::SyntaxError));
            }
        }
    }
    let dec15 = last_val.dec.round_casio_15()?;
    state
        .memory
        .push_ans_calculate(StoredScalar::from_dec(dec15));
    let display = format_real(&last_val, &state.setup)?;
    Ok(CalcEvalOutput {
        value: RealValue {
            dec: dec15,
            exact: last_val.exact,
        },
        display,
        exact: None,
        toggled_displays: None,
        special: None,
    })
}

/// Evaluates `SOLVE` (`LHS = RHS` or `Expr = 0`) for `target_var` starting from `seed`.
pub fn eval_solve(
    state: &mut MachineState,
    equation: &str,
    target_opt: Option<VarSlot>,
    seeds: &[(VarSlot, Dec24)],
) -> Result<CalcEvalOutput, CasioError> {
    for &(slot, v) in seeds {
        state.memory.set_var(slot, StoredScalar::from_dec(v));
    }
    let prog = parse_program(equation)?;
    if prog.statements.len() != 1 {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    }

    let (lhs_id, rhs_opt) = match &prog.statements[0] {
        Statement::Expr(id) => (*id, None),
        Statement::Equation { lhs, rhs, .. } => (*lhs, Some(*rhs)),
    };

    // Forbid calculus / Pol / Rec / ÷R inside SOLVE
    if contains_forbidden_in_solve(&prog.arena, lhs_id)
        || rhs_opt.is_some_and(|r| contains_forbidden_in_solve(&prog.arena, r))
    {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    }

    // Collect variables present in the equation
    let mut found_vars = Vec::new();
    collect_vars(&prog.arena, lhs_id, &mut found_vars);
    if let Some(r) = rhs_opt {
        collect_vars(&prog.arena, r, &mut found_vars);
    }
    if found_vars.is_empty() {
        return Err(CasioError::new(CasioErrorCode::VariableError));
    }

    let target = target_opt.unwrap_or_else(|| {
        if found_vars.contains(&VarSlot::X) {
            VarSlot::X
        } else {
            found_vars[0]
        }
    });

    let seed_val = state.memory.get_var(target).re;
    let arena = &prog.arena;
    let res = solve_root(
        |candidate| {
            let lv = eval_single_expr(state, arena, lhs_id, true, Some((target, candidate)))?;
            match rhs_opt {
                Some(r_id) => {
                    let rv = eval_single_expr(state, arena, r_id, true, Some((target, candidate)))?;
                    lv.dec.sub(rv.dec)
                }
                None => Ok(lv.dec),
            }
        },
        seed_val,
    )?;

    state
        .memory
        .set_var(target, StoredScalar::from_dec(res.root));
    state
        .memory
        .push_ans_calculate(StoredScalar::from_dec(res.root));

    let root_val = RealValue::from_dec(res.root);
    let display = format!("{}={}", target.name(), format_real(&root_val, &state.setup)?);
    Ok(CalcEvalOutput {
        value: root_val,
        display,
        exact: None,
        toggled_displays: None,
        special: Some(SpecialOutput::Solve {
            var_name: target.name().to_string(),
            root: res.root,
            residual: res.residual,
        }),
    })
}

/// Core recursive AST evaluator with explicit `StackTracker` enforcement and variable override.
/// `in_calculus` is for the points where `∫`, `d/dx` and `SOLVE` sample a function: they are not
/// numbers the calculator shows or stores, so they keep the full working precision.
pub(crate) fn eval_single_expr(
    state: &mut MachineState,
    arena: &ExprArena,
    root: ExprId,
    in_calculus: bool,
    bound_var: Option<(VarSlot, Dec24)>,
) -> Result<RealValue, CasioError> {
    let mut stack = StackTracker::new(state.mode);
    eval_node(state, arena, root, &mut stack, in_calculus, bound_var)
}

fn eval_node(
    state: &mut MachineState,
    arena: &ExprArena,
    id: ExprId,
    stack: &mut StackTracker,
    in_calculus: bool,
    bound_var: Option<(VarSlot, Dec24)>,
) -> Result<RealValue, CasioError> {
    stack.open_brackets(arena, id)?;
    let value = eval_bare(state, arena, id, stack, in_calculus, bound_var)?;
    stack.close_brackets(arena, id);
    if in_calculus { Ok(value) } else { value.stored() }
}

/// `eval_node` without the brackets typed around the node and the rounding of its value.
fn eval_bare(
    state: &mut MachineState,
    arena: &ExprArena,
    id: ExprId,
    stack: &mut StackTracker,
    in_calculus: bool,
    bound_var: Option<(VarSlot, Dec24)>,
) -> Result<RealValue, CasioError> {
    let Some(node) = arena.get(id) else {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    };

    match node {
        ExprNode::Number {
            raw,
            is_sci_literal,
            ..
        } => {
            let dec = Dec24::parse_str(raw)?.check_casio_range()?;
            let exact = if !is_sci_literal {
                ExactRational::from_decimal_str(raw).map(ExactValue::Rational)
            } else {
                None
            };
            Ok(RealValue { dec, exact })
        }
        ExprNode::Recurring {
            int_part,
            non_repeat,
            repeat,
            ..
        } => {
            let r = ExactRational::from_recurring(false, int_part, non_repeat, repeat)?;
            RealValue::from_rational(r)
        }
        ExprNode::Sexagesimal { deg, min, sec, .. } => {
            let d = Dec24::parse_str(deg)?;
            let m = Dec24::parse_str(min)?;
            let s = Dec24::parse_str(sec)?;
            dms_to_dec(d, m, s)
        }
        ExprNode::Pi { .. } => RealValue::from_pi_multiple(ExactRational::ONE),
        ExprNode::EulerE { .. } => Ok(RealValue::from_dec(transcendental::E)),
        ExprNode::ConstRef { symbol, .. } => Ok(RealValue::from_dec(scientific_constant_dec(symbol)?)),
        ExprNode::Var { slot, .. } => {
            if let Some((b_slot, b_val)) = bound_var
                && b_slot == *slot
            {
                return Ok(RealValue::from_dec(b_val));
            }
            Ok(stored_to_real(state.memory.get_var(*slot)))
        }
        ExprNode::MemM { .. } => Ok(stored_to_real(&state.memory.independent_m)),
        ExprNode::Ans { .. } => Ok(stored_to_real(&state.memory.ans)),
        ExprNode::PreAns { .. } => Ok(stored_to_real(&state.memory.pre_ans)),
        ExprNode::Stat { name, .. } => Ok(RealValue::from_dec(statistic(state, name)?)),
        ExprNode::ImagI { span }
        | ExprNode::Mat { span, .. }
        | ExprNode::MatAns { span }
        | ExprNode::Vct { span, .. }
        | ExprNode::VctAns { span } => Err(CasioError::with_span(
            CasioErrorCode::SyntaxError,
            span.0,
            span.1,
        )),
        ExprNode::Unary { op, operand, span } => {
            stack.push_command(*span)?;
            let v = eval_node(state, arena, *operand, stack, in_calculus, bound_var)?;
            stack.pop_command();
            match op {
                UnaryOp::Neg => Ok(v.neg()),
                UnaryOp::Pos => Ok(v),
            }
        }
        ExprNode::Postfix { op, operand, span } => {
            stack.enter_left(*span)?;
            let v = eval_node(state, arena, *operand, stack, in_calculus, bound_var)?;
            stack.leave_left();
            match op {
                PostfixOp::Factorial => factorial(v.dec),
                PostfixOp::Percent => percent_unary(&v),
                PostfixOp::Square => pow_real(&v, &RealValue::from_int(2)),
                PostfixOp::Cube => pow_real(&v, &RealValue::from_int(3)),
                PostfixOp::Reciprocal => RealValue::ONE.div(&v),
                PostfixOp::AngleOverride(from_unit) => {
                    convert_angle_override(&v, *from_unit, state.setup.angle_unit)
                }
                PostfixOp::EngPrefix(exp10) => {
                    let factor = Dec24::from_i128_exp(1, *exp10)?;
                    Ok(RealValue::from_dec(v.dec.mul(factor)?.check_casio_range()?))
                }
                PostfixOp::StatEstimate(name) => {
                    Ok(RealValue::from_dec(statistical_estimate(state, name, v.dec)?))
                }
                PostfixOp::ToPolar | PostfixOp::ToRect => Err(CasioError::with_span(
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
            let v = eval_node(state, arena, *operand, stack, in_calculus, bound_var)?;
            stack.leave_left();
            apply_metric_conversion(&v, code)
        }
        ExprNode::Binary {
            op,
            lhs,
            rhs,
            span,
        } => {
            // Casio special markup/discount rule: `A + B%` and `A - B%`
            if matches!(op, BinOp::Add | BinOp::Sub)
                && let Some(ExprNode::Postfix {
                    op: PostfixOp::Percent,
                    operand: pct_inner,
                    ..
                }) = arena.get(*rhs)
            {
                stack.enter_left(*span)?;
                let lv = eval_node(state, arena, *lhs, stack, in_calculus, bound_var)?;
                stack.leave_left();
                stack.push_command(*span)?;
                stack.push_numeric(*span)?;
                stack.open_brackets(arena, *rhs)?;
                let bv = eval_node(state, arena, *pct_inner, stack, in_calculus, bound_var)?;
                stack.close_brackets(arena, *rhs);
                stack.pop_numeric();
                stack.pop_command();
                return percent_add_sub(&lv, &bv, matches!(op, BinOp::Sub));
            }

            stack.enter_left(*span)?;
            let lv = eval_node(state, arena, *lhs, stack, in_calculus, bound_var)?;
            stack.leave_left();
            stack.push_command(*span)?;
            // Holding `lv` on the Casio numeric stack while evaluating `rhs`
            stack.push_numeric(*span)?;
            let rv = eval_node(state, arena, *rhs, stack, in_calculus, bound_var)?;
            // Both `lv` and `rv` reside on the numeric stack at reduction time
            stack.push_numeric(*span)?;
            stack.pop_numeric();
            stack.pop_numeric();
            stack.pop_command();

            let res = match op {
                BinOp::Add if !in_calculus => lv.add_stored(&rv)?,
                BinOp::Sub if !in_calculus => lv.add_stored(&rv.neg())?,
                BinOp::Add => lv.add(&rv)?,
                BinOp::Sub => lv.sub(&rv)?,
                BinOp::Mul | BinOp::ImplicitMul => lv.mul(&rv)?,
                BinOp::Div | BinOp::Frac => lv.div(&rv)?,
                BinOp::DivRem => {
                    if in_calculus {
                        return Err(CasioError::new(CasioErrorCode::SyntaxError));
                    }
                    match quotient_and_remainder(&lv, &rv) {
                        Some((q, _)) => RealValue::from_int(q),
                        None => lv.div(&rv)?,
                    }
                }
                BinOp::Pow => pow_real(&lv, &rv)?,
                BinOp::NPr => npr(lv.dec, rv.dec)?,
                BinOp::NCr => ncr(lv.dec, rv.dec)?,
                BinOp::PolarAngle | BinOp::DotProd => {
                    return Err(CasioError::with_span(
                        CasioErrorCode::SyntaxError,
                        span.0,
                        span.1,
                    ));
                }
            };
            Ok(RealValue {
                dec: res.dec.check_casio_range()?,
                exact: res.exact,
            })
        }
        ExprNode::Call { name, args, span } => {
            eval_call(state, arena, name, args, *span, stack, in_calculus, bound_var)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn eval_call(
    state: &mut MachineState,
    arena: &ExprArena,
    name: &str,
    args: &[ExprId],
    span: (usize, usize),
    stack: &mut StackTracker,
    in_calculus: bool,
    bound_var: Option<(VarSlot, Dec24)>,
) -> Result<RealValue, CasioError> {
    stack.push_command(span)?;
    let result = match name {
        "integrate" => {
            if in_calculus {
                return Err(CasioError::with_span(
                    CasioErrorCode::SyntaxError,
                    span.0,
                    span.1,
                ));
            }
            if !(3..=4).contains(&args.len()) {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let body_id = args[0];
            if contains_forbidden_in_calculus(arena, body_id) {
                return Err(CasioError::new(CasioErrorCode::SyntaxError));
            }
            let a = eval_node(state, arena, args[1], stack, true, bound_var)?.dec;
            let b = eval_node(state, arena, args[2], stack, true, bound_var)?.dec;
            let tol = if args.len() == 4 {
                Some(eval_node(state, arena, args[3], stack, true, bound_var)?.dec)
            } else {
                None
            };
            let val = integrate_gk15(
                |x| Ok(eval_single_expr(state, arena, body_id, true, Some((VarSlot::X, x)))?.dec),
                a,
                b,
                tol,
            )?;
            Ok(RealValue::recover_fraction_or_pi(val))
        }
        "diff" => {
            if in_calculus {
                return Err(CasioError::with_span(
                    CasioErrorCode::SyntaxError,
                    span.0,
                    span.1,
                ));
            }
            if !(2..=3).contains(&args.len()) {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let body_id = args[0];
            if contains_forbidden_in_calculus(arena, body_id) {
                return Err(CasioError::new(CasioErrorCode::SyntaxError));
            }
            let a = eval_node(state, arena, args[1], stack, true, bound_var)?.dec;
            let tol = if args.len() == 3 {
                Some(eval_node(state, arena, args[2], stack, true, bound_var)?.dec)
            } else {
                None
            };
            let val = differentiate_richardson(
                |x| Ok(eval_single_expr(state, arena, body_id, true, Some((VarSlot::X, x)))?.dec),
                a,
                tol,
            )?;
            // The calculator is not exact enough to find 2π for d/d𝑥(π𝑥²) at 1, or -1/9 for 1/𝑥 at 3,
            // but 𝑥²÷4 at 1 is 1/2
            Ok(match RealValue::recover_rational(val) {
                RealValue { exact: Some(ExactValue::Rational(r)), .. } if r.has_finite_decimals() => {
                    RealValue::from_rational(r)?
                }
                _ => RealValue::from_dec(val),
            })
        }
        "sum" | "prod" => {
            if in_calculus {
                return Err(CasioError::with_span(
                    CasioErrorCode::SyntaxError,
                    span.0,
                    span.1,
                ));
            }
            if args.len() != 3 {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            let body_id = args[0];
            if contains_forbidden_in_calculus(arena, body_id) {
                return Err(CasioError::new(CasioErrorCode::SyntaxError));
            }
            let lo_dec = eval_node(state, arena, args[1], stack, true, bound_var)?.dec;
            let hi_dec = eval_node(state, arena, args[2], stack, true, bound_var)?.dec;
            let (Some(lo), Some(hi)) = (lo_dec.to_i64_exact(), hi_dec.to_i64_exact()) else {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            };
            const LIMIT: i64 = 10_000_000_000;
            if lo > hi || lo.abs() >= LIMIT || hi.abs() >= LIMIT {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            // A sum with no form to show is the sum of its terms cut to 14 digits:
            // 𝑒−Σ(1÷𝑥!) from 0 to 10 is 2.731267×10⁻⁸ (manual, p. 66)
            const TERM_DIGITS: u32 = 14;
            let mut cut_sum = Dec24::ZERO;
            let is_sum = name == "sum";
            let mut acc = if is_sum { RealValue::ZERO } else { RealValue::ONE };
            for k in lo..=hi {
                let term =
                    eval_single_expr(state, arena, body_id, false, Some((VarSlot::X, Dec24::from_i64(k))))?;
                if is_sum {
                    cut_sum = cut_sum.add(term.dec.round_casio_15()?.cut_sig_figs(TERM_DIGITS)?)?;
                    acc = acc.add_stored(&term)?;
                } else {
                    acc = acc.mul(&term)?.stored()?;
                }
            }
            let has_form = match &acc.exact {
                Some(ExactValue::Rational(r)) => r.is_integer() || r.fits_casio_10_chars(FractionResult::Improper),
                form => form.is_some(),
            };
            if is_sum && !has_form && !acc.dec.is_zero() {
                acc = RealValue::from_dec(cut_sum.cut_sig_figs(CASIO_INTERNAL_DIGITS)?);
            }
            Ok(acc)
        }
        "sin" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            sin_val(&a, state.setup.angle_unit)
        }
        "cos" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            cos_val(&a, state.setup.angle_unit)
        }
        "tan" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            tan_val(&a, state.setup.angle_unit)
        }
        "asin" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            asin_val(&a, state.setup.angle_unit)
        }
        "acos" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            acos_val(&a, state.setup.angle_unit)
        }
        "atan" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            atan_val(&a, state.setup.angle_unit)
        }
        "sinh" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            Ok(RealValue::from_dec(transcendental::sinh(a.dec)?))
        }
        "cosh" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            Ok(RealValue::from_dec(transcendental::cosh(a.dec)?))
        }
        "tanh" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            Ok(RealValue::from_dec(transcendental::tanh(a.dec)?))
        }
        "asinh" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            Ok(RealValue::from_dec(transcendental::asinh(a.dec)?))
        }
        "acosh" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            Ok(RealValue::from_dec(transcendental::acosh(a.dec)?))
        }
        "atanh" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            Ok(RealValue::from_dec(transcendental::atanh(a.dec)?))
        }
        "sqrt" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            a.sqrt()
        }
        "cbrt" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            nth_root(&RealValue::from_int(3), &a)
        }
        "ln" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            Ok(RealValue::from_dec(transcendental::ln(a.dec)?))
        }
        "log" => {
            if args.len() == 1 {
                let a = eval_node(state, arena, args[0], stack, in_calculus, bound_var)?;
                Ok(RealValue::from_dec(transcendental::log10(a.dec)?))
            } else if args.len() == 2 {
                let b = eval_node(state, arena, args[0], stack, in_calculus, bound_var)?;
                let x = eval_node(state, arena, args[1], stack, in_calculus, bound_var)?;
                Ok(RealValue::from_dec(transcendental::log_base(b.dec, x.dec)?))
            } else {
                Err(CasioError::new(CasioErrorCode::ArgumentError))
            }
        }
        "log_base" => {
            let (b, x) = require_2_args(state, arena, args, stack, in_calculus, bound_var)?;
            let val = transcendental::log_base(b.unrounded(), x.unrounded())?;
            // If exact integer result (e.g. log_2(16) == 4), keep clean integer
            let snapped = snap_near_int(val);
            if let Some(i) = snapped.to_i64_exact() {
                Ok(RealValue::from_int(i))
            } else {
                Ok(RealValue::from_dec(val))
            }
        }
        "Abs" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            Ok(if a.dec.is_negative() { a.neg() } else { a })
        }
        "Int" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            Ok(int_trunc(a.dec))
        }
        "Intg" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            intg_floor(a.dec)
        }
        "Rnd" => {
            let a = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            Ok(RealValue::from_dec(rnd_value(a.dec, &state.setup)?))
        }
        "GCD" => {
            let (a, b) = require_2_args(state, arena, args, stack, in_calculus, bound_var)?;
            gcd_casio(a.dec, b.dec)
        }
        "LCM" => {
            let (a, b) = require_2_args(state, arena, args, stack, in_calculus, bound_var)?;
            lcm_casio(a.dec, b.dec)
        }
        "Pol" => {
            if in_calculus {
                return Err(CasioError::new(CasioErrorCode::SyntaxError));
            }
            let (x, y) = require_2_args(state, arena, args, stack, in_calculus, bound_var)?;
            let (r, th) = pol(x.dec, y.dec, state.setup.angle_unit)?;
            state.memory.set_var(VarSlot::X, StoredScalar::from_dec(r));
            state.memory.set_var(VarSlot::Y, StoredScalar::from_dec(th));
            Ok(RealValue::from_dec(r))
        }
        "Rec" => {
            if in_calculus {
                return Err(CasioError::new(CasioErrorCode::SyntaxError));
            }
            let (r, th) = require_2_args(state, arena, args, stack, in_calculus, bound_var)?;
            let (x, y) = rec(r.dec, th.dec, state.setup.angle_unit)?;
            state.memory.set_var(VarSlot::X, StoredScalar::from_dec(x));
            state.memory.set_var(VarSlot::Y, StoredScalar::from_dec(y));
            Ok(RealValue::from_dec(x))
        }
        "P" | "Q" | "R" => {
            let t = require_1_arg(state, arena, args, stack, in_calculus, bound_var)?;
            Ok(RealValue::from_dec(normal_area(name, t.dec)?))
        }
        "Ran#" => {
            let mut rng = SeedableRng::new(state.memory.rng_seed);
            let out = rng.ran_hash()?;
            state.memory.rng_seed = rng.seed();
            Ok(out)
        }
        "RanInt#" => {
            let (a, b) = require_2_args(state, arena, args, stack, in_calculus, bound_var)?;
            let mut rng = SeedableRng::new(state.memory.rng_seed);
            let out = rng.ran_int(a.dec, b.dec)?;
            state.memory.rng_seed = rng.seed();
            Ok(out)
        }
        _ => Err(CasioError::with_span(
            CasioErrorCode::SyntaxError,
            span.0,
            span.1,
        )),
    };
    stack.pop_command();
    result
}

fn require_1_arg(
    state: &mut MachineState,
    arena: &ExprArena,
    args: &[ExprId],
    stack: &mut StackTracker,
    in_calculus: bool,
    bound_var: Option<(VarSlot, Dec24)>,
) -> Result<RealValue, CasioError> {
    if args.len() != 1 {
        return Err(CasioError::new(CasioErrorCode::ArgumentError));
    }
    eval_node(state, arena, args[0], stack, in_calculus, bound_var)
}

fn require_2_args(
    state: &mut MachineState,
    arena: &ExprArena,
    args: &[ExprId],
    stack: &mut StackTracker,
    in_calculus: bool,
    bound_var: Option<(VarSlot, Dec24)>,
) -> Result<(RealValue, RealValue), CasioError> {
    if args.len() != 2 {
        return Err(CasioError::new(CasioErrorCode::ArgumentError));
    }
    let a = eval_node(state, arena, args[0], stack, in_calculus, bound_var)?;
    let b = eval_node(state, arena, args[1], stack, in_calculus, bound_var)?;
    Ok((a, b))
}

fn convert_angle_override(
    val: &RealValue,
    from: AngleUnit,
    to: AngleUnit,
) -> Result<RealValue, CasioError> {
    if from == to {
        return Ok(val.clone());
    }
    // Preserve exact PiMultiple -> Degree/Gradian conversion (e.g. `(π/2)r` in Degree = exact `90`)
    if from == AngleUnit::Radian
        && let Some(ExactValue::PiMultiple(r)) = &val.exact
    {
        let mult = match to {
            AngleUnit::Degree => 180,
            AngleUnit::Gradian => 200,
            AngleUnit::Radian => 1,
        };
        if let Some(exact_out) = r.mul(ExactRational::from_int(mult)) {
            return RealValue::from_rational(exact_out);
        }
    }
    let rad = transcendental::angle_to_rad(val.dec, from)?;
    let converted = transcendental::rad_to_angle(rad, to)?;
    Ok(RealValue::from_dec(converted))
}

fn snap_near_int(v: Dec24) -> Dec24 {
    if let Ok(rounded) = v.round_decimal_places(0)
        && let Ok(diff) = v.sub(rounded)
        && diff.abs() <= Dec24::from_raw_normalized(100_000_000_000_000_000_000_000, -40)
    {
        return rounded;
    }
    v
}

/// Sums, products and quotients of `°'"` values stay in that form; a function of one is a number.
/// Whether a node under `id` is `wanted`; `in_calls` looks at the arguments of functions too.
fn any_node(
    arena: &ExprArena,
    id: ExprId,
    in_calls: bool,
    wanted: &mut dyn FnMut(&ExprNode) -> bool,
) -> bool {
    let Some(node) = arena.get(id) else {
        return false;
    };
    wanted(node)
        || match node {
            ExprNode::Unary { operand, .. }
            | ExprNode::Postfix { operand, .. }
            | ExprNode::Conv { operand, .. } => any_node(arena, *operand, in_calls, wanted),
            ExprNode::Binary { lhs, rhs, .. } => {
                any_node(arena, *lhs, in_calls, wanted)
                    || any_node(arena, *rhs, in_calls, wanted)
            }
            // ∫(1⌟x²,1,5) is 0.8 (manual, p. 64)
            ExprNode::Call { name, args, .. }
                if in_calls && !matches!(name.as_str(), "integrate" | "diff") =>
            {
                args.iter().any(|arg| any_node(arena, *arg, in_calls, wanted))
            }
            _ => false,
        }
}

fn contains_forbidden_in_calculus(arena: &ExprArena, id: ExprId) -> bool {
    let Some(node) = arena.get(id) else {
        return false;
    };
    match node {
        ExprNode::Call { name, args, .. } => {
            if matches!(
                name.as_str(),
                "integrate" | "diff" | "sum" | "prod" | "Pol" | "Rec"
            ) {
                return true;
            }
            args.iter()
                .any(|&a| contains_forbidden_in_calculus(arena, a))
        }
        ExprNode::Binary {
            op: BinOp::DivRem, ..
        } => true,
        ExprNode::Binary { lhs, rhs, .. } => {
            contains_forbidden_in_calculus(arena, *lhs)
                || contains_forbidden_in_calculus(arena, *rhs)
        }
        ExprNode::Unary { operand, .. }
        | ExprNode::Postfix { operand, .. }
        | ExprNode::Conv { operand, .. } => contains_forbidden_in_calculus(arena, *operand),
        _ => false,
    }
}

fn contains_forbidden_in_solve(arena: &ExprArena, id: ExprId) -> bool {
    contains_forbidden_in_calculus(arena, id)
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

/// `a ÷R b`, `None` when it is calculated as `a ÷ b`.
fn quotient_and_remainder(a: &RealValue, b: &RealValue) -> Option<(i64, ExactRational)> {
    let fraction = |v: &RealValue| match v.exact.clone().or(RealValue::recover_rational(v.dec).exact) {
        Some(ExactValue::Rational(r)) => Some(r),
        _ => None,
    };
    div_rem(fraction(a)?, fraction(b)?)
}

/// The number in a memory, with the fraction or root that was stored.
pub(crate) fn stored_to_real(stored: &StoredScalar) -> RealValue {
    match stored.exact() {
        None => stored_dec_to_real(stored.re),
        exact => RealValue { dec: stored.re, exact },
    }
}

/// The memory that a node reads.
fn memory_read<'a>(state: &'a MachineState, node: &ExprNode) -> Option<&'a StoredScalar> {
    match node {
        ExprNode::Var { slot, .. } => Some(state.memory.get_var(*slot)),
        ExprNode::MemM { .. } => Some(&state.memory.independent_m),
        ExprNode::Ans { .. } => Some(&state.memory.ans),
        ExprNode::PreAns { .. } => Some(&state.memory.pre_ans),
        _ => None,
    }
}

/// Converts a stored `Dec24` memory scalar into a `RealValue` without string parsing.
/// Uses zero-allocation `ExactRational::from_int` fast path for exact integers.
fn stored_dec_to_real(dec: Dec24) -> RealValue {
    if let Some(n) = dec.to_i64_exact() {
        return RealValue {
            dec,
            exact: Some(ExactValue::Rational(ExactRational::from_int(i128::from(n)))),
        };
    }
    // A number that uses all 15 digits has most likely been cut off there, as 1/3 is
    let exact = (dec.round_sig_figs(14) == Ok(dec))
        .then(|| ExactRational::from_decimal_str(&dec.to_plain_string(15)))
        .flatten();
    RealValue {
        dec,
        exact: exact.map(ExactValue::Rational),
    }
}
