//! Exact rational arithmetic (`i128` reduced `p/q`), Casio 10-character fraction rule,
//! and recurring decimal conversion/detection (`0.(3)` <-> `1/3`).

use crate::kernel::dec24::Dec24;
use crate::types::{CasioError, CasioErrorCode, FractionResult};

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct ExactRational {
    num: i128,
    den: i128, // always > 0, gcd(|num|, den) == 1
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecurringDecimal {
    pub negative: bool,
    pub integer_part: String,
    pub non_repeating: String,
    pub repeating: String,
}

impl RecurringDecimal {
    pub fn format_standard(&self, decimal_sep: char) -> String {
        let sign = if self.negative { "-" } else { "" };
        format!(
            "{sign}{}{decimal_sep}{}({})",
            self.integer_part, self.non_repeating, self.repeating
        )
    }
}

pub const fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

impl ExactRational {
    pub const ZERO: Self = Self { num: 0, den: 1 };
    pub const ONE: Self = Self { num: 1, den: 1 };
    pub const NEG_ONE: Self = Self { num: -1, den: 1 };

    pub fn new(num: i128, den: i128) -> Option<Self> {
        if den == 0 {
            return None;
        }
        if num == 0 {
            return Some(Self::ZERO);
        }
        let sign = (num < 0) ^ (den < 0);
        let a = num.unsigned_abs();
        let b = den.unsigned_abs();
        let g = gcd_u128(a, b);
        let rn = a / g;
        let rd = b / g;
        if rn > i128::MAX as u128 || rd > i128::MAX as u128 {
            return None;
        }
        let signed_num = if sign { -(rn as i128) } else { rn as i128 };
        Some(Self {
            num: signed_num,
            den: rd as i128,
        })
    }

    #[inline]
    pub const fn from_int(n: i128) -> Self {
        Self { num: n, den: 1 }
    }

    #[inline]
    pub const fn num(self) -> i128 {
        self.num
    }

    #[inline]
    pub const fn den(self) -> i128 {
        self.den
    }

    #[inline]
    pub const fn is_zero(self) -> bool {
        self.num == 0
    }

    #[inline]
    pub const fn is_integer(self) -> bool {
        self.den == 1
    }

    #[inline]
    pub const fn neg(self) -> Option<Self> {
        match self.num.checked_neg() {
            Some(n) => Some(Self {
                num: n,
                den: self.den,
            }),
            None => None,
        }
    }

    pub fn abs(self) -> Option<Self> {
        if self.num < 0 {
            self.neg()
        } else {
            Some(self)
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn add(self, rhs: Self) -> Option<Self> {
        let g = gcd_u128(self.den.unsigned_abs(), rhs.den.unsigned_abs()) as i128;
        let d1 = self.den / g;
        let d2 = rhs.den / g;
        let num = self.num.checked_mul(d2)?.checked_add(rhs.num.checked_mul(d1)?)?;
        let den = self.den.checked_mul(d2)?;
        Self::new(num, den)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn sub(self, rhs: Self) -> Option<Self> {
        self.add(rhs.neg()?)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn mul(self, rhs: Self) -> Option<Self> {
        let g1 = gcd_u128(self.num.unsigned_abs(), rhs.den.unsigned_abs()) as i128;
        let g2 = gcd_u128(rhs.num.unsigned_abs(), self.den.unsigned_abs()) as i128;
        let num = (self.num / g1).checked_mul(rhs.num / g2)?;
        let den = (self.den / g2).checked_mul(rhs.den / g1)?;
        Self::new(num, den)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn div(self, rhs: Self) -> Result<Option<Self>, CasioError> {
        if rhs.is_zero() {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        let inv = match Self::new(rhs.den, rhs.num) {
            Some(v) => v,
            None => return Ok(None),
        };
        Ok(self.mul(inv))
    }

    pub fn pow_i32(self, exp: i32) -> Result<Option<Self>, CasioError> {
        if exp == 0 {
            if self.is_zero() {
                return Err(CasioError::new(CasioErrorCode::MathError));
            }
            return Ok(Some(Self::ONE));
        }
        if exp < 0 && self.is_zero() {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        let (mut base_n, mut base_d) = if exp < 0 {
            (self.den, self.num)
        } else {
            (self.num, self.den)
        };
        if base_d < 0 {
            base_n = match base_n.checked_neg() {
                Some(v) => v,
                None => return Ok(None),
            };
            base_d = match base_d.checked_neg() {
                Some(v) => v,
                None => return Ok(None),
            };
        }
        let mut p = exp.unsigned_abs();
        let mut acc_n: i128 = 1;
        let mut acc_d: i128 = 1;
        while p > 0 {
            if p & 1 == 1 {
                acc_n = match acc_n.checked_mul(base_n) {
                    Some(v) => v,
                    None => return Ok(None),
                };
                acc_d = match acc_d.checked_mul(base_d) {
                    Some(v) => v,
                    None => return Ok(None),
                };
            }
            p >>= 1;
            if p > 0 {
                base_n = match base_n.checked_mul(base_n) {
                    Some(v) => v,
                    None => return Ok(None),
                };
                base_d = match base_d.checked_mul(base_d) {
                    Some(v) => v,
                    None => return Ok(None),
                };
            }
        }
        Ok(Self::new(acc_n, acc_d))
    }

    pub fn to_dec24(self) -> Result<Dec24, CasioError> {
        let n = Dec24::from_i128(self.num)?;
        if self.den == 1 {
            return Ok(n);
        }
        let d = Dec24::from_i128(self.den)?;
        n.div(d)
    }

    /// Fraction with a denominator up to `max_den` that equals `value` in its first `digits` digits.
    pub fn nearest(value: Dec24, max_den: i128, digits: u32) -> Option<Self> {
        let target = value.round_sig_figs(digits).ok()?;
        let mut rest = target.abs();
        let (mut n0, mut d0, mut n1, mut d1) = (0i128, 1i128, 1i128, 0i128);
        loop {
            let whole = i128::from(rest.trunc().to_i64_exact()?);
            (n0, n1) = (n1, whole.checked_mul(n1)?.checked_add(n0)?);
            (d0, d1) = (d1, whole.checked_mul(d1)?.checked_add(d0)?);
            if d1 > max_den {
                return None;
            }
            let found = Self::new(if target.is_negative() { -n1 } else { n1 }, d1)?;
            if found.to_dec24().ok()?.round_sig_figs(digits).ok()? == target {
                return Some(found);
            }
            let fraction = rest.fract().ok()?;
            if fraction.is_zero() {
                return None;
            }
            rest = Dec24::ONE.div(fraction).ok()?;
        }
    }

    /// Parses a finite decimal string (e.g. `"0.25"`) into an exact rational if it fits.
    pub fn from_decimal_str(s: &str) -> Option<Self> {
        let trimmed = s.trim();
        if trimmed.is_empty() || trimmed.contains('e') || trimmed.contains('E') {
            return None;
        }
        let (neg, rest) = if let Some(r) = trimmed.strip_prefix('-') {
            (true, r)
        } else if let Some(r) = trimmed.strip_prefix('+') {
            (false, r)
        } else {
            (false, trimmed)
        };
        let (int_part, frac_part) = match rest.split_once('.') {
            Some((a, b)) => (a, b),
            None => (rest, ""),
        };
        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }
        if !int_part.bytes().all(|b| b.is_ascii_digit())
            || !frac_part.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        if frac_part.len() > 18 {
            return None;
        }
        let combined = format!("{int_part}{frac_part}");
        let mag: i128 = combined.parse().ok()?;
        let den: i128 = 10_i128.checked_pow(frac_part.len() as u32)?;
        let num = if neg { mag.checked_neg()? } else { mag };
        Self::new(num, den)
    }

    /// Parses a recurring decimal `(int_part, non_repeat, repeat)` such as `0.58(3)` -> `7/12`.
    pub fn from_recurring(
        negative: bool,
        int_part: &str,
        non_repeat: &str,
        repeat: &str,
    ) -> Result<Self, CasioError> {
        if repeat.is_empty()
            || !int_part.bytes().all(|b| b.is_ascii_digit())
            || !non_repeat.bytes().all(|b| b.is_ascii_digit())
            || !repeat.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(CasioError::new(CasioErrorCode::SyntaxError));
        }
        let k = non_repeat.len() as u32;
        let m = repeat.len() as u32;
        if k + m > 18 {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        let int_v: i128 = if int_part.is_empty() {
            0
        } else {
            int_part
                .parse()
                .map_err(|_| CasioError::new(CasioErrorCode::MathError))?
        };
        let non_rep_v: i128 = if non_repeat.is_empty() {
            0
        } else {
            non_repeat
                .parse()
                .map_err(|_| CasioError::new(CasioErrorCode::MathError))?
        };
        let rep_v: i128 = repeat
            .parse()
            .map_err(|_| CasioError::new(CasioErrorCode::MathError))?;

        let pow10_k = 10_i128
            .checked_pow(k)
            .ok_or_else(|| CasioError::new(CasioErrorCode::MathError))?;
        let pow10_m = 10_i128
            .checked_pow(m)
            .ok_or_else(|| CasioError::new(CasioErrorCode::MathError))?;
        let nines = pow10_m - 1;
        let den = nines
            .checked_mul(pow10_k)
            .ok_or_else(|| CasioError::new(CasioErrorCode::MathError))?;

        // int_v + (non_rep_v * (10^m - 1) + rep_v) / ((10^m - 1) * 10^k)
        let frac_num = non_rep_v
            .checked_mul(nines)
            .and_then(|v| v.checked_add(rep_v))
            .ok_or_else(|| CasioError::new(CasioErrorCode::MathError))?;
        let total_num = int_v
            .checked_mul(den)
            .and_then(|v| v.checked_add(frac_num))
            .ok_or_else(|| CasioError::new(CasioErrorCode::MathError))?;
        let signed = if negative {
            total_num
                .checked_neg()
                .ok_or_else(|| CasioError::new(CasioErrorCode::MathError))?
        } else {
            total_num
        };
        Self::new(signed, den).ok_or_else(|| CasioError::new(CasioErrorCode::MathError))
    }

    /// Detects if this rational has a repeating decimal expansion (denominator has prime factor != 2, 5)
    /// and computes `(int_part, non_repeat, repeat)` within Casio's displayable cycle limit (`<= 64`).
    pub fn detect_recurring(self) -> Option<RecurringDecimal> {
        if self.den <= 1 {
            return None;
        }
        // Strip factors of 2 and 5 from denominator to check if purely terminating
        let mut d_rem = self.den;
        while d_rem % 2 == 0 {
            d_rem /= 2;
        }
        while d_rem % 5 == 0 {
            d_rem /= 5;
        }
        if d_rem == 1 {
            return None; // Terminating decimal
        }
        // Limit denominator size for fast cycle detection
        if self.den > 10_000 {
            return None;
        }

        let negative = self.num < 0;
        let abs_num = self.num.unsigned_abs();
        let den = self.den.unsigned_abs();
        let int_part = (abs_num / den).to_string();
        let mut rem = abs_num % den;

        let mut seen = std::collections::HashMap::new();
        let mut digits = String::new();
        let max_steps = 64usize;

        while rem != 0 && digits.len() < max_steps {
            if let Some(&start_idx) = seen.get(&rem) {
                let (non_rep, rep) = digits.split_at(start_idx);
                return Some(RecurringDecimal {
                    negative,
                    integer_part: int_part,
                    non_repeating: non_rep.to_string(),
                    repeating: rep.to_string(),
                });
            }
            seen.insert(rem, digits.len());
            rem *= 10;
            let q = rem / den;
            digits.push(char::from(b'0' + (q as u8)));
            rem %= den;
        }
        None
    }

    /// Casio fx-580VN X 10-character fraction display rule:
    /// Total characters (integer + numerator + denominator + separator(s), excluding minus sign) <= 10.
    /// True for a number whose decimals end, like 3/10 but not 3/7.
    pub fn has_finite_decimals(self) -> bool {
        let mut rest = self.den;
        for factor in [2, 5] {
            while rest % factor == 0 {
                rest /= factor;
            }
        }
        rest.unsigned_abs() == 1
    }

    pub fn fits_casio_10_chars(self, style: FractionResult) -> bool {
        if self.den == 1 {
            return self.num.unsigned_abs().to_string().len() <= 10;
        }
        let abs_n = self.num.unsigned_abs();
        let d = self.den.unsigned_abs();
        match style {
            FractionResult::Improper => {
                abs_n.to_string().len() + 1 + d.to_string().len() <= 10
            }
            FractionResult::Mixed => {
                if abs_n < d {
                    abs_n.to_string().len() + 1 + d.to_string().len() <= 10
                } else {
                    let whole = abs_n / d;
                    let rem = abs_n % d;
                    whole.to_string().len()
                        + 1
                        + rem.to_string().len()
                        + 1
                        + d.to_string().len()
                        <= 10
                }
            }
        }
    }

    /// Formats fraction in `d/c` or `a b/c` form (returns `None` if it exceeds Casio's 10-char rule).
    pub fn format_casio(self, style: FractionResult) -> Option<String> {
        if !self.fits_casio_10_chars(style) {
            return None;
        }
        if self.den == 1 {
            return Some(self.num.to_string());
        }
        let sign = if self.num < 0 { "-" } else { "" };
        let abs_n = self.num.unsigned_abs();
        let d = self.den.unsigned_abs();
        match style {
            FractionResult::Improper => Some(format!("{sign}{abs_n}/{d}")),
            FractionResult::Mixed => {
                if abs_n < d {
                    Some(format!("{sign}{abs_n}/{d}"))
                } else {
                    let whole = abs_n / d;
                    let rem = abs_n % d;
                    Some(format!("{sign}{whole} {rem}/{d}"))
                }
            }
        }
    }
}
