//! Extended arithmetic, combinatorics, discrete math, sexagesimal (`°′″`), coordinates (`Pol`/`Rec`),
//! Casio `%` semantics, and SSOT-backed scientific constants & metric conversions.

use crate::kernel::dec24::Dec24;
use crate::kernel::domain_guard;
use crate::kernel::exact_rational::{ExactRational, gcd_u128};
use crate::kernel::exact_surd::RealValue;
use crate::kernel::transcendental;
use crate::ssot::{ConversionKind, find_constant, find_conversion};
use crate::types::{AngleUnit, CasioError, CasioErrorCode};

/// Exact factorial `n!` (`0 <= n <= 69`).
pub fn factorial(x: Dec24) -> Result<RealValue, CasioError> {
    let n = domain_guard::check_factorial_domain(x)?;
    if n <= 20 {
        let mut acc: i128 = 1;
        for k in 2..=n {
            acc *= i128::from(k);
        }
        return RealValue::from_rational(ExactRational::from_int(acc));
    }
    let mut acc = Dec24::ONE;
    for k in 2..=n {
        acc = acc.mul(Dec24::from_u64(k))?;
    }
    Ok(RealValue::from_dec(acc.check_casio_range()?))
}

/// Permutations `nPr = n! / (n - r)!` (`0 <= r <= n < 10^10`, result `< 10^100`).
pub fn npr(n_val: Dec24, r_val: Dec24) -> Result<RealValue, CasioError> {
    let (Some(n), Some(r)) = (n_val.to_i64_exact(), r_val.to_i64_exact()) else {
        return Err(CasioError::new(CasioErrorCode::MathError));
    };
    const LIMIT: i64 = 10_000_000_000;
    if r < 0 || n < 0 || r > n || n >= LIMIT {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    let mut acc = Dec24::ONE;
    let mut exact_i128: Option<i128> = Some(1);
    for k in 0..r {
        let factor = n - k;
        acc = acc.mul(Dec24::from_i64(factor))?.check_casio_range()?;
        exact_i128 = exact_i128.and_then(|v| v.checked_mul(i128::from(factor)));
    }
    if let Some(ex) = exact_i128
        && ex < 10_000_000_000
    {
        return RealValue::from_rational(ExactRational::from_int(ex));
    }
    Ok(RealValue::from_dec(acc))
}

/// Combinations `nCr = n! / (r! * (n - r)!)` (`0 <= r <= n < 10^10`).
pub fn ncr(n_val: Dec24, r_val: Dec24) -> Result<RealValue, CasioError> {
    let (Some(n), Some(r)) = (n_val.to_i64_exact(), r_val.to_i64_exact()) else {
        return Err(CasioError::new(CasioErrorCode::MathError));
    };
    const LIMIT: i64 = 10_000_000_000;
    if r < 0 || n < 0 || r > n || n >= LIMIT {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    let k = r.min(n - r);
    let mut acc = Dec24::ONE;
    let mut exact_u128: Option<u128> = Some(1);
    for i in 1..=k {
        let num = (n - k + i) as u128;
        let den = i as u128;
        acc = acc
            .mul(Dec24::from_i64(n - k + i))?
            .div(Dec24::from_i64(i))?;
        if let Some(prev) = exact_u128 {
            let g = gcd_u128(prev, den);
            let reduced_prev = prev / g;
            let reduced_den = den / g;
            exact_u128 = reduced_prev
                .checked_mul(num / reduced_den)
                .filter(|&v| v <= i128::MAX as u128);
        }
        // Check intermediate Casio overflow bound
        acc.check_casio_range()?;
    }
    if let Some(ex) = exact_u128
        && ex < 10_000_000_000
    {
        return RealValue::from_rational(ExactRational::from_int(ex as i128));
    }
    Ok(RealValue::from_dec(acc.round_casio_15()?))
}

/// Greatest common divisor `GCD(a, b)` (`|a|, |b| < 10^10`).
pub fn gcd_casio(a: Dec24, b: Dec24) -> Result<RealValue, CasioError> {
    let (ai, bi) = domain_guard::check_gcd_domain(a, b)?;
    let g = gcd_u128(ai.unsigned_abs() as u128, bi.unsigned_abs() as u128);
    RealValue::from_rational(ExactRational::from_int(g as i128))
}

/// Least common multiple `LCM(a, b)` (`0 <= a, b < 10^10`, result `< 10^10`).
pub fn lcm_casio(a: Dec24, b: Dec24) -> Result<RealValue, CasioError> {
    let (au, bu) = domain_guard::check_lcm_domain(a, b)?;
    if au == 0 || bu == 0 {
        return Ok(RealValue::ZERO);
    }
    let g = gcd_u128(u128::from(au), u128::from(bu));
    let l = (u128::from(au) / g) * u128::from(bu);
    if l >= 10_000_000_000 {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    RealValue::from_rational(ExactRational::from_int(l as i128))
}

/// Division with remainder `a ÷R b`: `(quotient, remainder)` with `a = q * b + r` and `0 <= r < b`.
/// `None` when it is an ordinary division (manual, p. 44): a value is too large, or the quotient is
/// not a positive integer. A remainder of 0 is shown: 6÷R2 is `3, R=0` on the calculator. So is a
/// decimal one, but numbers without end have none: 1÷R(3/7) is 7/3.
pub fn div_rem(a: ExactRational, b: ExactRational) -> Option<(i64, ExactRational)> {
    const LIMIT: i128 = 10_000_000_000;
    let fits = |v: ExactRational| v.num() > 0 && v.num() / v.den() < LIMIT && v.has_finite_decimals();
    if !fits(a) || !fits(b) {
        return None;
    }
    let ratio = a.div(b).ok()??;
    let quotient = ExactRational::from_int(ratio.num() / ratio.den());
    let remainder = a.sub(quotient.mul(b)?)?;
    let shown = remainder.to_dec24().ok()?;
    (fits(quotient) && shown.round_sig_figs(10).ok()? == shown)
        .then_some((quotient.num() as i64, remainder))
}

/// Prime factorization (`FACT`: `2 <= n <= 9_999_999_999`).
/// Fast 2-3-5 wheel factorization completes in microseconds for any 10-digit integer.
pub fn prime_factorize(n: u64) -> Result<Vec<(u64, u32)>, CasioError> {
    if !(2..=9_999_999_999).contains(&n) {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    let mut rem = n;
    let mut factors = Vec::new();

    for small in [2u64, 3, 5] {
        let mut count = 0u32;
        while rem.is_multiple_of(small) {
            rem /= small;
            count += 1;
        }
        if count > 0 {
            factors.push((small, count));
        }
    }

    // Wheel mod 30 increments for numbers coprime to 2, 3, 5
    const WHEEL: [u64; 8] = [4, 2, 4, 2, 4, 6, 2, 6];
    let mut d: u64 = 7;
    let mut w_idx = 0usize;
    while d * d <= rem {
        if rem.is_multiple_of(d) {
            let mut count = 0u32;
            while rem.is_multiple_of(d) {
                rem /= d;
                count += 1;
            }
            factors.push((d, count));
        }
        d += WHEEL[w_idx];
        w_idx = (w_idx + 1) & 7;
    }
    if rem > 1 {
        factors.push((rem, 1));
    }
    Ok(factors)
}

/// Formats prime factorization in Casio notation (`1014 -> "2×3×13^2"` or Unicode superscript `"2×3×13²"`).
pub fn format_prime_factors(factors: &[(u64, u32)], unicode_superscript: bool) -> String {
    let mut parts = Vec::with_capacity(factors.len());
    for &(p, e) in factors {
        if e == 1 {
            parts.push(p.to_string());
        } else if unicode_superscript {
            parts.push(format!("{p}{}", to_superscript(e)));
        } else {
            parts.push(format!("{p}^{e}"));
        }
    }
    parts.join("×")
}

fn to_superscript(n: u32) -> String {
    let mut out = String::new();
    for ch in n.to_string().chars() {
        let sup = match ch {
            '0' => '⁰',
            '1' => '¹',
            '2' => '²',
            '3' => '³',
            '4' => '⁴',
            '5' => '⁵',
            '6' => '⁶',
            '7' => '⁷',
            '8' => '⁸',
            '9' => '⁹',
            _ => ch,
        };
        out.push(sup);
    }
    out
}

/// Casio `Int(x)`: truncates fractional part toward zero (`Int(-3.7) = -3`).
pub fn int_trunc(x: Dec24) -> RealValue {
    let t = x.trunc();
    if let Some(i) = t.to_i64_exact() {
        RealValue::from_int(i)
    } else {
        RealValue::from_dec(t)
    }
}

/// Casio `Intg(x)`: greatest integer `<= x` (`Intg(-3.7) = -4`).
pub fn intg_floor(x: Dec24) -> Result<RealValue, CasioError> {
    let f = x.floor()?;
    if let Some(i) = f.to_i64_exact() {
        Ok(RealValue::from_int(i))
    } else {
        Ok(RealValue::from_dec(f))
    }
}

/// Sexagesimal `a°b′c″` to decimal (`a + sign(a) * (b/60 + c/3600)`).
pub fn dms_to_dec(deg: Dec24, min: Dec24, sec: Dec24) -> Result<RealValue, CasioError> {
    if min.is_negative() || sec.is_negative() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    let neg = deg.is_negative();
    let mag = deg
        .abs()
        .add(min.div(Dec24::from_i64(60))?)?
        .add(sec.div(Dec24::from_i64(3600))?)?;
    let res = if neg { mag.neg() } else { mag };
    Ok(RealValue::from_dec(res.check_casio_range()?))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DmsParts {
    pub negative: bool,
    pub degrees: u64,
    pub minutes: u8,
    pub seconds: String,
}

impl DmsParts {
    pub fn format_casio(&self) -> String {
        let sign = if self.negative { "-" } else { "" };
        format!("{sign}{}°{}'{}\"", self.degrees, self.minutes, self.seconds)
    }
}

/// Converts decimal degrees/hours to `°′″` (Casio rounds seconds to 2 decimal places).
pub fn dec_to_dms(x: Dec24) -> Result<DmsParts, CasioError> {
    domain_guard::check_dms_convert_domain(x)?;
    let negative = x.is_negative();
    let ax = x.abs();
    // Total seconds rounded to hundredths
    let total_sec_hundredths = ax
        .mul(Dec24::from_i64(360_000))?
        .round_decimal_places(0)?
        .to_i64_exact()
        .ok_or_else(|| CasioError::new(CasioErrorCode::MathError))? as u64;

    let deg = total_sec_hundredths / 360_000;
    let rem_after_deg = total_sec_hundredths % 360_000;
    let min = (rem_after_deg / 6_000) as u8;
    let sec_hundredths = rem_after_deg % 6_000;
    let sec_whole = sec_hundredths / 100;
    let sec_frac = sec_hundredths % 100;

    let seconds = if sec_frac == 0 {
        format!("{sec_whole}")
    } else if sec_frac.is_multiple_of(10) {
        format!("{sec_whole}.{}", sec_frac / 10)
    } else {
        format!("{sec_whole}.{sec_frac:02}")
    };

    Ok(DmsParts {
        negative,
        degrees: deg,
        minutes: min,
        seconds,
    })
}

/// Polar conversion `Pol(x, y) -> (r, θ)` with `θ in (-180°, 180°]` (or equivalent in Rad/Gra).
/// `(0, 0) -> Math ERROR`.
pub fn pol(x: Dec24, y: Dec24, unit: AngleUnit) -> Result<(Dec24, Dec24), CasioError> {
    if x.is_zero() && y.is_zero() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    let r = transcendental::sqrt(x.mul(x)?.add(y.mul(y)?)?)?.check_casio_range()?;
    let theta_rad = transcendental::atan2_rad(y, x)?;
    let theta = transcendental::rad_to_angle(theta_rad, unit)?;
    Ok((r, theta))
}

/// Rectangular conversion `Rec(r, θ) -> (x, y)` (`r < 0 -> Math ERROR`).
pub fn rec(r: Dec24, theta: Dec24, unit: AngleUnit) -> Result<(Dec24, Dec24), CasioError> {
    if r.is_negative() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    domain_guard::check_trig_domain(theta, unit)?;
    let (s, c) = transcendental::sin_cos(theta, unit)?;
    let x = r.mul(c)?.check_casio_range()?;
    let y = r.mul(s)?.check_casio_range()?;
    Ok((x, y))
}

/// Casio `%` unary operator: `B% = B / 100`.
pub fn percent_unary(val: &RealValue) -> Result<RealValue, CasioError> {
    val.div(&RealValue::from_int(100))
}

/// Casio `A + B%` = `A * (1 + B/100)` and `A - B%` = `A * (1 - B/100)`.
pub fn percent_add_sub(a: &RealValue, b: &RealValue, is_sub: bool) -> Result<RealValue, CasioError> {
    let frac = b.div(&RealValue::from_int(100))?;
    let factor = if is_sub {
        RealValue::ONE.sub(&frac)?
    } else {
        RealValue::ONE.add(&frac)?
    };
    a.mul(&factor)
}

/// Retrieves one of the 47 official CODATA 2014 scientific constants directly from SSOT.
pub fn scientific_constant_dec(symbol: &str) -> Result<Dec24, CasioError> {
    let spec = find_constant(symbol).ok_or_else(|| {
        CasioError::with_detail(
            CasioErrorCode::SyntaxError,
            format!("unknown constant '{symbol}'"),
        )
    })?;
    Dec24::parse_str(spec.value_str)
}

/// Applies one of the 40 official NIST SP 811 metric conversions directly from SSOT.
/// Preserves exact rational output when the SSOT entry carries `exact_rational` (e.g., `cm>in = 50/127`).
pub fn apply_metric_conversion(val: &RealValue, code: &str) -> Result<RealValue, CasioError> {
    let spec = find_conversion(code).ok_or_else(|| {
        CasioError::with_detail(
            CasioErrorCode::SyntaxError,
            format!("unknown conversion '{code}'"),
        )
    })?;
    match spec.kind {
        ConversionKind::Linear {
            factor_str,
            exact_rational,
        } => {
            if let Some((num, den)) = exact_rational
                && let Some(r) = ExactRational::new(i128::from(num), i128::from(den))
            {
                let factor_rv = RealValue::from_rational(r)?;
                return val.mul(&factor_rv);
            }
            let factor_dec = Dec24::parse_str(factor_str)?;
            if let Some(r) = ExactRational::from_decimal_str(factor_str)
                && val.exact.is_some()
            {
                let factor_rv = RealValue::from_rational(r)?;
                return val.mul(&factor_rv);
            }
            Ok(RealValue::from_dec(
                val.dec.mul(factor_dec)?.check_casio_range()?,
            ))
        }
        ConversionKind::Affine { .. } => {
            let thirty_two = RealValue::from_int(32);
            let nine = RealValue::from_int(9);
            let five = RealValue::from_int(5);
            match spec.code {
                "F>C" => val.sub(&thirty_two)?.mul(&five)?.div(&nine),
                "C>F" => val.mul(&nine)?.div(&five)?.add(&thirty_two),
                _ => Err(CasioError::new(CasioErrorCode::SyntaxError)),
            }
        }
    }
}
