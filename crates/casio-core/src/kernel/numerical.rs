//! High-performance pure-decimal numerical analysis engine on `Dec24`:
//! - Adaptive Gauss-Kronrod G7-K15 quadrature (`∫`)
//! - Central-difference + stack-only `8×8` Richardson extrapolation (`d/dx`)
//! - Safeguarded damped Newton-Raphson + Secant/Bisection solver (`SOLVE`)

use crate::kernel::dec24::Dec24;
use crate::types::{CasioError, CasioErrorCode};

pub const DEFAULT_INT_TOL: Dec24 = Dec24::from_raw_normalized(100_000_000_000_000_000_000_000, -28); // 1e-5
pub const DEFAULT_DIFF_TOL: Dec24 =
    Dec24::from_raw_normalized(100_000_000_000_000_000_000_000, -33); // 1e-10
pub const MIN_CALC_TOL: Dec24 = Dec24::from_raw_normalized(100_000_000_000_000_000_000_000, -37); // 1e-14

// Official 15-point Gauss-Kronrod G7-K15 positive abscissae (symmetric about 0, 24-digit precision).
// Even indices (0, 2, 4, 6) are the 7 Gauss nodes (including x=0).
const GK15_X: [Dec24; 8] = [
    Dec24::ZERO,
    Dec24::from_raw_normalized(207_784_955_007_898_467_600_689, -24), // 0.207784955007898467600689
    Dec24::from_raw_normalized(405_845_151_377_397_166_906_606, -24), // 0.405845151377397166906606 (G)
    Dec24::from_raw_normalized(586_087_235_467_691_130_294_145, -24), // 0.586087235467691130294145
    Dec24::from_raw_normalized(741_531_185_599_394_439_863_865, -24), // 0.741531185599394439863865 (G)
    Dec24::from_raw_normalized(864_864_423_359_769_072_789_713, -24), // 0.864864423359769072789713
    Dec24::from_raw_normalized(949_107_912_342_758_524_526_190, -24), // 0.949107912342758524526190 (G)
    Dec24::from_raw_normalized(991_455_371_120_812_639_206_855, -24), // 0.991455371120812639206855
];

// Kronrod 15-point weights corresponding to GK15_X[0..8]
const GK15_WK: [Dec24; 8] = [
    Dec24::from_raw_normalized(209_482_141_084_727_828_012_999, -24), // 0.209482141084727828012999
    Dec24::from_raw_normalized(204_432_940_075_298_892_414_162, -24), // 0.204432940075298892414162
    Dec24::from_raw_normalized(190_350_578_064_785_409_913_256, -24), // 0.190350578064785409913256
    Dec24::from_raw_normalized(169_004_726_639_267_902_826_583, -24), // 0.169004726639267902826583
    Dec24::from_raw_normalized(140_653_259_715_525_918_745_190, -24), // 0.140653259715525918745190
    Dec24::from_raw_normalized(104_790_010_322_250_183_839_876, -24), // 0.104790010322250183839876
    Dec24::from_raw_normalized(630_920_926_299_785_532_907_007, -25), // 0.0630920926299785532907007
    Dec24::from_raw_normalized(229_353_220_105_292_249_637_320, -25), // 0.0229353220105292249637320
];

// Gauss 7-point weights corresponding to GK15_X[0], [2], [4], [6]
const GK15_WG: [Dec24; 4] = [
    Dec24::from_raw_normalized(417_959_183_673_469_387_755_102, -24), // 0.417959183673469387755102
    Dec24::from_raw_normalized(381_830_050_505_118_944_950_369, -24), // 0.381830050505118944950369
    Dec24::from_raw_normalized(279_705_391_489_276_667_901_468, -24), // 0.279705391489276667901468
    Dec24::from_raw_normalized(129_484_966_168_869_693_270_611, -24), // 0.129484966168869693270611
];

#[derive(Clone, Copy)]
struct SubInterval {
    a: Dec24,
    b: Dec24,
    val: Dec24,
    err: Dec24,
}

fn eval_gk15_panel<F>(
    f: &mut F,
    a: Dec24,
    b: Dec24,
    evals: &mut usize,
) -> Result<SubInterval, CasioError>
where
    F: FnMut(Dec24) -> Result<Dec24, CasioError>,
{
    let center = a.add(b)?.mul(Dec24::HALF)?;
    let half_len = b.sub(a)?.mul(Dec24::HALF)?;

    let f0 = f(center)?;
    *evals += 1;
    let mut kronrod = f0.mul(GK15_WK[0])?;
    let mut gauss = f0.mul(GK15_WG[0])?;

    for i in 1..8 {
        let dx = half_len.mul(GK15_X[i])?;
        let fp = f(center.add(dx)?)?;
        let fm = f(center.sub(dx)?)?;
        *evals += 2;
        let fsum = fp.add(fm)?;
        kronrod = kronrod.add(fsum.mul(GK15_WK[i])?)?;
        if i % 2 == 0 {
            gauss = gauss.add(fsum.mul(GK15_WG[i / 2])?)?;
        }
    }

    let val = kronrod.mul(half_len)?;
    let g_val = gauss.mul(half_len)?;
    let err = val.sub(g_val)?.abs();
    Ok(SubInterval { a, b, val, err })
}

