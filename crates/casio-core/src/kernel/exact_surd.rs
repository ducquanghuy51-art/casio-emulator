//! Exact algebraic value closure (`ExactRational`, `ExactSurd` of the form `(a√r1 + b√r2)/den`,
//! and `PiMultiple`) paired with `Dec24` in `RealValue` (Dual Representation).

use crate::kernel::dec24::Dec24;
use crate::kernel::exact_rational::{ExactRational, gcd_u128};
use crate::kernel::transcendental::{PI, STORED_PI, sqrt as dec_sqrt};
use crate::types::{CasioError, CasioErrorCode, FractionResult};

/// A single term `coeff * sqrt(radicand)` where `radicand >= 1` is square-free.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct SurdTerm {
    pub coeff: i128,
    pub radicand: u64, // square-free >= 1; radicand == 1 represents a plain rational term
}

/// Canonical surd expression `(t0 + t1) / den` supporting up to 2 distinct square-free radicands.
/// Covers single surds (`√2/2`, `3√5`), sums of 2 surds (`(√6+√2)/4`, `(√6-√2)/4`),
/// and rational + surd (`2-√3`, `2+√3`) required by Casio fx-580VN X `MathI/MathO`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExactSurd {
    pub terms: Vec<SurdTerm>, // sorted by radicand ascending, len in 1..=2, coeff != 0
    pub den: i128,            // > 0, reduced by common gcd with all coeffs
}

/// Extracts maximal square factor: `n = s^2 * r` with `r` square-free.
pub fn simplify_square_free(n: u128) -> Option<(u128, u64)> {
    if n == 0 {
        return Some((0, 1));
    }
    let mut rem = n;
    let mut out_sq: u128 = 1;

    while rem.is_multiple_of(4) {
        rem /= 4;
        out_sq *= 2;
    }
    let mut f: u128 = 3;
    while f * f <= rem && f <= 1_000_000 {
        let f2 = f * f;
        while rem.is_multiple_of(f2) {
            rem /= f2;
            out_sq *= f;
        }
        f += 2;
    }
    if rem > u64::MAX as u128 {
        return None;
    }
    Some((out_sq, rem as u64))
}

impl ExactSurd {
    pub fn from_terms(raw_terms: &[(i128, u64)], den: i128) -> Option<Self> {
        if den == 0 {
            return None;
        }
        let flip = den < 0;
        let abs_den = den.unsigned_abs();
        if abs_den > i128::MAX as u128 {
            return None;
        }
        let mut combined: Vec<SurdTerm> = Vec::new();
        for &(c, r) in raw_terms {
            if c == 0 || r == 0 {
                continue;
            }
            let (sq, sf) = simplify_square_free(u128::from(r))?;
            let scaled = c.checked_mul(sq as i128)?;
            let eff_c = if flip { scaled.checked_neg()? } else { scaled };
            if let Some(existing) = combined.iter_mut().find(|t| t.radicand == sf) {
                existing.coeff = existing.coeff.checked_add(eff_c)?;
            } else {
                combined.push(SurdTerm {
                    coeff: eff_c,
                    radicand: sf,
                });
            }
        }
        combined.retain(|t| t.coeff != 0);
        combined.sort_by_key(|t| t.radicand);
        if combined.is_empty() || combined.len() > 2 {
            return None;
        }
        // Reduce by gcd of all coefficients and denominator
        let mut g = abs_den;
        for t in &combined {
            g = gcd_u128(g, t.coeff.unsigned_abs());
        }
        let g_i = g as i128;
        for t in &mut combined {
            t.coeff /= g_i;
        }
        let final_den = (abs_den / g) as i128;
        // Keep radicand <= 100_000 and denominator <= 10_000 to respect Casio MathO bounds
        if final_den > 10_000 || combined.iter().any(|t| t.radicand > 100_000) {
            return None;
        }
        Some(Self {
            terms: combined,
            den: final_den,
        })
    }

