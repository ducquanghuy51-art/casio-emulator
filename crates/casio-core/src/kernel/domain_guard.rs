//! Centralized official Casio fx-580VN X function input-domain validator
//! matching `casio-fx580vnx-kb/03-specs/00-global-behavior/precision-and-rounding.md` Section 5.

use crate::kernel::dec24::Dec24;
use crate::types::{AngleUnit, CasioError, CasioErrorCode};

/// Official trig domain limits:
/// - Deg: |x| < 9 × 10^9
/// - Rad: |x| < 157079632.7 (5 × 10^7 π)
/// - Gra: |x| < 1 × 10^10
pub fn check_trig_domain(x: Dec24, unit: AngleUnit) -> Result<(), CasioError> {
    let ax = x.abs();
    let limit = match unit {
        AngleUnit::Degree => Dec24::from_i64(9_000_000_000),
        AngleUnit::Radian => Dec24::from_raw_normalized(157_079_632_700_000_000_000_000, -15),
        AngleUnit::Gradian => Dec24::from_i64(10_000_000_000),
    };
    if ax >= limit {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    Ok(())
}

/// Official `sinh` / `cosh` / `e^x` upper bound: `230.2585092`.
pub fn check_hyperbolic_domain(x: Dec24) -> Result<(), CasioError> {
    let limit = Dec24::from_raw_normalized(230_258_509_299_404_568_401_799, -21);
    if x.abs() > limit {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    Ok(())
}

/// Official `sinh⁻¹` / `cosh⁻¹` magnitude limit: `4.999999999 × 10^99`.
pub fn check_asinh_domain(x: Dec24) -> Result<(), CasioError> {
    let limit = Dec24::from_raw_normalized(499_999_999_999_999_999_999_999, 76);
    if x.abs() > limit {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    Ok(())
}

/// Official `x^2` domain: `|x| < 1 × 10^50`.
pub fn check_square_domain(x: Dec24) -> Result<(), CasioError> {
    if !x.is_zero() && x.sci_exp() >= 50 {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    Ok(())
}

/// Official `10^x` domain: `x <= 99.99999999` (actually `< 100`).
pub fn check_pow10_domain(x: Dec24) -> Result<(), CasioError> {
    if x >= Dec24::from_i64(100) {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    Ok(())
}

/// Official `x!` domain: integer `0 <= x <= 69`.
pub fn check_factorial_domain(x: Dec24) -> Result<u64, CasioError> {
    let Some(n) = x.to_i64_exact() else {
        return Err(CasioError::new(CasioErrorCode::MathError));
    };
    if !(0..=69).contains(&n) {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    Ok(n as u64)
}

/// Official `RanInt#(a, b)` domain: integers `a < b`, `|a|, |b| < 10^10`, `b - a < 10^10`.
pub fn check_ran_int_domain(a: Dec24, b: Dec24) -> Result<(i64, i64), CasioError> {
    let (Some(ai), Some(bi)) = (a.to_i64_exact(), b.to_i64_exact()) else {
        return Err(CasioError::new(CasioErrorCode::ArgumentError));
    };
    const LIMIT: i64 = 10_000_000_000;
    if ai >= bi || ai.abs() >= LIMIT || bi.abs() >= LIMIT || (bi - ai) >= LIMIT {
        return Err(CasioError::new(CasioErrorCode::ArgumentError));
    }
    Ok((ai, bi))
}

/// Official `GCD(a, b)` domain: integers `|a|, |b| < 10^10`.
pub fn check_gcd_domain(a: Dec24, b: Dec24) -> Result<(i64, i64), CasioError> {
    let (Some(ai), Some(bi)) = (a.to_i64_exact(), b.to_i64_exact()) else {
        return Err(CasioError::new(CasioErrorCode::MathError));
    };
    const LIMIT: i64 = 10_000_000_000;
    if ai.abs() >= LIMIT || bi.abs() >= LIMIT {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    Ok((ai, bi))
}

/// Official `LCM(a, b)` domain: integers `0 <= a, b < 10^10` (and result `< 10^10`).
pub fn check_lcm_domain(a: Dec24, b: Dec24) -> Result<(u64, u64), CasioError> {
    let (Some(ai), Some(bi)) = (a.to_i64_exact(), b.to_i64_exact()) else {
        return Err(CasioError::new(CasioErrorCode::MathError));
    };
    const LIMIT: i64 = 10_000_000_000;
    if !(0..LIMIT).contains(&ai) || !(0..LIMIT).contains(&bi) {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    Ok((ai as u64, bi as u64))
}

/// Official `°′″` conversion domain: `|x| <= 9999999°59′59″`.
pub fn check_dms_convert_domain(x: Dec24) -> Result<(), CasioError> {
    let max_val = Dec24::from_i64(10_000_000);
    if x.abs() >= max_val {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    Ok(())
}
