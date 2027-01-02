//! Exact trigonometric evaluation for all multiples of `15°` (`π/12 rad`) in `MathI/MathO`,
//! plus exact inverse trigonometric outputs for special values, grounded in
//! `casio-fx580vnx-kb/03-specs/modes/01-calculate.md`.

use crate::kernel::dec24::{CASIO_INTERNAL_DIGITS, Dec24};
use crate::kernel::domain_guard;
use crate::kernel::exact_rational::ExactRational;
use crate::kernel::exact_surd::{ExactSurd, ExactValue, RealValue};
use crate::kernel::transcendental;
use crate::types::{AngleUnit, CasioError, CasioErrorCode};

/// Detects whether `val` is an exact multiple of `15°` (in `Degree`, `Radian` as `k * π/12`,
/// or `Gradian` as `k * 50/3`), returning `k mod 24` in `0..24`.
fn detect_multiple_of_15_deg(val: &RealValue, unit: AngleUnit) -> Option<i64> {
    match unit {
        AngleUnit::Degree => {
            if let Some(ExactValue::Rational(r)) = &val.exact {
                // r / 15 must be an integer
                if r.den() == 1 && r.num() % 15 == 0 {
                    return Some((r.num() / 15).rem_euclid(24) as i64);
                }
            }
            if let Some(deg) = val.dec.to_i64_exact()
                && deg % 15 == 0
            {
                return Some((deg / 15).rem_euclid(24));
            }
            None
        }
        AngleUnit::Radian => {
            // A stored number can stand for a multiple of π that has lost its exact form (`sin(Ans)`)
            let stored = match &val.exact {
                Some(ExactValue::PiMultiple(_)) => None,
                _ if val.dec.round_sig_figs(CASIO_INTERNAL_DIGITS).ok()? != val.dec => None,
                _ => RealValue::recover_pi(val.dec).exact,
            };
            if let Some(ExactValue::PiMultiple(r)) = stored.as_ref().or(val.exact.as_ref()) {
                // r * π = k * (π / 12) => 12 * r must be integer
                let scaled = r.mul(ExactRational::from_int(12))?;
                if scaled.is_integer() {
                    return Some(scaled.num().rem_euclid(24) as i64);
                }
            }
            if val.dec.is_zero() {
                return Some(0);
            }
            None
        }
        AngleUnit::Gradian => {
            if let Some(ExactValue::Rational(r)) = &val.exact {
                // 15° = 50/3 grad => r * 3 / 50 must be integer
                let ratio = r.mul(ExactRational::new(3, 50)?)?;
                if ratio.is_integer() {
                    return Some(ratio.num().rem_euclid(24) as i64);
                }
            }
            if let Some(g) = val.dec.to_i64_exact()
                && g % 50 == 0
            {
                // 50 grad = 45° = 3 * 15°
                return Some(((g / 50) * 3).rem_euclid(24));
            }
            None
        }
    }
}

/// Exact `sin(k * 15°)` for `k in 0..24`.
fn exact_sin_15deg(k: i64) -> Option<RealValue> {
    let k = k.rem_euclid(24);
    let (sign, ref_k) = match k {
        0..=6 => (1, k),
        7..=12 => (1, 12 - k),
        13..=18 => (-1, k - 12),
        _ => (-1, 24 - k),
    };
    let base = match ref_k {
        0 => RealValue::ZERO,
        1 => RealValue::from_surd(ExactSurd::from_terms(&[(1, 6), (-1, 2)], 4)?).ok()?,
        2 => RealValue::from_rational(ExactRational::new(1, 2)?).ok()?,
        3 => RealValue::from_surd(ExactSurd::from_terms(&[(1, 2)], 2)?).ok()?,
        4 => RealValue::from_surd(ExactSurd::from_terms(&[(1, 3)], 2)?).ok()?,
        5 => RealValue::from_surd(ExactSurd::from_terms(&[(1, 6), (1, 2)], 4)?).ok()?,
        6 => RealValue::ONE,
        _ => return None,
    };
    Some(if sign < 0 { base.neg() } else { base })
}