    pub fn as_rational(&self) -> Option<ExactRational> {
        if self.terms.len() == 1 && self.terms[0].radicand == 1 {
            ExactRational::new(self.terms[0].coeff, self.den)
        } else {
            None
        }
    }

    pub fn neg(&self) -> Option<Self> {
        let mut terms = Vec::with_capacity(self.terms.len());
        for t in &self.terms {
            terms.push((t.coeff.checked_neg()?, t.radicand));
        }
        Self::from_terms(&terms, self.den)
    }

    pub fn add(&self, rhs: &Self) -> Option<Self> {
        let g = gcd_u128(self.den.unsigned_abs(), rhs.den.unsigned_abs()) as i128;
        let m1 = rhs.den / g;
        let m2 = self.den / g;
        let common_den = self.den.checked_mul(m1)?;
        let mut raw = Vec::with_capacity(self.terms.len() + rhs.terms.len());
        for t in &self.terms {
            raw.push((t.coeff.checked_mul(m1)?, t.radicand));
        }
        for t in &rhs.terms {
            raw.push((t.coeff.checked_mul(m2)?, t.radicand));
        }
        Self::from_terms(&raw, common_den)
    }

    pub fn mul(&self, rhs: &Self) -> Option<Self> {
        let den = self.den.checked_mul(rhs.den)?;
        let mut raw = Vec::with_capacity(self.terms.len() * rhs.terms.len());
        for a in &self.terms {
            for b in &rhs.terms {
                let prod_c = a.coeff.checked_mul(b.coeff)?;
                let prod_r = u128::from(a.radicand).checked_mul(u128::from(b.radicand))?;
                let (sq, sf) = simplify_square_free(prod_r)?;
                let c = prod_c.checked_mul(sq as i128)?;
                raw.push((c, sf));
            }
        }
        Self::from_terms(&raw, den)
    }

