//! Mode 7: `Distribution` evaluator covering all 7 official Casio fx-580VN X probability distributions:
//! 1. `Normal PD`, 2. `Normal CD`, 3. `Inverse Normal` (Left tail, Acklam seed + Halley on `Dec24`),
//! 4. `Binomial PD`, 5. `Binomial CD`, 6. `Poisson PD`, 7. `Poisson CD` (List ≤ 45 & Variable).

use crate::float_text::sci16;
use crate::kernel::dec24::Dec24;
use crate::kernel::transcendental;
use crate::types::{CasioError, CasioErrorCode};

pub const MAX_DIST_LIST_LEN: usize = 45;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistType {
    NormalPd,
    NormalCd,
    InverseNormal,
    BinomialPd,
    BinomialCd,
    PoissonPd,
    PoissonCd,
}

impl DistType {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Normal PD" | "NormalPD" => Some(Self::NormalPd),
            "Normal CD" | "NormalCD" => Some(Self::NormalCd),
            "Inverse Normal" | "InvNormal" | "InverseNormal" => Some(Self::InverseNormal),
            "Binomial PD" | "BinomialPD" => Some(Self::BinomialPd),
            "Binomial CD" | "BinomialCD" => Some(Self::BinomialCd),
            "Poisson PD" | "PoissonPD" => Some(Self::PoissonPd),
            "Poisson CD" | "PoissonCD" => Some(Self::PoissonCd),
            _ => None,
        }
    }
}

/// Standard normal density `φ(z) = exp(-z^2/2) / sqrt(2π)` on `Dec24`.
pub fn std_normal_pdf(z: Dec24) -> Result<Dec24, CasioError> {
    let half = Dec24::from_i128_exp(5, -1)?;
    let arg = z.mul(z)?.mul(half)?.neg();
    // Avoid overflow in exp(-large): if arg < -230, pdf < 1e-99 -> flush to 0
    if arg < Dec24::from_i64(-230) {
        return Ok(Dec24::ZERO);
    }
    let two_pi = transcendental::PI.mul(Dec24::from_i64(2))?;
    let inv_norm = transcendental::sqrt(two_pi)?;
    transcendental::exp(arg)?.div(inv_norm)
}

/// Normal PD: `f(x; μ, σ)` (`σ <= 0 -> Math ERROR`).
pub fn normal_pd(x: Dec24, sigma: Dec24, mu: Dec24) -> Result<Dec24, CasioError> {
    if !sigma.is_positive() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    let z = x.sub(mu)?.div(sigma)?;
    let res = std_normal_pdf(z)?.div(sigma)?;
    res.round_casio_15()
}

/// High-precision `erf(t)` for `t >= 0` (`|t| <= 3.5`) via non-alternating positive series:
/// `erf(t) = (2/√π) * e^(-t^2) * Σ_{k=0..} (2^k t^(2k+1)) / (1·3·5···(2k+1))`.
fn erf_series_nonneg(t: Dec24) -> Result<Dec24, CasioError> {
    if t.is_zero() {
        return Ok(Dec24::ZERO);
    }
    let t2 = t.mul(t)?;
    let two_t2 = t2.mul(Dec24::from_i64(2))?;
    let mut term = t;
    let mut sum = term;
    let eps = Dec24::from_i128_exp(1, -23)?;
    for k in 1..=120i64 {
        term = term.mul(two_t2)?.div(Dec24::from_i64(2 * k + 1))?;
        sum = sum.add(term)?;
        if term.abs() <= sum.abs().mul(eps)? {
            break;
        }
    }
    let two_over_sqrt_pi = Dec24::from_i64(2).div(transcendental::sqrt(transcendental::PI)?)?;
    two_over_sqrt_pi.mul(transcendental::exp(t2.neg())?)?.mul(sum)
}

/// High-precision `erfc(t)` for `t > 0` via Lentz's continued fraction (for `t > 3.5`).
/// `erfc(t) = (e^(-t^2) / √π) * [1 / (t + (1/2)/(t + 1/(t + (3/2)/(t + ...))))]`.
fn erfc_cf_pos(t: Dec24) -> Result<Dec24, CasioError> {
    let t2 = t.mul(t)?;
    if t2 > Dec24::from_i64(230) {
        return Ok(Dec24::ZERO);
    }
    let tiny = Dec24::from_i128_exp(1, -30)?;
    let eps = Dec24::from_i128_exp(1, -23)?;
    let half = Dec24::from_i128_exp(5, -1)?;

    let mut f = t;
    let mut c = f;
    let mut d = Dec24::ZERO;

    for n in 1..=100i64 {
        let a_n = Dec24::from_i64(n).mul(half)?;
        d = t.add(a_n.mul(d)?)?;
        if d.abs() < tiny {
            d = tiny;
        }
        c = t.add(a_n.div(c)?)?;
        if c.abs() < tiny {
            c = tiny;
        }
        d = Dec24::ONE.div(d)?;
        let delta = c.mul(d)?;
        f = f.mul(delta)?;
        if delta.sub(Dec24::ONE)?.abs() <= eps {
            break;
        }
    }

    let inv_sqrt_pi = Dec24::ONE.div(transcendental::sqrt(transcendental::PI)?)?;
    transcendental::exp(t2.neg())?.mul(inv_sqrt_pi)?.div(f)
}

