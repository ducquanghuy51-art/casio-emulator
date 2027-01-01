//! Mode C: `Ratio` evaluator (`A:B = X:D` and `A:B = C:X`) preserving exact `MathO`
//! rational/surd results and enforcing exact zero-denominator `Math ERROR` rules.

use crate::formatter::format_real;
use crate::kernel::dec24::Dec24;
use crate::kernel::exact_rational::ExactRational;
use crate::kernel::exact_surd::{ExactValue, RealValue};
use crate::state::{MachineState, StoredScalar};
use crate::types::{CasioError, CasioErrorCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RatioType {
    /// `A : B = X : D` => `X = (A * D) / B` (`B = 0 -> Math ERROR`).
    UnknownC,
    /// `A : B = C : X` => `X = (B * C) / A` (`A = 0 -> Math ERROR`; `B = 0 -> X = 0`).
    UnknownD,
}

impl RatioType {
    pub fn parse(s: &str) -> Option<Self> {
        let compact: String = s.chars().filter(|c| !c.is_whitespace()).collect();
        match compact.as_str() {
            "A:B=X:D" | "1" | "UnknownC" => Some(Self::UnknownC),
            "A:B=C:X" | "2" | "UnknownD" => Some(Self::UnknownD),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RatioOutput {
    pub value: RealValue,
    pub display: String,
    pub exact: Option<String>,
}

/// Solves a Casio fx-580VN X proportion, preserving exact fractions in `MathI/MathO` and updating `Ans`.
pub fn solve_ratio(
    state: &mut MachineState,
    ratio_type: RatioType,
    a_str: &str,
    b_str: &str,
    third_str: &str,
) -> Result<RatioOutput, CasioError> {
    let a = parse_real_value(a_str)?;
    let b = parse_real_value(b_str)?;
    let third = parse_real_value(third_str)?;

    let res = match ratio_type {
        RatioType::UnknownC => {
            // A : B = X : D => X = (A * D) / B
            if b.dec.is_zero() {
                return Err(CasioError::new(CasioErrorCode::MathError));
            }
            a.mul(&third)?.div(&b)?
        }
        RatioType::UnknownD => {
            // A : B = C : X => X = (B * C) / A
            if a.dec.is_zero() {
                return Err(CasioError::new(CasioErrorCode::MathError));
            }
            b.mul(&third)?.div(&a)?
        }
    };

    let dec15 = res.dec.check_casio_range()?.round_casio_15()?;
    let val = RealValue {
        dec: dec15,
        exact: res.exact,
    };

    state.memory.ans = StoredScalar::real(dec15.to_plain_string(15));

    let display = format_real(&val, &state.setup)?;
    let exact = if state.setup.input_output.is_math_output() && val.exact.is_some() {
        Some(display.clone())
    } else {
        None
    };

    Ok(RatioOutput {
        value: val,
        display,
        exact,
    })
}

fn parse_real_value(raw: &str) -> Result<RealValue, CasioError> {
    let trimmed = raw.trim();
    let dec = Dec24::parse_str(trimmed)?.check_casio_range()?;
    let exact = ExactRational::from_decimal_str(trimmed).map(ExactValue::Rational);
    Ok(RealValue { dec, exact })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::CalcMode;

    #[test]
    fn ratio_exact_and_zero_rules() {
        let mut st = MachineState::new();
        st.switch_mode(CalcMode::Ratio);

        let r1 = solve_ratio(&mut st, RatioType::UnknownC, "3", "5", "10").unwrap();
        assert_eq!(r1.display, "6");

        let r2 = solve_ratio(&mut st, RatioType::UnknownD, "3", "4", "5").unwrap();
        assert_eq!(r2.exact.as_deref(), Some("20/3"));

        assert_eq!(
            solve_ratio(&mut st, RatioType::UnknownC, "3", "0", "5")
                .unwrap_err()
                .code,
            CasioErrorCode::MathError
        );

        let r4 = solve_ratio(&mut st, RatioType::UnknownD, "3", "0", "6").unwrap();
        assert_eq!(r4.display, "0");
    }
}