    /// Exact division via rationalization (`1/(a√r)` or `1/(a√r1 + b√r2)` via conjugate).
    pub fn div(&self, rhs: &Self) -> Result<Option<Self>, CasioError> {
        if rhs.terms.is_empty() {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        if rhs.terms.len() == 1 {
            let t = rhs.terms[0];
            // Multiply num & den by √r
            let inv_num = match Self::from_terms(&[(rhs.den, t.radicand)], 1) {
                Some(v) => v,
                None => return Ok(None),
            };
            let new_den = match t.coeff.checked_mul(i128::from(t.radicand)) {
                Some(v) if v != 0 => v,
                _ => return Ok(None),
            };
            let Some(prod) = self.mul(&inv_num) else {
                return Ok(None);
            };
            let Some(scaled_den) = prod.den.checked_mul(new_den) else {
                return Ok(None);
            };
            let raw: Vec<(i128, u64)> = prod.terms.iter().map(|x| (x.coeff, x.radicand)).collect();
            return Ok(Self::from_terms(&raw, scaled_den));
        }

        // 2-term conjugate rationalization: (a√r1 + b√r2)(a√r1 - b√r2) = a²*r1 - b²*r2
        let t0 = rhs.terms[0];
        let t1 = rhs.terms[1];
        let a2r1 = t0
            .coeff
            .checked_mul(t0.coeff)
            .and_then(|v| v.checked_mul(i128::from(t0.radicand)));
        let b2r2 = t1
            .coeff
            .checked_mul(t1.coeff)
            .and_then(|v| v.checked_mul(i128::from(t1.radicand)));
        let Some(norm_den) = a2r1.and_then(|x| b2r2.and_then(|y| x.checked_sub(y))) else {
            return Ok(None);
        };
        if norm_den == 0 {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        let Some(neg_t1) = t1.coeff.checked_neg() else {
            return Ok(None);
        };
        let Some(conj) = Self::from_terms(
            &[
                (
                    match t0.coeff.checked_mul(rhs.den) {
                        Some(v) => v,
                        None => return Ok(None),
                    },
                    t0.radicand,
                ),
                (
                    match neg_t1.checked_mul(rhs.den) {
                        Some(v) => v,
                        None => return Ok(None),
                    },
                    t1.radicand,
                ),
            ],
            1,
        ) else {
            return Ok(None);
        };
        let Some(prod) = self.mul(&conj) else {
            return Ok(None);
        };
        let Some(scaled_den) = prod.den.checked_mul(norm_den) else {
            return Ok(None);
        };
        let raw: Vec<(i128, u64)> = prod.terms.iter().map(|x| (x.coeff, x.radicand)).collect();
        Ok(Self::from_terms(&raw, scaled_den))
    }

    pub fn to_dec24(&self) -> Result<Dec24, CasioError> {
        let mut acc = Dec24::ZERO;
        for t in &self.terms {
            let c = Dec24::from_i128(t.coeff)?;
            let term = if t.radicand == 1 {
                c
            } else {
                c.mul(dec_sqrt(Dec24::from_u64(t.radicand))?)?
            };
            acc = acc.add(term)?;
        }
        if self.den == 1 {
            Ok(acc)
        } else {
            acc.div(Dec24::from_i128(self.den)?)
        }
    }

    /// Formats canonical surd in clean Casio MathO string (e.g. `√2/2`, `(√6+√2)/4`, `2-√3`).
    pub fn format_matho(&self) -> String {
        // Of two roots the positive one comes first; a rational part stays in front with its sign,
        // as in -36+2√3 (48-eqn-poly3-local-max-y.png)
        let mut ordered = self.terms.clone();
        if ordered.len() == 2
            && ordered[0].radicand > 1
            && ordered[0].coeff < 0
            && ordered[1].coeff > 0
        {
            ordered.swap(0, 1);
        }
        // For trigonometric standard forms like (√6-√2)/4 and (√6+√2)/4, place larger radicand first
        if ordered.len() == 2
            && ordered[0].radicand > 1
            && ordered[1].radicand > 1
            && ordered[0].coeff > 0
            && ordered[1].radicand > ordered[0].radicand
        {
            ordered.swap(0, 1);
        }

        let mut num_str = String::new();
        for (i, t) in ordered.iter().enumerate() {
            let abs_c = t.coeff.unsigned_abs();
            let sign = if t.coeff < 0 {
                "-"
            } else if i > 0 {
                "+"
            } else {
                ""
            };
            if t.radicand == 1 {
                num_str.push_str(&format!("{sign}{abs_c}"));
            } else if abs_c == 1 {
                num_str.push_str(&format!("{sign}√{}", t.radicand));
            } else {
                num_str.push_str(&format!("{sign}{abs_c}√{}", t.radicand));
            }
        }
        if self.den == 1 {
            num_str
        } else if ordered.len() == 1 {
            format!("{num_str}/{}", self.den)
        } else {
            format!("({num_str})/{}", self.den)
        }
    }
}

/// Exact symbolic representation preserved under `MathI/MathO`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExactValue {
    Rational(ExactRational),
    Surd(ExactSurd),
    /// `(p/q) * π`, valid on Casio fx-580VN X only when `|value| < 10^6`.
    PiMultiple(ExactRational),
}

impl ExactValue {
    pub fn to_dec24(&self) -> Result<Dec24, CasioError> {
        match self {
            Self::Rational(r) => r.to_dec24(),
            Self::Surd(s) => s.to_dec24(),
            Self::PiMultiple(r) => r.to_dec24()?.mul(PI),
        }
    }

    pub fn format_matho(&self, frac_style: FractionResult) -> Option<String> {
        match self {
            Self::Rational(r) => r.format_casio(frac_style),
            Self::Surd(s) => Some(s.format_matho()),
            Self::PiMultiple(r) => {
                // Casio fx-580VN X shows π form only for |value| < 10^6
                if let Ok(v) = r.to_dec24().and_then(|d| d.mul(PI))
                    && v.abs() >= Dec24::from_i64(1_000_000)
                {
                    return None;
                }
                if r.is_zero() {
                    return Some("0".to_string());
                }
                let sign = if r.num() < 0 { "-" } else { "" };
                let abs_n = r.num().unsigned_abs();
                let d = r.den().unsigned_abs();
                if d == 1 {
                    if abs_n == 1 {
                        Some(format!("{sign}π"))
                    } else {
                        Some(format!("{sign}{abs_n}π"))
                    }
                } else {
                    Some(format!("{sign}({abs_n}/{d})π"))
                }
            }
        }
    }

