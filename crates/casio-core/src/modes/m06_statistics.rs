//! Mode 6: `Statistics` evaluator (1-Variable with Casio Moore-McCabe quartiles + 7 regression models,
//! `Freq On/Off`, strict row capacity `160/80` & `80/53` -> `Insufficient MEM`, `yHat`/`xHat`/`xHat1,2`).

use crate::kernel::dec24::Dec24;
use crate::kernel::power_root::pow_real;
use crate::kernel::exact_surd::RealValue;
use crate::kernel::transcendental;
use crate::types::{CasioError, CasioErrorCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatType {
    OneVar,
    Linear,      // y = a + bx
    Quadratic,   // y = a + bx + cx^2
    Logarithmic, // y = a + b ln(x)
    ExpE,        // y = a e^(bx)
    ExpAb,       // y = a b^x
    Power,       // y = a x^b
    Inverse,     // y = a + b/x
}

impl StatType {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "1-Variable" | "1-Var" | "OneVar" => Some(Self::OneVar),
            "Linear" | "y=a+bx" | "a+bx" => Some(Self::Linear),
            "Quadratic" | "y=a+bx+cx^2" | "a+bx+cx^2" => Some(Self::Quadratic),
            "Logarithmic" | "Log" | "y=a+b*ln(x)" | "a+bln(x)" => Some(Self::Logarithmic),
            "ExpE" | "eExponential" | "y=a*e^(bx)" | "ae^(bx)" => Some(Self::ExpE),
            "ExpAb" | "abExponential" | "y=a*b^x" | "ab^x" => Some(Self::ExpAb),
            "Power" | "y=a*x^b" | "ax^b" => Some(Self::Power),
            "Inverse" | "y=a+b/x" | "a+b/x" => Some(Self::Inverse),
            _ => None,
        }
    }

    pub const fn max_rows(self, freq_on: bool) -> usize {
        match (self, freq_on) {
            (Self::OneVar, false) => 160,
            (Self::OneVar, true) => 80,
            (_, false) => 80,
            (_, true) => 53,
        }
    }
}

#[derive(Debug, Clone)]
pub struct OneVarStats {
    pub n: Dec24,
    pub sum_x: Dec24,
    pub sum_x2: Dec24,
    pub mean_x: Dec24,
    pub sigma2_x: Dec24,
    pub sigma_x: Dec24,
    pub s2_x: Option<Dec24>,
    pub s_x: Option<Dec24>,
    pub min_x: Dec24,
    pub q1: Option<Dec24>,
    pub med: Option<Dec24>,
    pub q3: Option<Dec24>,
    pub max_x: Dec24,
}

#[derive(Debug, Clone)]
pub struct RegressionStats {
    pub stat_type: StatType,
    pub a: Dec24,
    pub b: Dec24,
    pub c: Option<Dec24>,
    pub r: Option<Dec24>,
    pub y_hat: Option<Dec24>,
    pub x_hat: Option<Dec24>,
    pub x_hat2: Option<Dec24>,
}

