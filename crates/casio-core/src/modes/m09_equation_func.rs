//! Mode 9: `Equation/Func` evaluator:
//! - `Simul Equation`: 2–4 linear unknowns (`x, y[, z[, t]]`) via stack-only Gauss-Jordan RREF
//!   returning `Unique`, `No Solution`, or `Infinite Sol`.
//! - `Polynomial`: degrees 2, 3, and 4 using exact closed-form (deg 2) and Aberth-Ehrlich on
//!   `ComplexVal` (`Dec24`, deg 3–4), obeying `SETUP → eqnComplexRoots`, plus parabola vertex
//!   (`Minimum`/`Maximum`) and cubic extrema (`localMax`/`localMin`).

use crate::float_text::sci16;
use crate::kernel::dec24::Dec24;
use crate::kernel::exact_surd::{ExactValue, RealValue};
use crate::kernel::transcendental;
use crate::modes::m02_complex::ComplexVal;
use crate::modes::sort_short;
use crate::types::{CasioError, CasioErrorCode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimulSolution {
    Unique(Vec<Dec24>),
    NoSolution,
    InfiniteSolutions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtremumKind {
    Minimum,
    Maximum,
}

impl ExtremumKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Minimum => "Minimum",
            Self::Maximum => "Maximum",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point2D {
    pub x: Dec24,
    pub y: Dec24,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuadExtremum {
    pub kind: ExtremumKind,
    pub x: Dec24,
    pub y: Dec24,
}

#[derive(Debug, Clone)]
pub struct PolySolution {
    /// In the order of the calculator, see `sort_roots_casio`.
    pub roots: Vec<ComplexVal>,
    pub quad_extremum: Option<QuadExtremum>,
    pub local_max: Option<Point2D>,
    pub local_min: Option<Point2D>,
}

/// Solves an `n × (n + 1)` linear system (`n ∈ {2, 3, 4}`) using stack-only Gauss-Jordan RREF.
pub fn solve_simul(unknowns: usize, matrix: &[Vec<Dec24>]) -> Result<SimulSolution, CasioError> {
    if !(2..=4).contains(&unknowns) || matrix.len() != unknowns {
        return Err(CasioError::new(CasioErrorCode::DimensionError));
    }
    let mut aug = [[Dec24::ZERO; 5]; 4];
    let mut max_norm = Dec24::ZERO;
    for (r, src_row) in matrix.iter().enumerate() {
        if src_row.len() != unknowns + 1 {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        for (c, &v) in src_row.iter().enumerate() {
            if v.abs() > max_norm {
                max_norm = v.abs();
            }
            aug[r][c] = v;
        }
    }

    if max_norm.is_zero() {
        return Ok(SimulSolution::InfiniteSolutions);
    }
    let tol = max_norm.mul(Dec24::from_i128_exp(1, -20)?)?;

    let mut pivot_row = 0usize;
    let mut pivot_cols = [usize::MAX; 4];

    for col in 0..unknowns {
        if pivot_row >= unknowns {
            break;
        }
        let mut best_r = pivot_row;
        let mut best_val = aug[pivot_row][col].abs();
        for (r, row) in aug.iter().enumerate().take(unknowns).skip(pivot_row + 1) {
            let cand = row[col].abs();
            if cand > best_val {
                best_val = cand;
                best_r = r;
            }
        }
        if best_val <= tol {
            continue;
        }
        if best_r != pivot_row {
            aug.swap(pivot_row, best_r);
        }
        let piv = aug[pivot_row][col];
        for cell in &mut aug[pivot_row][col..=unknowns] {
            *cell = cell.div(piv)?;
        }
        for r in 0..unknowns {
            if r == pivot_row {
                continue;
            }
            let factor = aug[r][col];
            if factor.abs() <= tol {
                aug[r][col] = Dec24::ZERO;
                continue;
            }
            aug[r][col] = Dec24::ZERO;
            for c in (col + 1)..=unknowns {
                let sub = factor.mul(aug[pivot_row][c])?;
                aug[r][c] = aug[r][c].sub(sub)?;
            }
        }
        pivot_cols[pivot_row] = col;
        pivot_row += 1;
    }

    let rank = pivot_row;

    // Check remaining zero rows for inconsistency (`0 = b` with `b != 0`)
    for row in aug.iter().take(unknowns).skip(rank) {
        if row[unknowns].abs() > tol {
            return Ok(SimulSolution::NoSolution);
        }
    }

    if rank < unknowns {
        return Ok(SimulSolution::InfiniteSolutions);
    }

    let mut sol = vec![Dec24::ZERO; unknowns];
    for r in 0..unknowns {
        let col = pivot_cols[r];
        if col < unknowns {
            let mut val = aug[r][unknowns].round_casio_15()?;
            if val.abs() <= tol {
                val = Dec24::ZERO;
            }
            sol[col] = val;
        }
    }
    Ok(SimulSolution::Unique(sol))
}

/// Solves a degree 2, 3, or 4 polynomial equation `coeffs[0]*x^n + ... + coeffs[n] = 0`,
/// computing roots (with `eqn_complex_roots` filtering) and quadratic/cubic extrema.
pub fn solve_polynomial(
    degree: usize,
    coeffs: &[Dec24],
    include_complex: bool,
) -> Result<PolySolution, CasioError> {
    if !(2..=4).contains(&degree) || coeffs.len() != degree + 1 {
        return Err(CasioError::new(CasioErrorCode::DimensionError));
    }
    if coeffs[0].is_zero() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }

    let all_roots = find_all_roots_with_multiplicity(coeffs)?;

    // Round & filter roots, deduplicating exact repeated roots (Casio shows `x=1` once for `(x-1)^2=0`)
    let mut cleaned: Vec<ComplexVal> = Vec::with_capacity(all_roots.len());
    let dedup_eps = Dec24::from_i128_exp(1, -11)?;

    for mut z in all_roots {
        z = z.round_casio_15()?;
        if !include_complex && !z.is_real() {
            continue;
        }
        let is_dup = cleaned.iter().any(|existing| {
            let scale = existing
                .re
                .abs()
                .max(existing.im.abs())
                .max(Dec24::ONE);
            let tol = scale.mul(dedup_eps).unwrap_or(Dec24::ZERO);
            existing.re.sub(z.re).is_ok_and(|d| d.abs() <= tol)
                && existing.im.sub(z.im).is_ok_and(|d| d.abs() <= tol)
        });
        if !is_dup {
            cleaned.push(z);
        }
    }

    sort_roots_casio(&mut cleaned, coeffs);

    // Extrema for degree 2 (vertex) and degree 3 (local max / local min)
    let (quad_extremum, local_max, local_min) = match degree {
        2 => {
            let (a, b) = (coeffs[0], coeffs[1]);
            let two_a = Dec24::from_i64(2).mul(a)?;
            let xv = b.neg().div(two_a)?.round_casio_15()?;
            let yv = eval_poly_real(coeffs, xv)?.round_casio_15()?;
            let kind = if a.is_positive() {
                ExtremumKind::Minimum
            } else {
                ExtremumKind::Maximum
            };
            (Some(QuadExtremum { kind, x: xv, y: yv }), None, None)
        }
        3 => {
            let (a, b, c) = (coeffs[0], coeffs[1], coeffs[2]);
            // P'(x) = 3a x^2 + 2b x + c = 0 -> Δ' = b^2 - 3ac
            let disc_p = b.mul(b)?.sub(Dec24::from_i64(3).mul(a)?.mul(c)?)?;
            if disc_p.is_positive() {
                let sd = transcendental::sqrt(disc_p)?;
                let three_a = Dec24::from_i64(3).mul(a)?;
                let x1 = b.neg().sub(sd)?.div(three_a)?.round_casio_15()?;
                let x2 = b.neg().add(sd)?.div(three_a)?.round_casio_15()?;
                let y1 = eval_poly_real(coeffs, x1)?.round_casio_15()?;
                let y2 = eval_poly_real(coeffs, x2)?.round_casio_15()?;
                // P''(x) = 6ax + 2b: < 0 => Local Max, > 0 => Local Min
                let d2_1 = Dec24::from_i64(6).mul(a)?.mul(x1)?.add(Dec24::from_i64(2).mul(b)?)?;
                let (lmax, lmin) = if d2_1.is_negative() {
                    (Point2D { x: x1, y: y1 }, Point2D { x: x2, y: y2 })
                } else {
                    (Point2D { x: x2, y: y2 }, Point2D { x: x1, y: y1 })
                };
                (None, Some(lmax), Some(lmin))
            } else {
                (None, None, None)
            }
        }
        _ => (None, None, None),
    };

    Ok(PolySolution {
        roots: cleaned,
        quad_extremum,
        local_max,
        local_min,
    })
}

/// Fractions and square roots that the solutions of a polynomial are written with.
#[derive(Debug, Clone, Default)]
pub struct ExactForms(Vec<RealValue>);

impl ExactForms {
    /// Roots and turning points of `coeffs[0]*x^n + ... + coeffs[n]`, given its real roots as
    /// decimals. Square roots are written out up to degree 3, as on the calculator: the quartic in
    /// the manual (p. 170) shows 0.6180339887, not (-1+√5)/2.
    pub fn new(coeffs: &[Dec24], real_roots: &[Dec24]) -> Self {
        let mut forms = Vec::new();
        let exact: Vec<RealValue> = coeffs
            .iter()
            .map(|c| RealValue::recover_rational(*c))
            .collect();
        if exact.iter().all(|c| c.exact.is_some()) {
            // Whatever overflows on the way has no exact form
            let _ = Self::collect(&exact, real_roots, &mut forms);
        }
        if coeffs.len() > 4 {
            forms.retain(|v| matches!(v.exact, Some(ExactValue::Rational(_))));
        }
        Self(forms)
    }

    fn collect(
        coeffs: &[RealValue],
        real_roots: &[Dec24],
        forms: &mut Vec<RealValue>,
    ) -> Result<(), CasioError> {
        let n = |v: i64| RealValue::from_int(v);
        // Turning points: -b/2a, (-b±√(b²-3ac))/3a
        let (a, b) = (&coeffs[0], &coeffs[1]);
        let turning = match coeffs {
            [_, _, _] => vec![b.neg().div(&n(2).mul(a)?)?],
            [_, _, c, _] => {
                let disc = b.mul(b)?.sub(&n(3).mul(a)?.mul(c)?)?;
                if disc.dec.is_negative() {
                    Vec::new()
                } else {
                    let (root, three_a) = (disc.sqrt()?, n(3).mul(a)?);
                    vec![
                        b.neg().sub(&root)?.div(&three_a)?,
                        b.neg().add(&root)?.div(&three_a)?,
                    ]
                }
            }
            _ => Vec::new(),
        };
        for x in turning {
            forms.push(horner(coeffs, &x)?.1);
            forms.push(x);
        }

        // Divide the rational roots out; a quadratic that is left has the others
        let mut rest = coeffs.to_vec();
        for root in real_roots {
            let root = RealValue::recover_rational(*root);
            while root.exact.is_some() && rest.len() > 1 {
                let (quotient, value) = horner(&rest, &root)?;
                if !matches!(value.exact, Some(ExactValue::Rational(r)) if r.is_zero()) {
                    break;
                }
                forms.push(root.clone());
                rest = quotient;
            }
        }
        if let [a, b, c] = &rest[..] {
            let disc = b.mul(b)?.sub(&n(4).mul(a)?.mul(c)?)?;
            let two_a = n(2).mul(a)?;
            if disc.dec.is_negative() {
                forms.push(b.neg().div(&two_a)?);
                forms.push(disc.neg().sqrt()?.div(&two_a)?);
                // Modulus of both roots, for the form r∠θ
                forms.push(c.div(a)?.sqrt()?);
            } else {
                forms.push(b.neg().add(&disc.sqrt()?)?.div(&two_a)?);
                forms.push(b.neg().sub(&disc.sqrt()?)?.div(&two_a)?);
            }
        }
        Ok(())
    }

    /// `value` with its exact form, if it has one. Imaginary parts are found in either sign.
    pub fn of(&self, value: Dec24) -> RealValue {
        let tolerance = Dec24::from_i128_exp(1, -11)
            .and_then(|t| t.mul(value.abs().max(Dec24::ONE)))
            .unwrap_or(Dec24::ZERO);
        let close = |v: &RealValue| v.dec.sub(value).is_ok_and(|d| d.abs() <= tolerance);
        self.0
            .iter()
            .find_map(|v| [v.clone(), v.neg()].into_iter().find(close))
            .unwrap_or_else(|| RealValue::from_dec(value))
    }
}

/// Quotient of a polynomial by `x - at`, and its value at `at`.
fn horner(coeffs: &[RealValue], at: &RealValue) -> Result<(Vec<RealValue>, RealValue), CasioError> {
    let mut acc = RealValue::ZERO;
    let mut quotient = Vec::with_capacity(coeffs.len());
    for c in coeffs {
        acc = acc.mul(at)?.add(c)?;
        quotient.push(acc.clone());
    }
    quotient.pop();
    Ok((quotient, acc))
}

/// Returns ALL `degree` roots (including multiplicities) in `ComplexVal` (`Dec24`).
/// Used by both `Mode 9: Equation` and `Mode A: Inequality`.
pub fn find_all_roots_with_multiplicity(coeffs: &[Dec24]) -> Result<Vec<ComplexVal>, CasioError> {
    if coeffs.len() < 2 || coeffs[0].is_zero() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }

    // Normalize to monic polynomial `p[0] = 1`
    let a0 = coeffs[0];
    let mut monic: Vec<Dec24> = Vec::with_capacity(coeffs.len());
    for &c in coeffs {
        monic.push(c.div(a0)?);
    }

    let mut roots: Vec<ComplexVal> = Vec::with_capacity(coeffs.len() - 1);

    // Factor out exact `x = 0` roots first
    while monic.len() > 1 && monic[monic.len() - 1].is_zero() {
        monic.pop();
        roots.push(ComplexVal::ZERO);
    }

    let rem_deg = monic.len() - 1;
    match rem_deg {
        0 => {}
        1 => {
            roots.push(ComplexVal::from_real(monic[1].neg()));
        }
        2 => {
            roots.extend(solve_monic_quadratic(monic[1], monic[2])?);
        }
        3 | 4 => {
            roots.extend(aberth_ehrlich_monic(&monic)?);
        }
        _ => return Err(CasioError::new(CasioErrorCode::DimensionError)),
    }

    Ok(roots)
}

/// Evaluates real polynomial `coeffs[0]*x^n + ... + coeffs[n]` via Horner's rule.
pub fn eval_poly_real(coeffs: &[Dec24], x: Dec24) -> Result<Dec24, CasioError> {
    let mut acc = Dec24::ZERO;
    for &c in coeffs {
        acc = acc.mul(x)?.add(c)?;
    }
    Ok(acc)
}

/// Evaluates the `k`-th derivative of a real polynomial at `x`.
pub fn eval_poly_deriv_real(coeffs: &[Dec24], order: usize, x: Dec24) -> Result<Dec24, CasioError> {
    let n = coeffs.len().saturating_sub(1);
    if order > n {
        return Ok(Dec24::ZERO);
    }
    let mut acc = Dec24::ZERO;
    for (idx, &c) in coeffs.iter().take(n + 1 - order).enumerate() {
        let power = n - idx;
        let mut factor: i64 = 1;
        for j in 0..order {
            factor *= (power - j) as i64;
        }
        let term_c = c.mul(Dec24::from_i64(factor))?;
        acc = acc.mul(x)?.add(term_c)?;
    }
    Ok(acc)
}

fn solve_monic_quadratic(b: Dec24, c: Dec24) -> Result<[ComplexVal; 2], CasioError> {
    let half = Dec24::from_i128_exp(5, -1)?;
    let neg_half_b = b.neg().mul(half)?;
    let disc = b.mul(b)?.sub(Dec24::from_i64(4).mul(c)?)?;
    let eps = Dec24::from_i128_exp(1, -21)?;
    let scale = b.mul(b)?.abs().max(c.abs()).max(Dec24::ONE);

    if disc.abs() <= scale.mul(eps)? {
        let r = ComplexVal::from_real(neg_half_b);
        return Ok([r, r]);
    }
    if disc.is_positive() {
        let sd = transcendental::sqrt(disc)?.mul(half)?;
        let r1 = neg_half_b.add(sd)?;
        let r2 = neg_half_b.sub(sd)?;
        Ok([ComplexVal::from_real(r1), ComplexVal::from_real(r2)])
    } else {
        let sd = transcendental::sqrt(disc.abs())?.mul(half)?;
        Ok([
            ComplexVal::new(neg_half_b, sd),
            ComplexVal::new(neg_half_b, sd.neg()),
        ])
    }
}

#[inline]
fn c_linf(z: ComplexVal) -> Dec24 {
    z.re.abs().max(z.im.abs())
}

fn dec24_from_f64_seed(v: f64) -> Dec24 {
    if !v.is_finite() || v == 0.0 {
        return Dec24::ZERO;
    }
    let exp10 = v.abs().log10().floor() as i32;
    let shift = 15 - exp10;
    if shift.abs() <= 200 {
        let scaled = (v * 10f64.powi(shift)).round();
        if scaled.is_finite()
            && scaled != 0.0
            && let Ok(d) = Dec24::from_i128_exp(scaled as i128, -shift)
        {
            return d;
        }
    }
    Dec24::parse_str(&sci16(v)).unwrap_or(Dec24::ZERO)
}

/// `(cos, sin)` of `2πk/n + 0.213456` for `n` = 3 and 4, where the iteration starts. As constants
/// they spare the WASM the argument reduction of `f64::sin`.
const START_POINTS: [[(f64, f64); 4]; 2] = [
    [
        (0.97730463798091, 0.21183872304421192),
        (-0.6721100346519983, 0.7404512822057165),
        (-0.3051946033289121, -0.952290005249928),
        (0.0, 0.0), // not used
    ],
    [
        (0.97730463798091, 0.21183872304421192),
        (-0.21183872304421195, 0.97730463798091),
        (-0.9773046379809102, -0.21183872304421167),
        (0.2118387230442116, -0.9773046379809102),
    ],
];

/// Fast IEEE-754 `f64` Aberth-Ehrlich warm-start (< 1 µs) producing 14–15 digit initial seeds.
fn aberth_warm_start_f64(monic: &[Dec24]) -> Option<[ComplexVal; 4]> {
    let n = monic.len() - 1;
    let mut c = [0.0f64; 5];
    let mut max_c = 0.0f64;
    for (i, &d) in monic.iter().enumerate() {
        let v = d.to_f64();
        if !v.is_finite() || v.abs() > 1e60 {
            return None;
        }
        c[i] = v;
        if i > 0 && v.abs() > max_c {
            max_c = v.abs();
        }
    }

    let center = -c[1] / (n as f64);
    let radius = 1.0 + max_c;
    let mut zr = [0.0f64; 4];
    let mut zi = [0.0f64; 4];
    for k in 0..n {
        let (cos, sin) = START_POINTS[n - 3][k];
        zr[k] = center + radius * cos;
        zi[k] = radius * sin;
    }

    for _ in 0..60 {
        let mut max_step = 0.0f64;
        for k in 0..n {
            let (xr, xi) = (zr[k], zi[k]);
            let mut pr = c[0];
            let mut pi = 0.0f64;
            let mut dpr = 0.0f64;
            let mut dpi = 0.0f64;
            for &coeff in c.iter().take(n + 1).skip(1) {
                let next_dpr = dpr * xr - dpi * xi + pr;
                let next_dpi = dpr * xi + dpi * xr + pi;
                dpr = next_dpr;
                dpi = next_dpi;
                let next_pr = pr * xr - pi * xi + coeff;
                let next_pi = pr * xi + pi * xr;
                pr = next_pr;
                pi = next_pi;
            }
            let dp_norm2 = dpr * dpr + dpi * dpi;
            if pr.abs().max(pi.abs()) <= 1e-15 * (1.0 + xr.abs().max(xi.abs())) {
                continue;
            }
            if dp_norm2 <= 1e-30 {
                zr[k] += 1e-7;
                zi[k] += 1.3e-7;
                max_step = 1.0;
                continue;
            }
            let wr = (pr * dpr + pi * dpi) / dp_norm2;
            let wi = (pi * dpr - pr * dpi) / dp_norm2;

            let mut sr = 0.0f64;
            let mut si = 0.0f64;
            for j in 0..n {
                if j == k {
                    continue;
                }
                let dr = xr - zr[j];
                let di = xi - zi[j];
                let d2 = dr * dr + di * di;
                if d2 > 1e-30 {
                    sr += dr / d2;
                    si -= di / d2;
                }
            }
            let den_r = 1.0 - (wr * sr - wi * si);
            let den_i = -(wr * si + wi * sr);
            let den2 = den_r * den_r + den_i * den_i;
            let (step_r, step_i) = if den2 > 1e-30 {
                (
                    (wr * den_r + wi * den_i) / den2,
                    (wi * den_r - wr * den_i) / den2,
                )
            } else {
                (wr, wi)
            };
            zr[k] -= step_r;
            zi[k] -= step_i;
            let sm = step_r.abs().max(step_i.abs());
            if sm > max_step {
                max_step = sm;
            }
        }
        if max_step <= 1e-14 {
            break;
        }
    }

    let mut out = [ComplexVal::ZERO; 4];
    for k in 0..n {
        if !zr[k].is_finite() || !zi[k].is_finite() {
            return None;
        }
        let im = if zi[k].abs() <= 1e-12 * zr[k].abs().max(1.0) {
            Dec24::ZERO
        } else {
            dec24_from_f64_seed(zi[k])
        };
        out[k] = ComplexVal::new(dec24_from_f64_seed(zr[k]), im);
    }
    Some(out)
}

/// Aberth-Ehrlich simultaneous root finder on `ComplexVal` (`Dec24`) for monic degree 3 & 4 polynomials.
/// Uses an `f64` warm-start followed by high-precision `Dec24` Aberth-Ehrlich polishing (`< 40 µs`).
fn aberth_ehrlich_monic(monic: &[Dec24]) -> Result<Vec<ComplexVal>, CasioError> {
    let n = monic.len() - 1;
    let mut z = if let Some(seeded) = aberth_warm_start_f64(monic) {
        seeded
    } else {
        let center = monic[1].neg().div(Dec24::from_i64(n as i64))?;
        let mut max_c = Dec24::ZERO;
        for &c in &monic[1..] {
            if c.abs() > max_c {
                max_c = c.abs();
            }
        }
        let radius = Dec24::ONE.add(max_c)?;
        let mut init = [ComplexVal::ZERO; 4];
        for (k, zk) in init.iter_mut().enumerate().take(n) {
            let (cos, sin) = START_POINTS[n - 3][k];
            let c_dec = dec24_from_f64_seed(cos);
            let s_dec = dec24_from_f64_seed(sin);
            *zk = ComplexVal::new(center.add(radius.mul(c_dec)?)?, radius.mul(s_dec)?);
        }
        init
    };

    let conv_eps = Dec24::from_i128_exp(1, -19)?;
    let tiny_p = Dec24::from_i128_exp(1, -21)?;

    for _iter in 0..80 {
        let mut max_step = Dec24::ZERO;
        let mut all_converged = true;

        for k in 0..n {
            let zk = z[k];
            let (p_val, dp_val) = eval_horner_complex_and_deriv(monic, zk)?;
            let scale = c_linf(zk).max(Dec24::ONE);
            if c_linf(p_val) <= tiny_p.mul(scale)? {
                continue;
            }
            if c_linf(dp_val) <= tiny_p {
                z[k] = z[k].add(ComplexVal::new(
                    Dec24::from_i128_exp(1, -7)?,
                    Dec24::from_i128_exp(13, -8)?,
                ))?;
                all_converged = false;
                continue;
            }

            let w = p_val.div(dp_val)?;
            let mut sum = ComplexVal::ZERO;
            for (j, &zj) in z.iter().enumerate().take(n) {
                if j == k {
                    continue;
                }
                let diff = zk.sub(zj)?;
                if c_linf(diff) > tiny_p {
                    sum = sum.add(ComplexVal::ONE.div(diff)?)?;
                }
            }

            let denom = ComplexVal::ONE.sub(w.mul(sum)?)?;
            let step = if c_linf(denom) > tiny_p {
                w.div(denom)?
            } else {
                w
            };
            z[k] = zk.sub(step)?;

            let step_mag = c_linf(step);
            if step_mag > max_step {
                max_step = step_mag;
            }
            if step_mag > conv_eps.mul(scale)? {
                all_converged = false;
            }
        }

        if all_converged || max_step <= conv_eps {
            break;
        }
    }

    // Polish real roots & snap tiny imaginary parts
    let im_snap = Dec24::from_i128_exp(1, -11)?;
    let mut out = Vec::with_capacity(n);
    for &zk in z.iter().take(n) {
        let scale = zk.re.abs().max(Dec24::ONE);
        if zk.im.abs() <= scale.mul(im_snap)? {
            let mut xr = zk.re;
            for _ in 0..2 {
                let pv = eval_poly_real(monic, xr)?;
                let dpv = eval_poly_deriv_real(monic, 1, xr)?;
                if dpv.abs() > Dec24::from_i128_exp(1, -12)? {
                    let step = pv.div(dpv)?;
                    xr = xr.sub(step)?;
                    if step.abs() <= conv_eps.mul(scale)? {
                        break;
                    }
                } else {
                    break;
                }
            }
            if xr.abs() <= Dec24::from_i128_exp(1, -18)?
                && eval_poly_real(monic, Dec24::ZERO)?.is_zero()
            {
                xr = Dec24::ZERO;
            }
            out.push(ComplexVal::from_real(xr));
        } else {
            out.push(zk);
        }
    }
    Ok(out)
}

fn eval_horner_complex_and_deriv(
    monic: &[Dec24],
    z: ComplexVal,
) -> Result<(ComplexVal, ComplexVal), CasioError> {
    let mut p = ComplexVal::from_real(monic[0]);
    let mut dp = ComplexVal::ZERO;
    for &c in &monic[1..] {
        dp = dp.mul(z)?.add(p)?;
        p = p.mul(z)?.add(ComplexVal::from_real(c))?;
    }
    Ok((p, dp))
}

/// Real roots first, then complex pairs (`+im` before `-im`). Real roots descend, except:
/// - quadratics start with (-b+√D)/2a, which is the smaller root when `a < 0`;
/// - three real roots of a cubic come as smallest, largest, middle: the manual (p. 169) solves
///   x³+3x²-2=0 as -1-√3, -1+√3, -1, the order of the trigonometric formula.
fn sort_roots_casio(roots: &mut [ComplexVal], coeffs: &[Dec24]) {
    sort_short(roots, |a, b| match (a.is_real(), b.is_real()) {
        (true, true) => a.re > b.re,
        (false, false) => (a.re, a.im) > (b.re, b.im),
        (a_real, _) => a_real,
    });
    let real = roots.iter().filter(|z| z.is_real()).count();
    match (coeffs.len(), real) {
        (3, 2) if coeffs[0].is_negative() => roots.reverse(),
        (4, 3) => roots.rotate_right(1),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_points_lie_on_the_unit_circle() {
        for n in 3..=4 {
            for (k, (cos, sin)) in START_POINTS[n - 3].into_iter().enumerate().take(n) {
                let angle = std::f64::consts::TAU * (k as f64) / (n as f64) + 0.213_456;
                assert!((cos - angle.cos()).abs() < 1e-15 && (sin - angle.sin()).abs() < 1e-15);
            }
        }
    }

    #[test]
    fn equation_simul_and_poly4() {
        // Quartic x^4 - 5x^2 + 4 = 0 -> roots 2, 1, -1, -2
        let coeffs: Vec<Dec24> = [1, 0, -5, 0, 4].into_iter().map(Dec24::from_i64).collect();
        let sol = solve_polynomial(4, &coeffs, true).unwrap();
        assert_eq!(sol.roots.len(), 4);
        assert!((sol.roots[0].re.to_f64() - 2.0).abs() < 1e-12);
        assert!((sol.roots[1].re.to_f64() - 1.0).abs() < 1e-12);
        assert!((sol.roots[2].re.to_f64() + 1.0).abs() < 1e-12);
        assert!((sol.roots[3].re.to_f64() + 2.0).abs() < 1e-12);

        // Cubic x^3 - 3x = 0 -> localMax (-1, 2), localMin (1, -2)
        let c3: Vec<Dec24> = [1, 0, -3, 0].into_iter().map(Dec24::from_i64).collect();
        let s3 = solve_polynomial(3, &c3, true).unwrap();
        assert_eq!(s3.local_max.unwrap().x.to_f64(), -1.0);
        assert_eq!(s3.local_max.unwrap().y.to_f64(), 2.0);
        assert_eq!(s3.local_min.unwrap().x.to_f64(), 1.0);
        assert_eq!(s3.local_min.unwrap().y.to_f64(), -2.0);
    }
}