    pub fn from_sqrt_rational(r: ExactRational) -> Result<Option<Self>, CasioError> {
        if r.num() < 0 {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        if r.is_zero() {
            return Ok(Some(Self::Rational(ExactRational::ZERO)));
        }
        // √(p/q) = √(p*q) / q
        let Some(pq) = r.num().unsigned_abs().checked_mul(r.den().unsigned_abs()) else {
            return Ok(None);
        };
        let Some((sq, sf)) = simplify_square_free(pq) else {
            return Ok(None);
        };
        if sf == 1 {
            return Ok(ExactRational::new(sq as i128, r.den()).map(Self::Rational));
        }
        Ok(ExactSurd::from_terms(&[(sq as i128, sf)], r.den()).map(Self::Surd))
    }
}

/// Dual-representation real value (`Dec24` always available + optional `ExactValue`).
#[derive(Clone, Debug, PartialEq)]
pub struct RealValue {
    pub dec: Dec24,
    pub exact: Option<ExactValue>,
}

impl RealValue {
    pub const ZERO: Self = Self {
        dec: Dec24::ZERO,
        exact: Some(ExactValue::Rational(ExactRational::ZERO)),
    };
    pub const ONE: Self = Self {
        dec: Dec24::ONE,
        exact: Some(ExactValue::Rational(ExactRational::ONE)),
    };

    pub fn from_dec(dec: Dec24) -> Self {
        Self { dec, exact: None }
    }

    /// Value of a decimal that came out of a computation, with the fraction or single square root it
    /// stands for (`0.333333333333333` is 1/3, `0.707106781186548` is √2/2).
    pub fn recover(dec: Dec24) -> Self {
        let exact = Self::recover_fraction(dec).or_else(|| {
            // Squaring the 15 stored digits leaves 14 good ones
            let square = ExactRational::nearest(dec.mul(dec).ok()?, 999, 13)?;
            let root = ExactValue::from_sqrt_rational(square).ok()??;
            let same =
                root.to_dec24().ok()?.round_casio_15().ok()? == dec.abs().round_casio_15().ok()?;
            let root = Self {
                dec: dec.abs(),
                exact: Some(root),
            };
            same.then(|| {
                if dec.is_negative() {
                    root.neg().exact
                } else {
                    root.exact
                }
            })?
        });
        Self { dec, exact }
    }

    /// Like [`Self::recover`], fractions only.
    pub fn recover_rational(dec: Dec24) -> Self {
        Self {
            dec,
            exact: Self::recover_fraction(dec),
        }
    }

    /// Value of an integral or a derivative: `∫x²` from 0 to 1 is shown as 1/3, others as multiples
    /// of π (manual, p. 63).
    pub fn recover_fraction_or_pi(dec: Dec24) -> Self {
        let fraction = Self::recover_rational(dec);
        if fraction.exact.is_some() {
            return fraction;
        }
        Self::recover_pi(dec)
    }

    /// Like [`Self::recover`], multiples of π only. All 15 digits have to agree.
    pub fn recover_pi(dec: Dec24) -> Self {
        let ratio = dec.div(PI).ok().and_then(|q| ExactRational::nearest(q, 9_999, 13));
        let exact = ratio.filter(|r| {
            let same = |pi| {
                let multiple = r.to_dec24().and_then(|d| d.mul(pi)?.round_casio_15());
                multiple.ok() == dec.round_casio_15().ok()
            };
            !r.is_zero() && (same(PI) || same(STORED_PI))
        });
        Self {
            dec,
            exact: exact.map(ExactValue::PiMultiple),
        }
    }

