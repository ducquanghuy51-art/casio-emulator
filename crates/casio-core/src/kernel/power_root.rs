//! Casio fx-580VN X exact power (`x^y`) and nth-root (`x√y`) rules.
//!
//! Key Casio-specific rules:
//! - `0^0 -> Math ERROR`, `0^(negative) -> Math ERROR`, `0^(positive) = 0`.
//! - Negative base `x < 0` is VALID in `Calculate` mode when `y` is an integer OR an exact
//!   reduced rational `m / (2k + 1)` with odd denominator (e.g. `(-8)^(1/3) = -2`, `(-8)^(2/3) = 4`).
//!   Even denominator (e.g. `(-4)^(1/2)`) or irrational exponent -> `Math ERROR`.
//! - `x√y` with `y < 0` is valid when `x = 2k + 1` or `x = (2k + 1) / m` (`m != 0`).

use crate::kernel::dec24::Dec24;
use crate::kernel::exact_rational::ExactRational;
use crate::kernel::exact_surd::{ExactValue, RealValue};
use crate::kernel::transcendental;
use crate::types::{CasioError, CasioErrorCode};

/// Computes `base^exp` in `Calculate` mode with full Casio negative-base & exact rules.
pub fn pow_real(base: &RealValue, exp: &RealValue) -> Result<RealValue, CasioError> {
    // 1. Handle base == 0
    if base.dec.is_zero() {
        if exp.dec.is_positive() {
            return Ok(RealValue::ZERO);
        }
        return Err(CasioError::new(CasioErrorCode::MathError));
    }

    // 2. Handle integer exponent directly (fastest & exact)
    if let Some(n) = exp.dec.to_i64_exact() {
        if n == 0 {
            return Ok(RealValue::ONE);
        }
        let dec = base.dec.pow_i64(n)?.check_casio_range()?;
        let exact = if let Ok(n32) = i32::try_from(n)
            && n32.abs() <= 20
        {
            match &base.exact {
                Some(ExactValue::Rational(r)) => r.pow_i32(n32)?.map(ExactValue::Rational),
                Some(ExactValue::Surd(s)) if n32 == 2 => {
                    s.mul(s).map(|sq| match sq.as_rational() {
                        Some(r) => ExactValue::Rational(r),
                        None => ExactValue::Surd(sq),
                    })
                }
                _ => None,
            }
        } else {
            None
        };
        return Ok(RealValue { dec, exact });
    }

    // 3. Handle exact rational exponent `m / q` (especially for negative bases or half-powers)
    let exact_exp = match exp.exact {
        Some(ExactValue::Rational(r)) => Some(r),
        // `2E−1`, `Ans`, or a mode that stores decimals only: a negative base needs the fraction
        // that the 15 stored digits stand for (manual, p. 208)
        _ if base.dec.is_negative() => ExactRational::nearest(exp.dec, 9_999, 15),
        _ => None,
    };
    if let Some(r) = exact_exp {
        let m = r.num();
        let q = r.den();

        // Square root shortcut `x^(1/2)` or `x^(-1/2)` for exact MathO preservation
        if q == 2 && m.abs() == 1 {
            let root = base.sqrt()?;
            return if m < 0 {
                RealValue::ONE.div(&root)
            } else {
                Ok(root)
            };
        }

        if base.dec.is_negative() {
            if q % 2 == 0 {
                return Err(CasioError::new(CasioErrorCode::MathError));
            }
            // q is odd: (-a)^(m/q) = ((-1)^m) * a^(m/q)
            let abs_base = base.dec.abs();
            let mag = positive_pow_dec(abs_base, exp.dec)?;
            let signed = if m.rem_euclid(2) == 1 { mag.neg() } else { mag };
            let exact = try_exact_rational_root_pow(base, m, q);
            return Ok(RealValue {
                dec: signed.check_casio_range()?,
                exact,
            });
        }

        let dec = positive_pow_dec(base.dec, exp.dec)?.check_casio_range()?;
        let exact = try_exact_rational_root_pow(base, m, q);
        return Ok(RealValue { dec, exact });
    }

    // 4. General non-rational decimal exponent
    if base.dec.is_negative() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    let dec = positive_pow_dec(base.dec, exp.dec)?.check_casio_range()?;
    Ok(RealValue::from_dec(dec))
}

/// Computes `degree√radicand` (`radicand^(1/degree)`).
pub fn nth_root(degree: &RealValue, radicand: &RealValue) -> Result<RealValue, CasioError> {
    if degree.dec.is_zero() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if radicand.dec.is_zero() {
        if degree.dec.is_positive() {
            return Ok(RealValue::ZERO);
        }
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    // Special fast path for cube root `3√y`
    if degree.dec == Dec24::from_i64(3) {
        let dec = transcendental::cbrt(radicand.dec)?.check_casio_range()?;
        let exact = try_exact_rational_root_pow(radicand, 1, 3);
        return Ok(RealValue { dec, exact });
    }
    // General `degree√y = y^(1/degree)`
    let inv_deg = RealValue::ONE.div(degree)?;
    pow_real(radicand, &inv_deg)
}

fn positive_pow_dec(base: Dec24, exp: Dec24) -> Result<Dec24, CasioError> {
    debug_assert!(base.is_positive());
    let lnb = transcendental::ln(base)?;
    let prod = exp.mul(lnb)?;
    transcendental::exp(prod)
}

/// Attempts exact `q`-th root of a small integer/rational (e.g., `(-8)^(2/3) = 4`, `27^(1/3) = 3`).
fn try_exact_rational_root_pow(base: &RealValue, m: i128, q: i128) -> Option<ExactValue> {
    let ExactValue::Rational(r) = base.exact.as_ref()? else {
        return None;
    };
    let q_u32 = u32::try_from(q).ok()?;
    if !(2..=12).contains(&q_u32) {
        return None;
    }
    let neg = r.num() < 0;
    if neg && q_u32.is_multiple_of(2) {
        return None;
    }
    let root_n = exact_u128_nth_root(r.num().unsigned_abs(), q_u32)?;
    let root_d = exact_u128_nth_root(r.den().unsigned_abs(), q_u32)?;
    let signed_root_n = if neg {
        -(i128::try_from(root_n).ok()?)
    } else {
        i128::try_from(root_n).ok()?
    };
    let root_r = ExactRational::new(signed_root_n, i128::try_from(root_d).ok()?)?;
    let m32 = i32::try_from(m).ok()?;
    if m32.abs() > 20 {
        return None;
    }
    root_r.pow_i32(m32).ok()?.map(ExactValue::Rational)
}

fn exact_u128_nth_root(v: u128, n: u32) -> Option<u128> {
    if v <= 1 {
        return Some(v);
    }
    // Binary search for integer root r such that r^n == v
    let mut lo: u128 = 1;
    let mut hi: u128 = 1u128 << (128u32.div_ceil(n).min(64));
    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        match mid.checked_pow(n) {
            Some(p) if p == v => return Some(mid),
            Some(p) if p < v => lo = mid + 1,
            _ => {
                if mid == 0 {
                    break;
                }
                hi = mid - 1;
            }
        }
    }
    None
}