/// Computes 1-Variable statistics using two-pass centered variance and exact Casio Moore & McCabe quartiles.
pub fn compute_one_var(
    xs: &[Dec24],
    freqs: Option<&[Dec24]>,
    freq_on: bool,
) -> Result<OneVarStats, CasioError> {
    if xs.len() > StatType::OneVar.max_rows(freq_on) {
        return Err(CasioError::new(CasioErrorCode::InsufficientMem));
    }
    if xs.is_empty() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if let Some(fs) = freqs
        && fs.len() != xs.len()
    {
        return Err(CasioError::new(CasioErrorCode::ArgumentError));
    }

    let mut n = Dec24::ZERO;
    let mut sum_x = Dec24::ZERO;
    let mut sum_x2 = Dec24::ZERO;
    let mut min_x = xs[0];
    let mut max_x = xs[0];
    let mut all_int_freq = true;
    let mut total_int_n: u64 = 0;
    let mut weighted_pairs: Vec<(Dec24, u64)> = Vec::with_capacity(xs.len());

    for (idx, &x) in xs.iter().enumerate() {
        let f = match freqs {
            Some(fs) if freq_on => fs[idx],
            _ => Dec24::ONE,
        };
        if f.is_negative() {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        if f.is_zero() {
            continue;
        }
        if n.is_zero() || x < min_x {
            min_x = x;
        }
        if n.is_zero() || x > max_x {
            max_x = x;
        }
        n = n.add(f)?;
        sum_x = sum_x.add(x.mul(f)?)?;
        sum_x2 = sum_x2.add(x.mul(x)?.mul(f)?)?;

        if let Some(fi) = f.to_i64_exact()
            && fi > 0
        {
            total_int_n = total_int_n
                .checked_add(fi as u64)
                .ok_or_else(|| CasioError::new(CasioErrorCode::MathError))?;
            weighted_pairs.push((x, fi as u64));
        } else {
            all_int_freq = false;
        }
    }

    if n.is_zero() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }

    let mean_x = sum_x.div(n)?;
    let mut ssd = Dec24::ZERO;
    for (idx, &x) in xs.iter().enumerate() {
        let f = match freqs {
            Some(fs) if freq_on => fs[idx],
            _ => Dec24::ONE,
        };
        if f.is_zero() {
            continue;
        }
        let diff = x.sub(mean_x)?;
        ssd = ssd.add(diff.mul(diff)?.mul(f)?)?;
    }

    let sigma2_x = ssd.div(n)?;
    let sigma_x = transcendental::sqrt(sigma2_x)?;

    let (s2_x, s_x) = if n > Dec24::ONE {
        let s2 = ssd.div(n.sub(Dec24::ONE)?)?;
        let s = transcendental::sqrt(s2)?;
        (Some(s2.round_casio_15()?), Some(s.round_casio_15()?))
    } else {
        (None, None)
    };

    let (q1, med, q3) = if all_int_freq && total_int_n > 0 {
        weighted_pairs.sort_by_key(|a| a.0);
        let (q1_v, med_v, q3_v) = moore_mccabe_quartiles(&weighted_pairs, total_int_n)?;
        (
            Some(q1_v.round_casio_15()?),
            Some(med_v.round_casio_15()?),
            Some(q3_v.round_casio_15()?),
        )
    } else {
        (None, None, None)
    };

    Ok(OneVarStats {
        n: n.round_casio_15()?,
        sum_x: sum_x.round_casio_15()?,
        sum_x2: sum_x2.round_casio_15()?,
        mean_x: mean_x.round_casio_15()?,
        sigma2_x: sigma2_x.round_casio_15()?,
        sigma_x: sigma_x.round_casio_15()?,
        s2_x,
        s_x,
        min_x: min_x.round_casio_15()?,
        q1,
        med,
        q3,
        max_x: max_x.round_casio_15()?,
    })
}

/// `Σxy`, `Σx³`, `Σx²y`, `Σx⁴`. `freqs` is `None` when the frequency column is off.
pub fn cross_sums(
    xs: &[Dec24],
    ys: &[Dec24],
    freqs: Option<&[Dec24]>,
) -> Result<[Dec24; 4], CasioError> {
    let mut sums = [Dec24::ZERO; 4];
    for (i, (&x, &y)) in xs.iter().zip(ys).enumerate() {
        let f = freqs.map_or(Dec24::ONE, |fs| fs[i]);
        let x2 = x.mul(x)?;
        for (sum, term) in sums
            .iter_mut()
            .zip([x.mul(y)?, x2.mul(x)?, x2.mul(y)?, x2.mul(x2)?])
        {
            *sum = sum.add(term.mul(f)?)?;
        }
    }
    for sum in &mut sums {
        *sum = sum.round_casio_15()?;
    }
    Ok(sums)
}

/// Exact Casio fx-580VN X Moore & McCabe quartile calculation on sorted `(value, frequency)` pairs.
fn moore_mccabe_quartiles(
    sorted_pairs: &[(Dec24, u64)],
    total_n: u64,
) -> Result<(Dec24, Dec24, Dec24), CasioError> {
    if total_n == 1 {
        let v = order_stat(sorted_pairs, 1)?;
        return Ok((v, v, v));
    }
    let med = median_slice(sorted_pairs, 1, total_n)?;
    let half = total_n / 2;
    let q1 = median_slice(sorted_pairs, 1, half)?;
    let q3 = median_slice(sorted_pairs, total_n - half + 1, total_n)?;
    Ok((q1, med, q3))
}

/// 1-indexed order statistic `d[k]` from sorted `(value, freq)` pairs without expanding the array.
fn order_stat(sorted_pairs: &[(Dec24, u64)], k: u64) -> Result<Dec24, CasioError> {
    let mut acc: u64 = 0;
    for &(val, freq) in sorted_pairs {
        acc += freq;
        if k <= acc {
            return Ok(val);
        }
    }
    Err(CasioError::new(CasioErrorCode::MathError))
}