/// Adaptive Gauss-Kronrod G7-K15 definite integral `∫_a^b f(x) dx`.
/// Enforces `tol >= 1e-14` (`Argument ERROR`) and `max_evals = 15_000` (`Time Out`).
pub fn integrate_gk15<F>(
    mut f: F,
    a: Dec24,
    b: Dec24,
    tol_opt: Option<Dec24>,
) -> Result<Dec24, CasioError>
where
    F: FnMut(Dec24) -> Result<Dec24, CasioError>,
{
    let tol = match tol_opt {
        Some(t) => {
            if !t.is_positive() || t < MIN_CALC_TOL {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            t
        }
        None => DEFAULT_INT_TOL,
    };

    if a == b {
        return Ok(Dec24::ZERO);
    }
    let flipped = a > b;
    let (lo, hi) = if flipped { (b, a) } else { (a, b) };

    // The calculator is far more exact than its tolerance of 1e-5: ∫√x from 0 to 1 is 0.6666666667.
    // So a converged integral is refined further, as long as that takes few evaluations.
    const REFINED_EVALS: usize = 3_000;
    let fine_tol = tol.mul(DEFAULT_INT_TOL)?.max(MIN_CALC_TOL);

    const MAX_EVALS: usize = 15_000;
    const MAX_PANELS: usize = 512;
    let mut evals = 0usize;

    let first = eval_gk15_panel(&mut f, lo, hi, &mut evals)?;
    let mut panels = Vec::with_capacity(32);
    panels.push(first);

    let mut total_val = first.val;
    let mut total_err = first.err;

    loop {
        let size = total_val.abs().max(Dec24::ONE);
        if total_err <= fine_tol.mul(size)? {
            break;
        }
        let converged = total_err <= tol.mul(size)?;
        if converged && (evals >= REFINED_EVALS || panels.len() >= MAX_PANELS) {
            break;
        }
        if evals >= MAX_EVALS || panels.len() >= MAX_PANELS {
            return Err(CasioError::new(CasioErrorCode::TimeOut));
        }

        // Find subinterval with largest error estimate
        let mut worst_idx = 0usize;
        for i in 1..panels.len() {
            if panels[i].err > panels[worst_idx].err {
                worst_idx = i;
            }
        }
        let worst = panels.swap_remove(worst_idx);
        let mid = worst.a.add(worst.b)?.mul(Dec24::HALF)?;
        if mid == worst.a || mid == worst.b {
            if converged {
                break;
            }
            return Err(CasioError::new(CasioErrorCode::TimeOut));
        }

        let left = eval_gk15_panel(&mut f, worst.a, mid, &mut evals)?;
        let right = eval_gk15_panel(&mut f, mid, worst.b, &mut evals)?;

        total_val = total_val.sub(worst.val)?.add(left.val)?.add(right.val)?;
        total_err = total_err.sub(worst.err)?.add(left.err)?.add(right.err)?;

        panels.push(left);
        panels.push(right);
    }

    let signed = if flipped { total_val.neg() } else { total_val };
    signed.round_casio_15()
}

/// Central-difference + stack-only `8×8` Richardson extrapolation for `d/dx(f(x))|_{x=a}`.
pub fn differentiate_richardson<F>(
    mut f: F,
    a: Dec24,
    tol_opt: Option<Dec24>,
) -> Result<Dec24, CasioError>
where
    F: FnMut(Dec24) -> Result<Dec24, CasioError>,
{
    let tol = match tol_opt {
        Some(t) => {
            if !t.is_positive() || t < MIN_CALC_TOL {
                return Err(CasioError::new(CasioErrorCode::ArgumentError));
            }
            t
        }
        None => DEFAULT_DIFF_TOL,
    };

    const LEVELS: usize = 8;
    let mut table = [[Dec24::ZERO; LEVELS]; LEVELS];
    let scale = a.abs().max(Dec24::ONE);
    let mut h = scale.mul(Dec24::from_raw_normalized(100_000_000_000_000_000_000_000, -26))?; // 1e-3 * scale

    let mut best = Dec24::ZERO;
    let mut best_err = Dec24::from_raw_normalized(999_999_999_999_999_999_999_999, 50);

    for i in 0..LEVELS {
        let fp = f(a.add(h)?)?;
        let fm = f(a.sub(h)?)?;
        let two_h = h.mul(Dec24::TWO)?;
        table[i][0] = fp.sub(fm)?.div(two_h)?;

        let mut pow4 = Dec24::from_i64(4);
        for j in 1..=i {
            // R(i, j) = (4^j * R(i, j-1) - R(i-1, j-1)) / (4^j - 1)
            let denom = pow4.sub(Dec24::ONE)?;
            let num = pow4.mul(table[i][j - 1])?.sub(table[i - 1][j - 1])?;
            table[i][j] = num.div(denom)?;

            let err = table[i][j].sub(table[i][j - 1])?.abs();
            if err < best_err {
                best_err = err;
                best = table[i][j];
            }
            let target = tol.mul(best.abs().max(Dec24::ONE))?;
            if best_err <= target {
                return best.round_casio_15();
            }
            pow4 = pow4.mul(Dec24::from_i64(4))?;
        }

        h = h.mul(Dec24::HALF)?;
    }

    let loose_target = tol.mul(Dec24::from_i64(100))?.mul(best.abs().max(Dec24::ONE))?;
    if best_err <= loose_target {
        best.round_casio_15()
    } else {
        Err(CasioError::new(CasioErrorCode::TimeOut))
    }
}

/// Result of Casio `SOLVE`: converged root and `L - R` residual.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolveResult {
    pub root: Dec24,
    pub residual: Dec24,
}

