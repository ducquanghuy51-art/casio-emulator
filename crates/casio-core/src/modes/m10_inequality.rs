//! Mode A: `Inequality` solver (degrees 2, 3, 4; `>`, `<`, `>=`, `<=`) using sign-chart analysis
//! with exact root multiplicity clustering & derivative polishing.
//! Formats Casio fx-580VN X solution sets: `All Real Numbers`, `No Solution`, `x≠r`, `x=r`,
//! open/closed intervals and comma/semicolon-separated unions.

use crate::formatter::format_real;
use crate::kernel::dec24::Dec24;
use crate::kernel::exact_surd::RealValue;
use crate::modes::m09_equation_func::{
    eval_poly_deriv_real, eval_poly_real, find_all_roots_with_multiplicity,
};
use crate::modes::sort_short;
use crate::state::SetupState;
use crate::types::{CasioError, CasioErrorCode, DecimalMark};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IneqOp {
    Gt, // > 0
    Lt, // < 0
    Ge, // >= 0
    Le, // <= 0
}

impl IneqOp {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim() {
            ">" => Some(Self::Gt),
            "<" => Some(Self::Lt),
            ">=" | "≥" => Some(Self::Ge),
            "<=" | "≤" => Some(Self::Le),
            _ => None,
        }
    }

    pub const fn is_strict(self) -> bool {
        matches!(self, Self::Gt | Self::Lt)
    }

    pub const fn want_positive(self) -> bool {
        matches!(self, Self::Gt | Self::Ge)
    }
}

/// One part of a solution set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interval {
    Below { hi: Dec24, closed: bool },
    Above { lo: Dec24, closed: bool },
    Between { lo: Dec24, hi: Dec24, closed: bool },
    Only(Dec24),
    Except(Dec24),
}

#[derive(Debug, Clone)]
pub struct InequalitySolution {
    pub display: String,
    /// Empty for `All Real Numbers` and `No Solution`.
    pub parts: Vec<Interval>,
}

impl InequalitySolution {
    fn words(text: &str) -> Self {
        Self {
            display: text.to_string(),
            parts: Vec::new(),
        }
    }

    /// Numbers that bound the solution set.
    pub fn end_points(&self) -> Vec<Dec24> {
        let ends = |part: &Interval| match *part {
            Interval::Below { hi: at, .. }
            | Interval::Above { lo: at, .. }
            | Interval::Only(at)
            | Interval::Except(at) => vec![at],
            Interval::Between { lo, hi, .. } => vec![lo, hi],
        };
        self.parts.iter().flat_map(ends).collect()
    }

    /// Writes the solution set with `name` giving the text of each end point, left to right.
    pub fn write(&self, separator: &str, mut name: impl FnMut(Dec24) -> String) -> String {
        let sign = |closed: bool| if closed { "≤" } else { "<" };
        let parts: Vec<String> = self
            .parts
            .iter()
            .map(|part| match *part {
                Interval::Below { hi, closed } => format!("x{}{}", sign(closed), name(hi)),
                Interval::Above { lo, closed } => format!("{}{}x", name(lo), sign(closed)),
                Interval::Between { lo, hi, closed } => {
                    let (lo, hi) = (name(lo), name(hi));
                    format!("{lo}{0}x{0}{hi}", sign(closed))
                }
                Interval::Only(at) => format!("x={}", name(at)),
                Interval::Except(at) => format!("x≠{}", name(at)),
            })
            .collect();
        parts.join(separator)
    }
}