fn median_slice(sorted_pairs: &[(Dec24, u64)], lo: u64, hi: u64) -> Result<Dec24, CasioError> {
    let len = hi - lo + 1;
    if len % 2 == 1 {
        order_stat(sorted_pairs, lo + len / 2)
    } else {
        let a = order_stat(sorted_pairs, lo + len / 2 - 1)?;
        let b = order_stat(sorted_pairs, lo + len / 2)?;
        a.add(b)?.div(Dec24::from_i64(2))
    }
}

/// Computes any of the 7 2-variable regression models and optional `yHat` / `xHat` estimators.
pub fn compute_regression(
    stat_type: StatType,
    xs: &[Dec24],
    ys: &[Dec24],
    freqs: Option<&[Dec24]>,
    freq_on: bool,
    estimate_y_at: Option<Dec24>,
    estimate_x_at: Option<Dec24>,
) -> Result<RegressionStats, CasioError> {
    if stat_type == StatType::OneVar {
        return Err(CasioError::new(CasioErrorCode::ArgumentError));
    }
    if xs.len() != ys.len() {
        return Err(CasioError::new(CasioErrorCode::DimensionError));
    }
    if xs.len() > stat_type.max_rows(freq_on) {
        return Err(CasioError::new(CasioErrorCode::InsufficientMem));
    }
    if xs.is_empty() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    if let Some(fs) = freqs
        && fs.len() != xs.len()
    {
        return Err(CasioError::new(CasioErrorCode::ArgumentError));
    }

    if stat_type == StatType::Quadratic {
        return compute_quadratic_regression(xs, ys, freqs, freq_on, estimate_y_at, estimate_x_at);
    }

    // Transform `(x, y) -> (tx, ty)` for linear & linearized models
    let mut txs = Vec::with_capacity(xs.len());
    let mut tys = Vec::with_capacity(ys.len());
    let mut tfs = Vec::with_capacity(xs.len());

    for idx in 0..xs.len() {
        let f = match freqs {
            Some(fs) if freq_on => fs[idx],
            _ => Dec24::ONE,
        };
        if f.is_negative() {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        if f.is_zero() {
            continue;
        }
        let x = xs[idx];
        let y = ys[idx];
        let (tx, ty) = match stat_type {
            StatType::Linear => (x, y),
            StatType::Logarithmic => {
                if !x.is_positive() {
                    return Err(CasioError::new(CasioErrorCode::MathError));
                }
                (transcendental::ln(x)?, y)
            }
            StatType::ExpE | StatType::ExpAb => {
                if !y.is_positive() {
                    return Err(CasioError::new(CasioErrorCode::MathError));
                }
                (x, transcendental::ln(y)?)
            }
            StatType::Power => {
                if !x.is_positive() || !y.is_positive() {
                    return Err(CasioError::new(CasioErrorCode::MathError));
                }
                (transcendental::ln(x)?, transcendental::ln(y)?)
            }
            StatType::Inverse => {
                if x.is_zero() {
                    return Err(CasioError::new(CasioErrorCode::MathError));
                }
                (Dec24::ONE.div(x)?, y)
            }
            StatType::OneVar | StatType::Quadratic => {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
        };
        txs.push(tx);
        tys.push(ty);
        tfs.push(f);
    }

    let (cap_a, cap_b, r) = solve_linear_regression(&txs, &tys, &tfs)?;
    let (a, b) = match stat_type {
        StatType::Linear | StatType::Logarithmic | StatType::Inverse => (cap_a, cap_b),
        StatType::ExpE | StatType::Power => (transcendental::exp(cap_a)?, cap_b),
        StatType::ExpAb => (transcendental::exp(cap_a)?, transcendental::exp(cap_b)?),
        StatType::OneVar | StatType::Quadratic => {
            return Err(CasioError::new(CasioErrorCode::ArgumentError));
        }
    };

    let y_hat = match estimate_y_at {
        Some(x0) => {
            let yv = match stat_type {
                StatType::Linear => a.add(b.mul(x0)?)?,
                StatType::Logarithmic => a.add(b.mul(transcendental::ln(x0)?)?)?,
                StatType::ExpE => a.mul(transcendental::exp(b.mul(x0)?)?)?,
                StatType::ExpAb => {
                    a.mul(pow_real(&RealValue::from_dec(b), &RealValue::from_dec(x0))?.dec)?
                }
                StatType::Power => {
                    a.mul(pow_real(&RealValue::from_dec(x0), &RealValue::from_dec(b))?.dec)?
                }
                StatType::Inverse => a.add(b.div(x0)?)?,
                _ => return Err(CasioError::new(CasioErrorCode::ArgumentError)),
            };
            Some(yv.round_casio_15()?)
        }
        None => None,
    };

    let x_hat = match estimate_x_at {
        Some(y0) => {
            let xv = match stat_type {
                StatType::Linear => y0.sub(a)?.div(b)?,
                StatType::Logarithmic => transcendental::exp(y0.sub(a)?.div(b)?)?,
                StatType::ExpE => transcendental::ln(y0.div(a)?)?.div(b)?,
                StatType::ExpAb => {
                    transcendental::ln(y0.div(a)?)?.div(transcendental::ln(b)?)?
                }
                StatType::Power => {
                    let inv_b = Dec24::ONE.div(b)?;
                    pow_real(&RealValue::from_dec(y0.div(a)?), &RealValue::from_dec(inv_b))?.dec
                }
                StatType::Inverse => b.div(y0.sub(a)?)?,
                _ => return Err(CasioError::new(CasioErrorCode::ArgumentError)),
            };
            Some(xv.round_casio_15()?)
        }
        None => None,
    };

    Ok(RegressionStats {
        stat_type,
        a: a.round_casio_15()?,
        b: b.round_casio_15()?,
        c: None,
        r: Some(r.round_casio_15()?),
        y_hat,
        x_hat,
        x_hat2: None,
    })
}

fn solve_linear_regression(
    xs: &[Dec24],
    ys: &[Dec24],
    fs: &[Dec24],
) -> Result<(Dec24, Dec24, Dec24), CasioError> {
    let mut n = Dec24::ZERO;
    let mut sum_x = Dec24::ZERO;
    let mut sum_y = Dec24::ZERO;
    for i in 0..xs.len() {
        n = n.add(fs[i])?;
        sum_x = sum_x.add(xs[i].mul(fs[i])?)?;
        sum_y = sum_y.add(ys[i].mul(fs[i])?)?;
    }
    if n.is_zero() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    let mean_x = sum_x.div(n)?;
    let mean_y = sum_y.div(n)?;

    let mut sxx = Dec24::ZERO;
    let mut syy = Dec24::ZERO;
    let mut sxy = Dec24::ZERO;
    for i in 0..xs.len() {
        let dx = xs[i].sub(mean_x)?;
        let dy = ys[i].sub(mean_y)?;
        let f = fs[i];
        sxx = sxx.add(dx.mul(dx)?.mul(f)?)?;
        syy = syy.add(dy.mul(dy)?.mul(f)?)?;
        sxy = sxy.add(dx.mul(dy)?.mul(f)?)?;
    }
    if sxx.is_zero() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    let b = sxy.div(sxx)?;
    let a = mean_y.sub(b.mul(mean_x)?)?;
    let r = if syy.is_zero() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    } else {
        let mut rv = sxy.div(transcendental::sqrt(sxx.mul(syy)?)?)?;
        if rv > Dec24::ONE {
            rv = Dec24::ONE;
        } else if rv < Dec24::ONE.neg() {
            rv = Dec24::ONE.neg();
        }
        rv
    };
    Ok((a, b, r))
}

fn compute_quadratic_regression(
    xs: &[Dec24],
    ys: &[Dec24],
    freqs: Option<&[Dec24]>,
    freq_on: bool,
    estimate_y_at: Option<Dec24>,
    estimate_x_at: Option<Dec24>,
) -> Result<RegressionStats, CasioError> {
    let mut s0 = Dec24::ZERO;
    let mut s1 = Dec24::ZERO;
    let mut s2 = Dec24::ZERO;
    let mut s3 = Dec24::ZERO;
    let mut s4 = Dec24::ZERO;
    let mut sy0 = Dec24::ZERO;
    let mut sy1 = Dec24::ZERO;
    let mut sy2 = Dec24::ZERO;

    for idx in 0..xs.len() {
        let f = match freqs {
            Some(fs) if freq_on => fs[idx],
            _ => Dec24::ONE,
        };
        if f.is_negative() {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        if f.is_zero() {
            continue;
        }
        let x = xs[idx];
        let y = ys[idx];
        let x2 = x.mul(x)?;
        let x3 = x2.mul(x)?;
        let x4 = x2.mul(x2)?;

        s0 = s0.add(f)?;
        s1 = s1.add(x.mul(f)?)?;
        s2 = s2.add(x2.mul(f)?)?;
        s3 = s3.add(x3.mul(f)?)?;
        s4 = s4.add(x4.mul(f)?)?;
        sy0 = sy0.add(y.mul(f)?)?;
        sy1 = sy1.add(x.mul(y)?.mul(f)?)?;
        sy2 = sy2.add(x2.mul(y)?.mul(f)?)?;
    }

    // Solve 3x3 normal equations:
    // [ s0 s1 s2 | sy0 ]
    // [ s1 s2 s3 | sy1 ]
    // [ s2 s3 s4 | sy2 ]
    let mut aug = [
        [s0, s1, s2, sy0],
        [s1, s2, s3, sy1],
        [s2, s3, s4, sy2],
    ];
    let mut max_norm = Dec24::ZERO;
    for row in &aug {
        for &v in &row[..3] {
            if v.abs() > max_norm {
                max_norm = v.abs();
            }
        }
    }
    if max_norm.is_zero() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }
    let pivot_tol = max_norm.mul(Dec24::from_i128_exp(1, -20).unwrap_or(Dec24::ZERO))?;

    for col in 0..3 {
        let mut pivot_row = col;
        let mut best = aug[col][col].abs();
        for (r, row) in aug.iter().enumerate().skip(col + 1) {
            if row[col].abs() > best {
                best = row[col].abs();
                pivot_row = r;
            }
        }
        if best <= pivot_tol {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        if pivot_row != col {
            aug.swap(col, pivot_row);
        }
        let pivot = aug[col][col];
        for cell in &mut aug[col][col..4] {
            *cell = cell.div(pivot)?;
        }
        for r in 0..3 {
            if r == col {
                continue;
            }
            let factor = aug[r][col];
            if factor.is_zero() {
                continue;
            }
            aug[r][col] = Dec24::ZERO;
            for c in (col + 1)..4 {
                let sub = factor.mul(aug[col][c])?;
                aug[r][c] = aug[r][c].sub(sub)?;
            }
        }
    }

    let a = aug[0][3].round_casio_15()?;
    let b = aug[1][3].round_casio_15()?;
    let c = aug[2][3].round_casio_15()?;

    let y_hat = match estimate_y_at {
        Some(x0) => Some(
            a.add(b.mul(x0)?)?
                .add(c.mul(x0)?.mul(x0)?)?
                .round_casio_15()?,
        ),
        None => None,
    };

    let (x_hat, x_hat2) = match estimate_x_at {
        Some(y0) => {
            if c.is_zero() {
                if b.is_zero() {
                    return Err(CasioError::new(CasioErrorCode::MathError));
                }
                (Some(y0.sub(a)?.div(b)?.round_casio_15()?), None)
            } else {
                let disc = b
                    .mul(b)?
                    .sub(Dec24::from_i64(4).mul(c)?.mul(a.sub(y0)?)?)?;
                if disc.is_negative() {
                    return Err(CasioError::new(CasioErrorCode::MathError));
                }
                let sd = transcendental::sqrt(disc)?;
                let two_c = Dec24::from_i64(2).mul(c)?;
                let x1 = b.neg().add(sd)?.div(two_c)?.round_casio_15()?;
                let x2 = b.neg().sub(sd)?.div(two_c)?.round_casio_15()?;
                (Some(x1), Some(x2))
            }
        }
        None => (None, None),
    };

    Ok(RegressionStats {
        stat_type: StatType::Quadratic,
        a,
        b,
        c: Some(c),
        r: None,
        y_hat,
        x_hat,
        x_hat2,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moore_mccabe_quartiles_and_row_limit() {
        let xs: Vec<Dec24> = [4, 5, 6, 7, 7, 8, 9, 9, 10]
            .into_iter()
            .map(Dec24::from_i64)
            .collect();
        let st = compute_one_var(&xs, None, false).unwrap();
        assert_eq!(st.q1.unwrap().to_f64(), 5.5);
        assert_eq!(st.med.unwrap().to_f64(), 7.0);
        assert_eq!(st.q3.unwrap().to_f64(), 9.0);

        let too_many = vec![Dec24::ONE; 161];
        assert_eq!(
            compute_one_var(&too_many, None, false).unwrap_err().code,
            CasioErrorCode::InsufficientMem
        );
    }
}