/// Safeguarded damped Newton-Raphson + Secant solver for `g(x) = LHS(x) - RHS(x) = 0`.
pub fn solve_root<F>(mut g: F, seed: Dec24) -> Result<SolveResult, CasioError>
where
    F: FnMut(Dec24) -> Result<Dec24, CasioError>,
{
    const MAX_ITERS: usize = 120;
    let conv_tol = Dec24::from_raw_normalized(100_000_000_000_000_000_000_000, -37); // 1e-14
    let step_tol = Dec24::from_raw_normalized(100_000_000_000_000_000_000_000, -37); // 1e-14
    let eps_h = Dec24::from_raw_normalized(100_000_000_000_000_000_000_000, -30); // 1e-7

    // Try primary seed first, then a couple of nearby perturbations if starting at a flat spot
    let seeds = [
        seed,
        seed.add(Dec24::ONE)?,
        seed.sub(Dec24::ONE)?,
        seed.add(Dec24::HALF)?,
    ];

    for start_x in seeds {
        let mut x = start_x;
        let Ok(mut fx) = g(x) else {
            continue;
        };
        if fx.abs() <= conv_tol {
            return Ok(SolveResult {
                root: x.round_casio_15()?,
                residual: Dec24::ZERO,
            });
        }

        let mut converged = false;
        for _ in 0..MAX_ITERS {
            let h = x.abs().max(Dec24::ONE).mul(eps_h)?;
            let deriv = match (g(x.add(h)?), g(x.sub(h)?)) {
                (Ok(fp), Ok(fm)) => fp.sub(fm)?.div(h.mul(Dec24::TWO)?)?,
                (Ok(fp), Err(_)) => fp.sub(fx)?.div(h)?,
                (Err(_), Ok(fm)) => fx.sub(fm)?.div(h)?,
                (Err(_), Err(_)) => break,
            };

            if deriv.abs() <= Dec24::from_raw_normalized(100_000_000_000_000_000_000_000, -41) {
                break;
            }

            let raw_step = fx.div(deriv)?;
            // Damped backtracking line search
            let mut alpha = Dec24::ONE;
            let mut accepted = false;
            for _ in 0..16 {
                let candidate = x.sub(raw_step.mul(alpha)?)?;
                if let Ok(fc) = g(candidate)
                    && (fc.abs() < fx.abs() || fc.abs() <= conv_tol)
                {
                    let dx = candidate.sub(x)?.abs();
                    x = candidate;
                    fx = fc;
                    accepted = true;
                    if fx.abs() <= conv_tol || dx <= step_tol.mul(x.abs().max(Dec24::ONE))? {
                        converged = true;
                    }
                    break;
                }
                alpha = alpha.mul(Dec24::HALF)?;
            }
            if converged || !accepted {
                break;
            }
        }

        let accept_tol = Dec24::from_raw_normalized(100_000_000_000_000_000_000_000, -32); // 1e-9
        if fx.abs() <= accept_tol {
            let root = x.round_casio_15()?;
            let raw_res = g(root).unwrap_or(fx);
            let zero_snap = Dec24::from_raw_normalized(100_000_000_000_000_000_000_000, -36); // 1e-13
            let residual = if raw_res.abs() <= zero_snap {
                Dec24::ZERO
            } else {
                raw_res.round_casio_15()?
            };
            return Ok(SolveResult { root, residual });
        }
    }

    Err(CasioError::new(CasioErrorCode::CannotSolve))
}
