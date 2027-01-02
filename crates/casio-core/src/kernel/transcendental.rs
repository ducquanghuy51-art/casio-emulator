//! Pure-decimal, 100% deterministic transcendental functions on `Dec24`.
//!
//! Zero OS `libm`/`f64` result dependency -> guarantees bit-for-bit identical results across
//! Linux, macOS, Windows, Android, iOS, and WebAssembly.

use crate::kernel::dec24::Dec24;
use crate::types::{AngleUnit, CasioError, CasioErrorCode};

/// High-precision 24-digit mathematical constants (rounded to 24 sig figs).
pub const PI: Dec24 = Dec24::from_raw_normalized(314_159_265_358_979_323_846_264, -23);
/// π as the calculator has it in its memory (manual, p. 53).
pub const STORED_PI: Dec24 = Dec24::from_raw_normalized(314_159_265_358_980_000_000_000, -23);
pub const TAU: Dec24 = Dec24::from_raw_normalized(628_318_530_717_958_647_692_529, -23);
pub const HALF_PI: Dec24 = Dec24::from_raw_normalized(157_079_632_679_489_661_923_132, -23);
pub const QUARTER_PI: Dec24 = Dec24::from_raw_normalized(785_398_163_397_448_309_615_661, -24);
/// Stored as 2.71828182845905: p. 53 of the manual prints ...904, but p. 66 (`e-Σ(1/x!)`) needs ...905.
pub const E: Dec24 = Dec24::from_raw_normalized(271_828_182_845_904_523_536_029, -23);
/// 𝑒 as the calculator stores it (manual, p. 53): 𝑒−2.7182818 is 2.845904×10⁻⁸.
pub const STORED_E: Dec24 = Dec24::from_raw_normalized(271_828_182_845_904_000_000_000, -23);
pub const LN2: Dec24 = Dec24::from_raw_normalized(693_147_180_559_945_309_417_232, -24);
pub const LN10: Dec24 = Dec24::from_raw_normalized(230_258_509_299_404_568_401_799, -23);
pub const SQRT2: Dec24 = Dec24::from_raw_normalized(141_421_356_237_309_504_880_169, -23);
pub const SQRT3: Dec24 = Dec24::from_raw_normalized(173_205_080_756_887_729_352_745, -23);
pub const SQRT6: Dec24 = Dec24::from_raw_normalized(244_948_974_278_317_809_819_728, -23);

// Cody-Waite split of π/2 for high-precision radian range reduction up to 5×10^7 π:
// HALF_PI_HI has 12 exact digits; HALF_PI_LO carries the remaining 24 digits.
const HALF_PI_HI: Dec24 = Dec24::from_raw_normalized(157_079_632_679_000_000_000_000, -23);
const HALF_PI_LO: Dec24 = Dec24::from_raw_normalized(489_661_923_132_169_163_975_144, -35);

const EXP_LIMIT: Dec24 = Dec24::from_raw_normalized(230_258_509_299_404_568_401_799, -21); // ~230.2585...
const DEG_180: Dec24 = Dec24::from_raw_normalized(180_000_000_000_000_000_000_000, -21);
const GRA_200: Dec24 = Dec24::from_raw_normalized(200_000_000_000_000_000_000_000, -21);

/// Fast zero-allocation conversion of a small positive `f64` seed (in `[0.5, 100.0)`) to `Dec24`.
#[inline]
fn seed_from_f64_small(v: f64) -> Dec24 {
    let scaled = (v * 1e15).round() as i128;
    Dec24::from_i128_exp(scaled, -15).unwrap_or(Dec24::ONE)
}

/// Bounded-domain internal `Dec24` helpers used exclusively inside range-reduced Taylor/Newton
/// kernels where `|exp| << 4000` and divisors are strictly bounded away from zero.
#[inline]
fn badd(a: Dec24, b: Dec24) -> Dec24 {
    a.add(b).unwrap_or(Dec24::ZERO)
}
#[inline]
fn bsub(a: Dec24, b: Dec24) -> Dec24 {
    a.sub(b).unwrap_or(Dec24::ZERO)
}
#[inline]
fn bmul(a: Dec24, b: Dec24) -> Dec24 {
    a.mul(b).unwrap_or(Dec24::ZERO)
}
#[inline]
fn bdiv(a: Dec24, b: Dec24) -> Dec24 {
    a.div(b).unwrap_or(Dec24::ZERO)
}