/// Accurate `erfc(t)` for `t >= 0` across the entire positive real line.
fn erfc_nonneg(t: Dec24) -> Result<Dec24, CasioError> {
    let cutoff = Dec24::from_i128_exp(35, -1)?; // 3.5
    if t <= cutoff {
        Dec24::ONE.sub(erf_series_nonneg(t)?)
    } else {
        erfc_cf_pos(t)
    }
}

/// Standard normal CDF `Φ(z)` to ~22 decimal digits everywhere (including tails).
pub fn std_normal_cdf(z: Dec24) -> Result<Dec24, CasioError> {
    let half = Dec24::from_i128_exp(5, -1)?;
    let sqrt2 = transcendental::sqrt(Dec24::from_i64(2))?;
    let t = z.abs().div(sqrt2)?;
    if z.is_negative() {
        half.mul(erfc_nonneg(t)?)
    } else {
        let cutoff = Dec24::from_i128_exp(35, -1)?;
        if t <= cutoff {
            half.mul(Dec24::ONE.add(erf_series_nonneg(t)?)?)
        } else {
            Dec24::ONE.sub(half.mul(erfc_cf_pos(t)?)?)
        }
    }
}

/// Normal CD: `P(Lower <= X <= Upper)` (`σ <= 0 -> Math ERROR`, `Lower >= Upper -> 0`).
pub fn normal_cd(
    lower: Dec24,
    upper: Dec24,
    sigma: Dec24,
    mu: Dec24,
) -> Result<Dec24, CasioError> {
    if !sigma.is_positive() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if lower >= upper {
        return Ok(Dec24::ZERO);
    }
    let z1 = lower.sub(mu)?.div(sigma)?;
    let z2 = upper.sub(mu)?.div(sigma)?;
    let half = Dec24::from_i128_exp(5, -1)?;
    let sqrt2 = transcendental::sqrt(Dec24::from_i64(2))?;

    let prob = if !z1.is_negative() && !z2.is_negative() {
        // Both >= 0: use erfc difference to preserve tail accuracy
        let e1 = erfc_nonneg(z1.div(sqrt2)?)?;
        let e2 = erfc_nonneg(z2.div(sqrt2)?)?;
        half.mul(e1.sub(e2)?)?
    } else if z1.is_negative() && z2.is_negative() {
        // Both < 0: symmetric via erfc(|z2|/√2) - erfc(|z1|/√2)
        let e1 = erfc_nonneg(z1.abs().div(sqrt2)?)?;
        let e2 = erfc_nonneg(z2.abs().div(sqrt2)?)?;
        half.mul(e2.sub(e1)?)?
    } else {
        // Opposite signs: z1 < 0 <= z2 -> 0.5 * (erf(|z1|/√2) + erf(z2/√2))
        let p1 = Dec24::ONE.sub(erfc_nonneg(z1.abs().div(sqrt2)?)?)?;
        let p2 = Dec24::ONE.sub(erfc_nonneg(z2.div(sqrt2)?)?)?;
        half.mul(p1.add(p2)?)?
    };

    prob.round_casio_15()
}