    /// The value as the calculator stores it, with 15 digits (manual, p. 185). An exact form holds
    /// as long as its numerator has no more digits than that.
    pub fn stored(self) -> Result<Self, CasioError> {
        let (dec, exact) = match self.exact {
            Some(ExactValue::PiMultiple(r)) => (r.to_dec24()?.mul(STORED_PI)?, self.exact),
            Some(ExactValue::Rational(r)) => {
                let dec = r.to_dec24()?;
                let fits = r.num().unsigned_abs() < 1_000_000_000_000_000
                    || r.is_integer() && dec == dec.round_casio_15()?;
                (dec, self.exact.filter(|_| fits))
            }
            Some(ExactValue::Surd(ref s)) => (s.to_dec24()?, self.exact),
            None => (self.dec, None),
        };
        Ok(Self {
            dec: dec.round_casio_15()?,
            exact,
        })
    }

    /// All the digits an exact form gives, to tell whether a result is a whole number.
    pub fn unrounded(&self) -> Dec24 {
        let exact = self.exact.as_ref().and_then(|e| e.to_dec24().ok());
        exact.unwrap_or(self.dec)
    }

    /// Sum of two stored values, as a stored value.
    pub fn add_stored(&self, rhs: &Self) -> Result<Self, CasioError> {
        let sum = self.add(rhs)?;
        let dec = self.dec.without_residue(rhs.dec, sum.dec);
        Self { dec, ..sum }.stored()
    }

    fn recover_fraction(dec: Dec24) -> Option<ExactValue> {
        ExactRational::nearest(dec, 9_999, 15).map(ExactValue::Rational)
    }

    pub fn from_int(n: i64) -> Self {
        Self {
            dec: Dec24::from_i64(n),
            exact: Some(ExactValue::Rational(ExactRational::from_int(i128::from(n)))),
        }
    }

    pub fn from_rational(r: ExactRational) -> Result<Self, CasioError> {
        Ok(Self {
            dec: r.to_dec24()?,
            exact: Some(ExactValue::Rational(r)),
        })
    }

    pub fn from_surd(s: ExactSurd) -> Result<Self, CasioError> {
        let dec = s.to_dec24()?;
        let exact = match s.as_rational() {
            Some(r) => ExactValue::Rational(r),
            None => ExactValue::Surd(s),
        };
        Ok(Self {
            dec,
            exact: Some(exact),
        })
    }

    pub fn from_pi_multiple(r: ExactRational) -> Result<Self, CasioError> {
        let dec = r.to_dec24()?.mul(PI)?;
        let exact = if r.is_zero() {
            Some(ExactValue::Rational(ExactRational::ZERO))
        } else if dec.abs() < Dec24::from_i64(1_000_000) {
            Some(ExactValue::PiMultiple(r))
        } else {
            None
        };
        Ok(Self { dec, exact })
    }

    pub fn neg(&self) -> Self {
        let exact = self.exact.as_ref().and_then(|e| match e {
            ExactValue::Rational(r) => r.neg().map(ExactValue::Rational),
            ExactValue::Surd(s) => s.neg().map(ExactValue::Surd),
            ExactValue::PiMultiple(r) => r.neg().map(ExactValue::PiMultiple),
        });
        Self {
            dec: self.dec.neg(),
            exact,
        }
    }

    pub fn add(&self, rhs: &Self) -> Result<Self, CasioError> {
        let dec = self.dec.add(rhs.dec)?;
        let exact = match (&self.exact, &rhs.exact) {
            (Some(ExactValue::Rational(z)), other) | (other, Some(ExactValue::Rational(z)))
                if z.is_zero() =>
            {
                other.clone()
            }
            (Some(ExactValue::Rational(a)), Some(ExactValue::Rational(b))) => {
                a.add(*b).map(ExactValue::Rational)
            }
            (Some(ExactValue::PiMultiple(a)), Some(ExactValue::PiMultiple(b))) => {
                a.add(*b).map(|r| {
                    if r.is_zero() {
                        ExactValue::Rational(ExactRational::ZERO)
                    } else {
                        ExactValue::PiMultiple(r)
                    }
                })
            }
            (Some(a), Some(b)) => {
                let sa = exact_as_surd(a);
                let sb = exact_as_surd(b);
                match (sa, sb) {
                    (Some(x), Some(y)) => x.add(&y).map(collapse_surd),
                    _ => None,
                }
            }
            _ => None,
        };
        Ok(Self { dec, exact })
    }