/// Square root on `Dec24` (`x < 0 -> Math ERROR`).
pub fn sqrt(x: Dec24) -> Result<Dec24, CasioError> {
    if x.is_negative() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if x.is_zero() {
        return Ok(Dec24::ZERO);
    }
    // Scale x = m * 10^(2k) with m in [1, 100) for clean seed and fast Newton convergence
    let se = x.sci_exp();
    let half_e = se.div_euclid(2);
    let rem_e = se - 2 * half_e; // 0 or 1
    let scaled = Dec24::from_raw_normalized(x.mantissa(), (rem_e - 23) as i16);

    // Compute fast approximate f64 directly from top 15 digits without allocating a String
    let top_f = (x.mantissa() / 100_000_000) as f64 * if rem_e == 1 { 1e-14 } else { 1e-15 };
    let mut y = seed_from_f64_small(top_f.sqrt());
    for _ in 0..3 {
        let q = bdiv(scaled, y);
        let next = bmul(badd(y, q), Dec24::HALF);
        if next == y {
            break;
        }
        y = next;
    }
    // Rescale by 10^half_e
    Dec24::from_i128_exp(y.mantissa(), (y.exp() as i32) + half_e)
}

/// Real cube root on `Dec24` (handles negative values: `cbrt(-27) = -3`).
pub fn cbrt(x: Dec24) -> Result<Dec24, CasioError> {
    if x.is_zero() {
        return Ok(Dec24::ZERO);
    }
    let neg = x.is_negative();
    let ax = x.abs();
    let se = ax.sci_exp();
    let third_e = se.div_euclid(3);
    let rem_e = se - 3 * third_e; // 0, 1, or 2
    let scaled = Dec24::from_raw_normalized(ax.mantissa(), (rem_e - 23) as i16);

    let scale_pow = match rem_e {
        0 => 1e-15,
        1 => 1e-14,
        _ => 1e-13,
    };
    let top_f = (ax.mantissa() / 100_000_000) as f64 * scale_pow;
    let mut y = seed_from_f64_small(top_f.cbrt());
    let three = Dec24::from_i64(3);
    for _ in 0..3 {
        let y2 = bmul(y, y);
        let num = badd(bmul(y, Dec24::TWO), bdiv(scaled, y2));
        let next = bdiv(num, three);
        if next == y {
            break;
        }
        y = next;
    }
    let res = Dec24::from_i128_exp(y.mantissa(), (y.exp() as i32) + third_e)?;
    Ok(if neg { res.neg() } else { res })
}