/// Acklam's rational approximation for `Φ⁻¹(p)` in `f64` (~1e-9 accuracy, used as initial seed).
fn acklam_inv_norm_f64(p: f64) -> f64 {
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239e0,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838e0,
        -2.549_732_539_343_734e0,
        4.374_664_141_464_968e0,
        2.938_163_982_698_783e0,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996e0,
        3.754_408_661_907_416e0,
    ];

    let p_low = 0.02425;
    let p_high = 1.0 - p_low;

    if p < p_low {
        let q = (-2.0 * p.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= p_high {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    }
}

/// Inverse Normal (Left tail `P(X <= x) = Area`), achieving 20+ decimal digits via
/// Acklam seed + Halley refinement on `Dec24`. The manual (p. 157) allows `0 <= Area <= 1`: at the
/// ends the calculator shows ∓9.99×10^99 (`33-dist-inverse-normal-area-0.png`, `Area = 1` by symmetry).
pub fn inverse_normal(area: Dec24, sigma: Dec24, mu: Dec24) -> Result<Dec24, CasioError> {
    if !sigma.is_positive() || area.is_negative() || area > Dec24::ONE {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if area.is_zero() || area == Dec24::ONE {
        return Dec24::from_i128_exp(if area.is_zero() { -999 } else { 999 }, 97);
    }
    let half = Dec24::from_i128_exp(5, -1)?;
    if area == half {
        return mu.round_casio_15();
    }

    // Solve on the lower tail `q = min(area, 1 - area)` for maximum precision near 1.0
    let upper_side = area > half;
    let q = if upper_side { Dec24::ONE.sub(area)? } else { area };

    let z_seed_f64 = acklam_inv_norm_f64(q.to_f64().clamp(1e-300, 0.5));
    let mut z = Dec24::parse_str(&sci16(z_seed_f64))?;
    let eps = Dec24::from_i128_exp(1, -21)?;

    for _ in 0..6 {
        let cdf = std_normal_cdf(z)?;
        let err = cdf.sub(q)?;
        if err.abs() <= q.mul(eps)? {
            break;
        }
        let pdf = std_normal_pdf(z)?;
        if pdf.is_zero() {
            break;
        }
        let u = err.div(pdf)?;
        // Halley's step: z_{n+1} = z_n - u / (1 + z * u / 2)
        let denom = Dec24::ONE.add(z.mul(u)?.mul(half)?)?;
        let step = u.div(denom)?;
        z = z.sub(step)?;
        if step.abs() <= z.abs().max(Dec24::ONE).mul(eps)? {
            break;
        }
    }

    if upper_side {
        z = z.neg();
    }
    mu.add(sigma.mul(z)?)?.round_casio_15()
}

/// Binomial PD: `P(X = x) = C(N, x) p^x (1-p)^(N-x)`.
pub fn binomial_pd(x: Dec24, n: Dec24, p: Dec24) -> Result<Dec24, CasioError> {
    let Some(n_i) = n.to_i64_exact() else {
        return Err(CasioError::new(CasioErrorCode::MathError));
    };
    let Some(x_i) = x.to_i64_exact() else {
        return Err(CasioError::new(CasioErrorCode::MathError));
    };
    if n_i < 1 || p.is_negative() || p > Dec24::ONE || x_i < 0 {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if x_i > n_i {
        return Ok(Dec24::ZERO);
    }
    if p.is_zero() {
        return Ok(if x_i == 0 { Dec24::ONE } else { Dec24::ZERO });
    }
    if p == Dec24::ONE {
        return Ok(if x_i == n_i { Dec24::ONE } else { Dec24::ZERO });
    }

    let q = Dec24::ONE.sub(p)?;
    let k = x_i.min(n_i - x_i);
    let mut prob = Dec24::ONE;
    let mut p_rem = x_i;
    let mut q_rem = n_i - x_i;

    // Interleave binomial ratio factors with p and (1-p) to prevent intermediate overflow/underflow
    for i in 1..=k {
        let num = Dec24::from_i64(n_i - k + i);
        let den = Dec24::from_i64(i);
        prob = prob.mul(num)?.div(den)?;
        while p_rem > 0 && prob > Dec24::ONE {
            prob = prob.mul(p)?;
            p_rem -= 1;
        }
        while q_rem > 0 && prob > Dec24::ONE {
            prob = prob.mul(q)?;
            q_rem -= 1;
        }
    }
    if p_rem > 0 {
        let p_pow = dec_pow_u64(p, p_rem as u64)?;
        prob = prob.mul(p_pow)?;
    }
    if q_rem > 0 {
        let q_pow = dec_pow_u64(q, q_rem as u64)?;
        prob = prob.mul(q_pow)?;
    }
    prob.round_casio_15()
}

/// Binomial CD: `P(X <= x)`.
pub fn binomial_cd(x: Dec24, n: Dec24, p: Dec24) -> Result<Dec24, CasioError> {
    let Some(n_i) = n.to_i64_exact() else {
        return Err(CasioError::new(CasioErrorCode::MathError));
    };
    let Some(x_i) = x.to_i64_exact() else {
        return Err(CasioError::new(CasioErrorCode::MathError));
    };
    if n_i < 1 || p.is_negative() || p > Dec24::ONE || x_i < 0 {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if x_i >= n_i {
        return Ok(Dec24::ONE);
    }
    if p.is_zero() {
        return Ok(Dec24::ONE);
    }
    if p == Dec24::ONE {
        return Ok(Dec24::ZERO);
    }
    if n_i > 100_000 {
        return Err(CasioError::new(CasioErrorCode::TimeOut));
    }

    let q = Dec24::ONE.sub(p)?;
    let ratio = p.div(q)?;
    let mut sum = Dec24::ZERO;
    let mut term = binomial_pd(Dec24::ZERO, n, p)?;
    for k in 0..=x_i {
        sum = sum.add(term)?;
        if k < x_i {
            term = term
                .mul(Dec24::from_i64(n_i - k))?
                .div(Dec24::from_i64(k + 1))?
                .mul(ratio)?;
        }
    }
    if sum > Dec24::ONE {
        sum = Dec24::ONE;
    }
    sum.round_casio_15()
}

/// Poisson PD: `P(X = x) = λ^x e^(-λ) / x!`.
pub fn poisson_pd(x: Dec24, lambda: Dec24) -> Result<Dec24, CasioError> {
    let Some(x_i) = x.to_i64_exact() else {
        return Err(CasioError::new(CasioErrorCode::MathError));
    };
    if !lambda.is_positive() || x_i < 0 {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if x_i == 0 {
        if lambda > Dec24::from_i64(230) {
            return Ok(Dec24::ZERO);
        }
        return transcendental::exp(lambda.neg())?.round_casio_15();
    }
    // Compute in log space for large x or lambda, direct loop for moderate x
    if x_i <= 1000 && lambda <= Dec24::from_i64(200) {
        let mut term = transcendental::exp(lambda.neg())?;
        for k in 1..=x_i {
            term = term.mul(lambda)?.div(Dec24::from_i64(k))?;
        }
        return term.round_casio_15();
    }
    // Log-space using Stirling + direct small factorial sum
    let mut ln_fact = Dec24::ZERO;
    if x_i <= 5000 {
        for k in 2..=x_i {
            ln_fact = ln_fact.add(transcendental::ln(Dec24::from_i64(k))?)?;
        }
    } else {
        let xd = Dec24::from_i64(x_i);
        let two_pi = transcendental::PI.mul(Dec24::from_i64(2))?;
        let half = Dec24::from_i128_exp(5, -1)?;
        ln_fact = xd
            .mul(transcendental::ln(xd)?)?
            .sub(xd)?
            .add(half.mul(transcendental::ln(two_pi.mul(xd)?)?)?)?
            .add(Dec24::ONE.div(Dec24::from_i64(12).mul(xd)?)?)?;
    }
    let log_p = Dec24::from_i64(x_i)
        .mul(transcendental::ln(lambda)?)?
        .sub(lambda)?
        .sub(ln_fact)?;
    if log_p < Dec24::from_i64(-230) {
        return Ok(Dec24::ZERO);
    }
    transcendental::exp(log_p)?.round_casio_15()
}

/// Poisson CD: `P(X <= x)`.
pub fn poisson_cd(x: Dec24, lambda: Dec24) -> Result<Dec24, CasioError> {
    let Some(x_i) = x.to_i64_exact() else {
        return Err(CasioError::new(CasioErrorCode::MathError));
    };
    if !lambda.is_positive() || x_i < 0 {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if x_i > 100_000 {
        return Err(CasioError::new(CasioErrorCode::TimeOut));
    }
    let mut sum = Dec24::ZERO;
    let mut term = poisson_pd(Dec24::ZERO, lambda)?;
    for k in 0..=x_i {
        sum = sum.add(term)?;
        if k < x_i {
            term = term.mul(lambda)?.div(Dec24::from_i64(k + 1))?;
        }
    }
    if sum > Dec24::ONE {
        sum = Dec24::ONE;
    }
    sum.round_casio_15()
}

fn dec_pow_u64(mut base: Dec24, mut exp: u64) -> Result<Dec24, CasioError> {
    let mut acc = Dec24::ONE;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = acc.mul(base)?;
        }
        exp >>= 1;
        if exp > 0 {
            base = base.mul(base)?;
        }
    }
    Ok(acc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_pd_cd_and_inverse_normal_precision() {
        let pd = normal_pd(Dec24::ZERO, Dec24::ONE, Dec24::ZERO).unwrap();
        assert!((pd.to_f64() - 0.3989422804014327).abs() < 1e-13);

        let cd = normal_cd(Dec24::from_i64(-1), Dec24::ONE, Dec24::ONE, Dec24::ZERO).unwrap();
        assert!((cd.to_f64() - 0.6826894921370859).abs() < 1e-13);

        let inv = inverse_normal(
            Dec24::parse_str("0.975").unwrap(),
            Dec24::ONE,
            Dec24::ZERO,
        )
        .unwrap();
        assert!((inv.to_f64() - 1.959963984540054).abs() < 1e-13);

        assert_eq!(
            inverse_normal(Dec24::ZERO, Dec24::ONE, Dec24::ZERO),
            Dec24::parse_str("-9.99E99")
        );
        assert_eq!(
            inverse_normal(Dec24::from_i64(2), Dec24::ONE, Dec24::ZERO)
                .unwrap_err()
                .code,
            CasioErrorCode::MathError
        );
    }
}