/// Solves `P(x) <op> 0` for `degree ∈ {2, 3, 4}` and formats the exact Casio fx-580VN X display string.
pub fn solve_inequality(
    degree: usize,
    op: IneqOp,
    coeffs: &[Dec24],
    setup: &SetupState,
) -> Result<InequalitySolution, CasioError> {
    if !(2..=4).contains(&degree) || coeffs.len() != degree + 1 {
        return Err(CasioError::new(CasioErrorCode::DimensionError));
    }
    if coeffs[0].is_zero() {
        return Err(CasioError::new(CasioErrorCode::MathError));
    }

    let all_roots = find_all_roots_with_multiplicity(coeffs)?;
    let im_tol = Dec24::from_i128_exp(1, -8)?;
    let mut raw_reals: Vec<Dec24> = all_roots
        .into_iter()
        .filter(|z| {
            let scale = z.re.abs().max(Dec24::ONE);
            z.im.abs() <= scale.mul(im_tol).unwrap_or(Dec24::ZERO)
        })
        .map(|z| z.re)
        .collect();
    sort_short(&mut raw_reals, |a, b| a < b);

    // Cluster nearby real roots to recover exact multiplicity & polish via P^{(m-1)}(r) = 0
    let cluster_tol = Dec24::from_i128_exp(1, -6)?;
    let mut distinct_roots: Vec<Dec24> = Vec::new();
    let mut idx = 0usize;
    while idx < raw_reals.len() {
        let mut sum = raw_reals[idx];
        let mut count: usize = 1;
        let anchor = raw_reals[idx];
        let scale = anchor.abs().max(Dec24::ONE);
        let tol = scale.mul(cluster_tol)?;
        idx += 1;
        while idx < raw_reals.len() && raw_reals[idx].sub(anchor)?.abs() <= tol {
            sum = sum.add(raw_reals[idx])?;
            count += 1;
            idx += 1;
        }
        let mut r_est = sum.div(Dec24::from_i64(count as i64))?;
        // Polish root using (count-1)-th derivative (where the root is simple!)
        let deriv_ord = count - 1;
        for _ in 0..8 {
            let f = eval_poly_deriv_real(coeffs, deriv_ord, r_est)?;
            let df = eval_poly_deriv_real(coeffs, deriv_ord + 1, r_est)?;
            if df.abs() <= Dec24::from_i128_exp(1, -18)? {
                break;
            }
            let step = f.div(df)?;
            r_est = r_est.sub(step)?;
            if step.abs() <= Dec24::from_i128_exp(1, -20)? {
                break;
            }
        }
        let mut r15 = r_est.round_casio_15()?;
        if r15.abs() <= Dec24::from_i128_exp(1, -14)?
            && eval_poly_real(coeffs, Dec24::ZERO)?.is_zero()
        {
            r15 = Dec24::ZERO;
        }
        distinct_roots.push(r15);
    }
    sort_short(&mut distinct_roots, |a, b| a < b);

    let k = distinct_roots.len();
    let want_pos = op.want_positive();
    let include_roots = !op.is_strict();

    // Determine whether each of the `k + 1` open intervals satisfies the inequality
    let mut interval_ok = vec![false; k + 1];
    let half = Dec24::from_i128_exp(5, -1)?;
    for (i, slot) in interval_ok.iter_mut().enumerate() {
        let sample = if k == 0 {
            Dec24::ZERO
        } else if i == 0 {
            distinct_roots[0].sub(Dec24::ONE)?
        } else if i == k {
            distinct_roots[k - 1].add(Dec24::ONE)?
        } else {
            distinct_roots[i - 1].add(distinct_roots[i])?.mul(half)?
        };
        let val = eval_poly_real(coeffs, sample)?;
        *slot = if want_pos {
            val.is_positive()
        } else {
            val.is_negative()
        };
    }

    let all_intervals_ok = interval_ok.iter().all(|&b| b);
    let any_interval_ok = interval_ok.iter().any(|&b| b);

    // Special global cases
    if all_intervals_ok && (k == 0 || include_roots) {
        return Ok(InequalitySolution::words("All Real Numbers"));
    }
    if !any_interval_ok && (k == 0 || !include_roots) {
        return Ok(InequalitySolution::words("No Solution"));
    }

    // Build maximal connected components (merging adjacent intervals across included roots)
    // State across points/intervals:
    // interval 0: (-∞, r_0), point 0: r_0, interval 1: (r_0, r_1), ..., interval k: (r_{k-1}, +∞)
    let closed = include_roots;
    let mut parts: Vec<Interval> = Vec::new();
    if all_intervals_ok && !include_roots {
        // Everything except the roots themselves
        parts.extend(distinct_roots.iter().map(|r| Interval::Except(*r)));
        interval_ok.fill(false);
    }
    let mut i = 0usize;
    while i <= k {
        if interval_ok[i] {
            // Start of an active run of intervals
            let start_i = i;
            while i < k && include_roots && interval_ok[i + 1] {
                i += 1;
            }
            let end_i = i;
            match (start_i == 0, end_i == k) {
                (true, true) => {
                    return Ok(InequalitySolution::words("All Real Numbers"));
                }
                (true, false) => parts.push(Interval::Below {
                    hi: distinct_roots[end_i],
                    closed,
                }),
                (false, true) => parts.push(Interval::Above {
                    lo: distinct_roots[start_i - 1],
                    closed,
                }),
                (false, false) => parts.push(Interval::Between {
                    lo: distinct_roots[start_i - 1],
                    hi: distinct_roots[end_i],
                    closed,
                }),
            }
            i += 1;
        } else {
            // Check if root `r_i` is an isolated point (neither interval[i] nor interval[i+1] is ok)
            if i < k && include_roots && !interval_ok[i + 1] {
                parts.push(Interval::Only(distinct_roots[i]));
            }
            i += 1;
        }
    }

    if parts.is_empty() {
        return Ok(InequalitySolution::words("No Solution"));
    }

    let mut solution = InequalitySolution {
        display: String::new(),
        parts,
    };
    solution.display = solution.write(list_separator(setup), |at| {
        format_real(&RealValue::from_dec(at), setup).unwrap_or_else(|_| at.to_plain_string(10))
    });
    Ok(solution)
}

/// Between the parts of a solution; `;` when the comma is the decimal mark.
pub fn list_separator(setup: &SetupState) -> &'static str {
    match setup.decimal_mark {
        DecimalMark::Dot => ",",
        DecimalMark::Comma => ";",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inequality_multiplicity_and_quartic() {
        let setup = SetupState::default();
        let x2: Vec<Dec24> = [1, 0, 0].into_iter().map(Dec24::from_i64).collect();
        assert_eq!(
            solve_inequality(2, IneqOp::Gt, &x2, &setup).unwrap().display,
            "x≠0"
        );
        assert_eq!(
            solve_inequality(2, IneqOp::Le, &x2, &setup).unwrap().display,
            "x=0"
        );
        assert_eq!(
            solve_inequality(2, IneqOp::Ge, &x2, &setup).unwrap().display,
            "All Real Numbers"
        );
        assert_eq!(
            solve_inequality(2, IneqOp::Lt, &x2, &setup).unwrap().display,
            "No Solution"
        );

        let q4: Vec<Dec24> = [1, 0, -5, 0, 4].into_iter().map(Dec24::from_i64).collect();
        assert_eq!(
            solve_inequality(4, IneqOp::Le, &q4, &setup).unwrap().display,
            "-2≤x≤-1,1≤x≤2"
        );
    }
}