/// Exponential `e^x` on `Dec24`.
pub fn exp(x: Dec24) -> Result<Dec24, CasioError> {
    if x.is_zero() {
        return Ok(Dec24::ONE);
    }
    if x > EXP_LIMIT {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if x < EXP_LIMIT.neg() {
        return Ok(Dec24::ZERO);
    }
    // Range reduction: x = k * ln(2) + r, |r| <= ln(2)/2
    let k_dec = bdiv(x, LN2).round_decimal_places(0).unwrap_or(Dec24::ZERO);
    let k = k_dec.to_i64_exact().unwrap_or(0);
    let r = bsub(x, bmul(k_dec, LN2));

    // Further halve 4 times: u = r / 16 (|u| <= 0.022), Taylor converges in <= 12 terms
    let sixteen = Dec24::from_i64(16);
    let u = bdiv(r, sixteen);
    let mut sum = Dec24::ONE;
    let mut term = Dec24::ONE;
    for n in 1..=25i64 {
        term = bdiv(bmul(term, u), Dec24::from_i64(n));
        let next = badd(sum, term);
        if next == sum {
            break;
        }
        sum = next;
    }
    // Square 4 times to recover e^r
    for _ in 0..4 {
        sum = bmul(sum, sum);
    }
    // Multiply by 2^k
    let pow2 = Dec24::TWO.pow_i64(k)?;
    sum.mul(pow2)
}

/// Accurate `e^x - 1` avoiding catastrophic cancellation near `x = 0`.
pub fn expm1(x: Dec24) -> Result<Dec24, CasioError> {
    let thresh = Dec24::from_raw_normalized(100_000_000_000_000_000_000_000, -24); // 0.1
    if x.abs() <= thresh {
        let mut sum = Dec24::ZERO;
        let mut term = Dec24::ONE;
        for n in 1..=30i64 {
            term = bdiv(bmul(term, x), Dec24::from_i64(n));
            let next = badd(sum, term);
            if next == sum {
                break;
            }
            sum = next;
        }
        Ok(sum)
    } else {
        exp(x)?.sub(Dec24::ONE)
    }
}

/// Natural logarithm `ln(x)` on `Dec24` (`x <= 0 -> Math ERROR`).
pub fn ln(x: Dec24) -> Result<Dec24, CasioError> {
    if !x.is_positive() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if x == Dec24::ONE {
        return Ok(Dec24::ZERO);
    }
    if x == STORED_E {
        return Ok(Dec24::ONE);
    }
    // Write x = m * 10^e with m in [1, 10)
    let e = x.sci_exp();
    let mut m = Dec24::from_raw_normalized(x.mantissa(), -23);

    // Pull out powers of 2 so m lands near 1 (in [0.707, 1.414])
    let mut k2: i64 = 0;
    while m > SQRT2 {
        m = bmul(m, Dec24::HALF);
        k2 += 1;
    }

    // Apply one sqrt step to compress m further into [0.84, 1.19] -> |t| <= 0.087
    let u = sqrt(m)?;
    let t = bdiv(bsub(u, Dec24::ONE), badd(u, Dec24::ONE));
    let t2 = bmul(t, t);
    let mut sum = t;
    let mut term = t;
    for n in 1..=25i64 {
        term = bmul(term, t2);
        let add = bdiv(term, Dec24::from_i64(2 * n + 1));
        let next = badd(sum, add);
        if next == sum {
            break;
        }
        sum = next;
    }
    // ln(m) = 2 * ln(u) = 4 * sum
    let ln_m = bmul(sum, Dec24::from_i64(4));
    let ln_2k = bmul(LN2, Dec24::from_i64(k2));
    let ln_10e = bmul(LN10, Dec24::from_i64(i64::from(e)));
    Ok(badd(badd(ln_m, ln_2k), ln_10e))
}

/// Base-10 logarithm `log10(x)` (`x <= 0 -> Math ERROR`).
pub fn log10(x: Dec24) -> Result<Dec24, CasioError> {
    if !x.is_positive() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    // Exact integer powers of 10 shortcut (e.g. log10(1000) == 3 exactly!)
    if x.mantissa() == Dec24::ONE.mantissa() {
        return Ok(Dec24::from_i64(i64::from(x.sci_exp())));
    }
    Ok(bdiv(ln(x)?, LN10))
}

/// Base-10 exponential `10^x`.
pub fn pow10(x: Dec24) -> Result<Dec24, CasioError> {
    if let Some(k) = x.to_i64_exact() {
        if k >= 100 {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        if k < -99 {
            return Ok(Dec24::ZERO);
        }
        return Dec24::from_i128_exp(1, k as i32);
    }
    exp(x.mul(LN10)?)
}

/// Arbitrary-base logarithm `log_a(b)`.
pub fn log_base(base: Dec24, val: Dec24) -> Result<Dec24, CasioError> {
    if !base.is_positive() || base == Dec24::ONE || !val.is_positive() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    ln(val)?.div(ln(base)?)
}

/// Converts angle `x` from `unit` to radians (for general usage).
pub fn angle_to_rad(x: Dec24, unit: AngleUnit) -> Result<Dec24, CasioError> {
    match unit {
        AngleUnit::Radian => Ok(x),
        AngleUnit::Degree => x.mul(PI)?.div(DEG_180),
        AngleUnit::Gradian => x.mul(PI)?.div(GRA_200),
    }
}

/// Converts angle `rad` in radians to target `unit`.
pub fn rad_to_angle(rad: Dec24, unit: AngleUnit) -> Result<Dec24, CasioError> {
    match unit {
        AngleUnit::Radian => Ok(rad),
        AngleUnit::Degree => rad.mul(DEG_180)?.div(PI),
        AngleUnit::Gradian => rad.mul(GRA_200)?.div(PI),
    }
}

/// Computes `(sin(r), cos(r))` for reduced radian `|r| <= π/4`.
fn sin_cos_reduced_rad(r: Dec24) -> (Dec24, Dec24) {
    let r2 = bmul(r, r);
    // sin(r) = r - r^3/3! + r^5/5! - ...
    let mut sin_sum = r;
    let mut term = r;
    for k in 1..=20i64 {
        let denom = Dec24::from_i64((2 * k) * (2 * k + 1));
        term = bdiv(bmul(term, r2), denom).neg();
        let next = badd(sin_sum, term);
        if next == sin_sum {
            break;
        }
        sin_sum = next;
    }
    // cos(r) = 1 - r^2/2! + r^4/4! - ...
    let mut cos_sum = Dec24::ONE;
    let mut cterm = Dec24::ONE;
    for k in 1..=20i64 {
        let denom = Dec24::from_i64((2 * k - 1) * (2 * k));
        cterm = bdiv(bmul(cterm, r2), denom).neg();
        let next = badd(cos_sum, cterm);
        if next == cos_sum {
            break;
        }
        cos_sum = next;
    }
    (sin_sum, cos_sum)
}

/// Exact quadrant reduction for Degree/Gradian/Radian returning `(quadrant_mod_4, reduced_rad_in_[-π/4, π/4])`.
fn reduce_trig_angle(x: Dec24, unit: AngleUnit) -> Result<(i64, Dec24), CasioError> {
    match unit {
        AngleUnit::Degree => {
            let ninety = Dec24::from_i64(90);
            let q_dec = bdiv(x, ninety).round_decimal_places(0)?;
            let q = q_dec.to_i64_exact().unwrap_or(0);
            let rem_deg = bsub(x, bmul(q_dec, ninety));
            let rem_rad = bdiv(bmul(rem_deg, PI), DEG_180);
            Ok((q.rem_euclid(4), rem_rad))
        }
        AngleUnit::Gradian => {
            let hundred = Dec24::from_i64(100);
            let q_dec = bdiv(x, hundred).round_decimal_places(0)?;
            let q = q_dec.to_i64_exact().unwrap_or(0);
            let rem_gra = bsub(x, bmul(q_dec, hundred));
            let rem_rad = bdiv(bmul(rem_gra, PI), GRA_200);
            Ok((q.rem_euclid(4), rem_rad))
        }
        AngleUnit::Radian => {
            let q_dec = bdiv(x, HALF_PI).round_decimal_places(0)?;
            let q = q_dec.to_i64_exact().unwrap_or(0);
            // Two-part Cody-Waite subtraction for high accuracy at large radian arguments
            let r = bsub(bsub(x, bmul(q_dec, HALF_PI_HI)), bmul(q_dec, HALF_PI_LO));
            Ok((q.rem_euclid(4), r))
        }
    }
}

/// Computes `(sin(x), cos(x))` with exact zero values at quadrant boundaries.
pub fn sin_cos(x: Dec24, unit: AngleUnit) -> Result<(Dec24, Dec24), CasioError> {
    let (quad, r) = reduce_trig_angle(x, unit)?;
    let (s, c) = if r.is_zero() {
        (Dec24::ZERO, Dec24::ONE)
    } else {
        sin_cos_reduced_rad(r)
    };
    let pair = match quad {
        0 => (s, c),
        1 => (c, s.neg()),
        2 => (s.neg(), c.neg()),
        _ => (c.neg(), s),
    };
    Ok(pair)
}

pub fn sin(x: Dec24, unit: AngleUnit) -> Result<Dec24, CasioError> {
    Ok(sin_cos(x, unit)?.0)
}

pub fn cos(x: Dec24, unit: AngleUnit) -> Result<Dec24, CasioError> {
    Ok(sin_cos(x, unit)?.1)
}

pub fn tan(x: Dec24, unit: AngleUnit) -> Result<Dec24, CasioError> {
    let (s, c) = sin_cos(x, unit)?;
    if c.is_zero() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    s.div(c)
}

/// `atan(x)` returning radians in `(-π/2, π/2)` accurate to 24 digits.
pub fn atan_rad(x: Dec24) -> Result<Dec24, CasioError> {
    if x.is_zero() {
        return Ok(Dec24::ZERO);
    }
    let neg = x.is_negative();
    let mut ax = x.abs();

    let mut inverted = false;
    if ax > Dec24::ONE {
        ax = bdiv(Dec24::ONE, ax);
        inverted = true;
    }

    // Reduce further using tan(π/6) = 1/√3 if ax > 2 - √3 ≈ 0.267949...
    let two_minus_sqrt3 = bsub(Dec24::TWO, SQRT3);
    let mut shifted_pi6 = false;
    if ax > two_minus_sqrt3 {
        // atan(ax) = π/6 + atan((ax*√3 - 1) / (√3 + ax))
        let num = bsub(bmul(ax, SQRT3), Dec24::ONE);
        let den = badd(SQRT3, ax);
        ax = bdiv(num, den);
        shifted_pi6 = true;
    }

    // Now |ax| <= 0.268; Taylor series converges quickly
    let x2 = bmul(ax, ax);
    let mut sum = ax;
    let mut term = ax;
    for k in 1..=35i64 {
        term = bmul(term, x2).neg();
        let add = bdiv(term, Dec24::from_i64(2 * k + 1));
        let next = badd(sum, add);
        if next == sum {
            break;
        }
        sum = next;
    }

    if shifted_pi6 {
        let pi_over_6 = bdiv(PI, Dec24::from_i64(6));
        sum = badd(pi_over_6, sum);
    }
    if inverted {
        sum = bsub(HALF_PI, sum);
    }
    Ok(if neg { sum.neg() } else { sum })
}

pub fn atan(x: Dec24, unit: AngleUnit) -> Result<Dec24, CasioError> {
    rad_to_angle(atan_rad(x)?, unit)
}

pub fn atan2_rad(y: Dec24, x: Dec24) -> Result<Dec24, CasioError> {
    if x.is_zero() && y.is_zero() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if x.is_positive() {
        atan_rad(bdiv(y, x))
    } else if x.is_negative() {
        let base = atan_rad(bdiv(y, x))?;
        if y.is_negative() {
            Ok(bsub(base, PI))
        } else {
            Ok(badd(base, PI))
        }
    } else if y.is_positive() {
        Ok(HALF_PI)
    } else {
        Ok(HALF_PI.neg())
    }
}

pub fn asin_rad(x: Dec24) -> Result<Dec24, CasioError> {
    let ax = x.abs();
    if ax > Dec24::ONE {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if ax == Dec24::ONE {
        return Ok(if x.is_negative() { HALF_PI.neg() } else { HALF_PI });
    }
    let denom = sqrt(bsub(Dec24::ONE, bmul(x, x)))?;
    atan_rad(bdiv(x, denom))
}

pub fn asin(x: Dec24, unit: AngleUnit) -> Result<Dec24, CasioError> {
    rad_to_angle(asin_rad(x)?, unit)
}

pub fn acos_rad(x: Dec24) -> Result<Dec24, CasioError> {
    let a = asin_rad(x)?;
    Ok(bsub(HALF_PI, a))
}

pub fn acos(x: Dec24, unit: AngleUnit) -> Result<Dec24, CasioError> {
    rad_to_angle(acos_rad(x)?, unit)
}

pub fn sinh(x: Dec24) -> Result<Dec24, CasioError> {
    if x.abs() > EXP_LIMIT {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if x.is_zero() {
        return Ok(Dec24::ZERO);
    }
    let thresh = Dec24::from_raw_normalized(100_000_000_000_000_000_000_000, -24); // 0.1
    if x.abs() <= thresh {
        // Avoid cancellation near 0: (expm1(x) - expm1(-x)) / 2
        let a = expm1(x)?;
        let b = expm1(x.neg())?;
        return Ok(bmul(bsub(a, b), Dec24::HALF));
    }
    let ep = exp(x)?;
    let em = bdiv(Dec24::ONE, ep);
    Ok(bmul(bsub(ep, em), Dec24::HALF))
}

pub fn cosh(x: Dec24) -> Result<Dec24, CasioError> {
    if x.abs() > EXP_LIMIT {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if x.is_zero() {
        return Ok(Dec24::ONE);
    }
    let ep = exp(x.abs())?;
    let em = bdiv(Dec24::ONE, ep);
    Ok(bmul(badd(ep, em), Dec24::HALF))
}

pub fn tanh(x: Dec24) -> Result<Dec24, CasioError> {
    let twenty_five = Dec24::from_i64(25);
    if x >= twenty_five {
        return Ok(Dec24::ONE);
    }
    if x <= twenty_five.neg() {
        return Ok(Dec24::NEG_ONE);
    }
    let two_x = bmul(x, Dec24::TWO);
    let em1 = expm1(two_x)?;
    Ok(bdiv(em1, badd(em1, Dec24::TWO)))
}

pub fn asinh(x: Dec24) -> Result<Dec24, CasioError> {
    if x.is_zero() {
        return Ok(Dec24::ZERO);
    }
    let neg = x.is_negative();
    let ax = x.abs();
    // For huge |x| >= 1e50, x^2 would overflow 1e100 if unchecked, but Dec24 internal exp goes to ±4000!
    let inner = badd(ax, sqrt(badd(bmul(ax, ax), Dec24::ONE))?);
    let res = ln(inner)?;
    Ok(if neg { res.neg() } else { res })
}

pub fn acosh(x: Dec24) -> Result<Dec24, CasioError> {
    if x < Dec24::ONE {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if x == Dec24::ONE {
        return Ok(Dec24::ZERO);
    }
    let inner = badd(x, sqrt(bmul(bsub(x, Dec24::ONE), badd(x, Dec24::ONE)))?);
    ln(inner)
}

pub fn atanh(x: Dec24) -> Result<Dec24, CasioError> {
    if x.abs() >= Dec24::ONE {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if x.is_zero() {
        return Ok(Dec24::ZERO);
    }
    let ratio = bdiv(badd(Dec24::ONE, x), bsub(Dec24::ONE, x));
    Ok(bmul(ln(ratio)?, Dec24::HALF))
}