/// Exact `cos(k * 15°) = sin((k + 6) * 15°)`.
fn exact_cos_15deg(k: i64) -> Option<RealValue> {
    exact_sin_15deg(k + 6)
}

/// Exact `tan(k * 15°)` for `k in 0..24` (`k = 6, 18 -> Math ERROR`).
fn exact_tan_15deg(k: i64) -> Result<Option<RealValue>, CasioError> {
    let k = k.rem_euclid(12); // tan has period 180° = 12 * 15°
    if k == 6 {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    let (sign, ref_k) = if k <= 5 { (1, k) } else { (-1, 12 - k) };
    let base = match ref_k {
        0 => Some(RealValue::ZERO),
        1 => ExactSurd::from_terms(&[(2, 1), (-1, 3)], 1)
            .and_then(|s| RealValue::from_surd(s).ok()),
        2 => ExactSurd::from_terms(&[(1, 3)], 3).and_then(|s| RealValue::from_surd(s).ok()),
        3 => Some(RealValue::ONE),
        4 => ExactSurd::from_terms(&[(1, 3)], 1).and_then(|s| RealValue::from_surd(s).ok()),
        5 => ExactSurd::from_terms(&[(2, 1), (1, 3)], 1)
            .and_then(|s| RealValue::from_surd(s).ok()),
        _ => None,
    };
    Ok(base.map(|v| if sign < 0 { v.neg() } else { v }))
}

pub fn sin_val(val: &RealValue, unit: AngleUnit) -> Result<RealValue, CasioError> {
    domain_guard::check_trig_domain(val.dec, unit)?;
    if let Some(k) = detect_multiple_of_15_deg(val, unit)
        && let Some(exact) = exact_sin_15deg(k)
    {
        return Ok(exact);
    }
    Ok(RealValue::from_dec(transcendental::sin(val.dec, unit)?))
}

pub fn cos_val(val: &RealValue, unit: AngleUnit) -> Result<RealValue, CasioError> {
    domain_guard::check_trig_domain(val.dec, unit)?;
    if let Some(k) = detect_multiple_of_15_deg(val, unit)
        && let Some(exact) = exact_cos_15deg(k)
    {
        return Ok(exact);
    }
    Ok(RealValue::from_dec(transcendental::cos(val.dec, unit)?))
}

pub fn tan_val(val: &RealValue, unit: AngleUnit) -> Result<RealValue, CasioError> {
    domain_guard::check_trig_domain(val.dec, unit)?;
    if let Some(k) = detect_multiple_of_15_deg(val, unit)
        && let Some(exact) = exact_tan_15deg(k)?
    {
        return Ok(exact);
    }
    Ok(RealValue::from_dec(transcendental::tan(val.dec, unit)?))
}

fn exact_angle_from_deg_multiple(deg: i64, unit: AngleUnit) -> Result<RealValue, CasioError> {
    match unit {
        AngleUnit::Degree => Ok(RealValue::from_int(deg)),
        AngleUnit::Radian => {
            if let Some(r) = ExactRational::new(i128::from(deg), 180) {
                RealValue::from_pi_multiple(r)
            } else {
                Ok(RealValue::from_dec(transcendental::angle_to_rad(
                    Dec24::from_i64(deg),
                    AngleUnit::Degree,
                )?))
            }
        }
        AngleUnit::Gradian => {
            if let Some(r) = ExactRational::new(i128::from(deg) * 10, 9) {
                RealValue::from_rational(r)
            } else {
                Ok(RealValue::from_dec(
                    Dec24::from_i64(deg).mul(Dec24::from_i64(10))?.div(Dec24::from_i64(9))?,
                ))
            }
        }
    }
}

/// Exact `sin⁻¹(x)` for special values `0, ±1/2, ±√2/2, ±√3/2, ±1`, falling back to `Dec24`.
pub fn asin_val(val: &RealValue, unit: AngleUnit) -> Result<RealValue, CasioError> {
    if val.dec.abs() > Dec24::ONE {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    let special_deg: Option<i64> = match &val.exact {
        Some(ExactValue::Rational(r)) => match (r.num(), r.den()) {
            (0, 1) => Some(0),
            (1, 2) => Some(30),
            (-1, 2) => Some(-30),
            (1, 1) => Some(90),
            (-1, 1) => Some(-90),
            _ => None,
        },
        Some(ExactValue::Surd(s)) if s.terms.len() == 1 && s.den == 2 => {
            match (s.terms[0].coeff, s.terms[0].radicand) {
                (1, 2) => Some(45),
                (-1, 2) => Some(-45),
                (1, 3) => Some(60),
                (-1, 3) => Some(-60),
                _ => None,
            }
        }
        _ => {
            if val.dec.is_zero() {
                Some(0)
            } else if val.dec == Dec24::HALF {
                Some(30)
            } else if val.dec == Dec24::HALF.neg() {
                Some(-30)
            } else if val.dec == Dec24::ONE {
                Some(90)
            } else if val.dec == Dec24::NEG_ONE {
                Some(-90)
            } else {
                None
            }
        }
    };
    if let Some(d) = special_deg {
        return exact_angle_from_deg_multiple(d, unit);
    }
    Ok(RealValue::from_dec(transcendental::asin(val.dec, unit)?))
}

/// Exact `cos⁻¹(x)` for special values `0, ±1/2, ±√2/2, ±√3/2, ±1`, falling back to `Dec24`.
pub fn acos_val(val: &RealValue, unit: AngleUnit) -> Result<RealValue, CasioError> {
    if val.dec.abs() > Dec24::ONE {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    let special_deg: Option<i64> = match &val.exact {
        Some(ExactValue::Rational(r)) => match (r.num(), r.den()) {
            (1, 1) => Some(0),
            (1, 2) => Some(60),
            (0, 1) => Some(90),
            (-1, 2) => Some(120),
            (-1, 1) => Some(180),
            _ => None,
        },
        Some(ExactValue::Surd(s)) if s.terms.len() == 1 && s.den == 2 => {
            match (s.terms[0].coeff, s.terms[0].radicand) {
                (1, 3) => Some(30),
                (1, 2) => Some(45),
                (-1, 2) => Some(135),
                (-1, 3) => Some(150),
                _ => None,
            }
        }
        _ => {
            if val.dec == Dec24::ONE {
                Some(0)
            } else if val.dec == Dec24::HALF {
                Some(60)
            } else if val.dec.is_zero() {
                Some(90)
            } else if val.dec == Dec24::HALF.neg() {
                Some(120)
            } else if val.dec == Dec24::NEG_ONE {
                Some(180)
            } else {
                None
            }
        }
    };
    if let Some(d) = special_deg {
        return exact_angle_from_deg_multiple(d, unit);
    }
    Ok(RealValue::from_dec(transcendental::acos(val.dec, unit)?))
}

/// Exact `tan⁻¹(x)` for special values `0, ±1, ±√3/3, ±√3`, falling back to `Dec24`.
pub fn atan_val(val: &RealValue, unit: AngleUnit) -> Result<RealValue, CasioError> {
    let special_deg: Option<i64> = match &val.exact {
        Some(ExactValue::Rational(r)) => match (r.num(), r.den()) {
            (0, 1) => Some(0),
            (1, 1) => Some(45),
            (-1, 1) => Some(-45),
            _ => None,
        },
        Some(ExactValue::Surd(s)) if s.terms.len() == 1 => {
            match (s.terms[0].coeff, s.terms[0].radicand, s.den) {
                (1, 3, 3) => Some(30),
                (-1, 3, 3) => Some(-30),
                (1, 3, 1) => Some(60),
                (-1, 3, 1) => Some(-60),
                _ => None,
            }
        }
        _ => {
            if val.dec.is_zero() {
                Some(0)
            } else if val.dec == Dec24::ONE {
                Some(45)
            } else if val.dec == Dec24::NEG_ONE {
                Some(-45)
            } else {
                None
            }
        }
    };
    if let Some(d) = special_deg {
        return exact_angle_from_deg_multiple(d, unit);
    }
    Ok(RealValue::from_dec(transcendental::atan(val.dec, unit)?))
}