    pub fn sub(&self, rhs: &Self) -> Result<Self, CasioError> {
        self.add(&rhs.neg())
    }

    pub fn mul(&self, rhs: &Self) -> Result<Self, CasioError> {
        let dec = self.dec.mul(rhs.dec)?;
        let exact = match (&self.exact, &rhs.exact) {
            (Some(ExactValue::Rational(a)), Some(ExactValue::Rational(b))) => {
                a.mul(*b).map(ExactValue::Rational)
            }
            (Some(ExactValue::Rational(a)), Some(ExactValue::PiMultiple(b)))
            | (Some(ExactValue::PiMultiple(b)), Some(ExactValue::Rational(a))) => {
                a.mul(*b).map(|r| {
                    if r.is_zero() {
                        ExactValue::Rational(ExactRational::ZERO)
                    } else {
                        ExactValue::PiMultiple(r)
                    }
                })
            }
            (Some(ExactValue::Rational(z)), Some(_)) | (Some(_), Some(ExactValue::Rational(z)))
                if z.is_zero() =>
            {
                Some(ExactValue::Rational(ExactRational::ZERO))
            }
            (Some(a), Some(b)) => {
                let sa = exact_as_surd(a);
                let sb = exact_as_surd(b);
                match (sa, sb) {
                    (Some(x), Some(y)) => x.mul(&y).map(collapse_surd),
                    _ => None,
                }
            }
            _ => None,
        };
        Ok(Self { dec, exact })
    }

    pub fn div(&self, rhs: &Self) -> Result<Self, CasioError> {
        let dec = self.dec.div(rhs.dec)?;
        let exact = match (&self.exact, &rhs.exact) {
            (Some(ExactValue::Rational(a)), Some(ExactValue::Rational(b))) => {
                a.div(*b)?.map(ExactValue::Rational)
            }
            (Some(ExactValue::PiMultiple(a)), Some(ExactValue::Rational(b))) => {
                a.div(*b)?.map(ExactValue::PiMultiple)
            }
            (Some(ExactValue::PiMultiple(a)), Some(ExactValue::PiMultiple(b))) => {
                a.div(*b)?.map(ExactValue::Rational)
            }
            (Some(a), Some(b)) => {
                let sa = exact_as_surd(a);
                let sb = exact_as_surd(b);
                match (sa, sb) {
                    (Some(x), Some(y)) => x.div(&y)?.map(collapse_surd),
                    _ => None,
                }
            }
            _ => None,
        };
        Ok(Self { dec, exact })
    }

    pub fn sqrt(&self) -> Result<Self, CasioError> {
        let dec = dec_sqrt(self.dec)?;
        let exact = match &self.exact {
            Some(ExactValue::Rational(r)) => ExactValue::from_sqrt_rational(*r)?,
            _ => None,
        };
        Ok(Self { dec, exact })
    }
}

fn exact_as_surd(e: &ExactValue) -> Option<ExactSurd> {
    match e {
        ExactValue::Rational(r) => {
            if r.is_zero() {
                None
            } else {
                ExactSurd::from_terms(&[(r.num(), 1)], r.den())
            }
        }
        ExactValue::Surd(s) => Some(s.clone()),
        ExactValue::PiMultiple(_) => None,
    }
}

fn collapse_surd(s: ExactSurd) -> ExactValue {
    match s.as_rational() {
        Some(r) => ExactValue::Rational(r),
        None => ExactValue::Surd(s),
    }
}
