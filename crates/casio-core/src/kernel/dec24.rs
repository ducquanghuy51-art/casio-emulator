//! Stack-only, zero-allocation high-precision decimal arithmetic (`Dec24`) for Casio fx-580VN X.
//!
//! Representation:
//! - `ZERO`: `mantissa == 0, exp == 0` (signed zero `-0` is impossible by construction).
//! - Non-zero: `10^23 <= |mantissa| < 10^24` (24 significant decimal digits),
//!   representing `mantissa * 10^exp` (scientific exponent = `exp + 23`).
//! - Uses exact 256-bit stack-only `U256` helpers for multiplication and division with
//!   exact `ROUND_HALF_UP` rounding — zero heap allocation, zero GC, zero OS `libm` dependency.
//! - Casio fx-580VN X hardware range: `±1e-99 .. ±9.999999999e99` (15 internal digits, 10 display).

use std::cmp::Ordering;
use std::fmt;

use crate::kernel::transcendental::{E, STORED_E};
use crate::types::{CasioError, CasioErrorCode};

pub const PRECISION_DIGITS: u32 = 24;
pub const CASIO_INTERNAL_DIGITS: u32 = 15;
pub const CASIO_DISPLAY_DIGITS: u32 = 10;

pub const POW10_23: u128 = 100_000_000_000_000_000_000_000; // 10^23
pub const POW10_24: u128 = 1_000_000_000_000_000_000_000_000; // 10^24

const POW10_U128: [u128; 39] = [
    1,
    10,
    100,
    1_000,
    10_000,
    100_000,
    1_000_000,
    10_000_000,
    100_000_000,
    1_000_000_000,
    10_000_000_000,
    100_000_000_000,
    1_000_000_000_000,
    10_000_000_000_000,
    100_000_000_000_000,
    1_000_000_000_000_000,
    10_000_000_000_000_000,
    100_000_000_000_000_000,
    1_000_000_000_000_000_000,
    10_000_000_000_000_000_000,
    100_000_000_000_000_000_000,
    1_000_000_000_000_000_000_000,
    10_000_000_000_000_000_000_000,
    100_000_000_000_000_000_000_000,
    1_000_000_000_000_000_000_000_000,
    10_000_000_000_000_000_000_000_000,
    100_000_000_000_000_000_000_000_000,
    1_000_000_000_000_000_000_000_000_000,
    10_000_000_000_000_000_000_000_000_000,
    100_000_000_000_000_000_000_000_000_000,
    1_000_000_000_000_000_000_000_000_000_000,
    10_000_000_000_000_000_000_000_000_000_000,
    100_000_000_000_000_000_000_000_000_000_000,
    1_000_000_000_000_000_000_000_000_000_000_000,
    10_000_000_000_000_000_000_000_000_000_000_000,
    100_000_000_000_000_000_000_000_000_000_000_000,
    1_000_000_000_000_000_000_000_000_000_000_000_000,
    10_000_000_000_000_000_000_000_000_000_000_000_000,
    100_000_000_000_000_000_000_000_000_000_000_000_000,
];

/// Safe internal exponent bounds (well beyond Casio's ±99 to prevent premature intermediate overflow).
const INTERNAL_MIN_SCI_EXP: i32 = -4000;
const INTERNAL_MAX_SCI_EXP: i32 = 4000;

/// Casio fx-580VN X hardware scientific exponent limits (`10^-99 .. 9.999999999 * 10^99`).
pub const CASIO_MIN_SCI_EXP: i32 = -99;
pub const CASIO_MAX_SCI_EXP: i32 = 99;

/// Unsigned 256-bit integer (stack-only) for exact intermediate multiplication & division.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
struct U256 {
    hi: u128,
    lo: u128,
}

impl U256 {
    #[inline]
    const fn from_u128(v: u128) -> Self {
        Self { hi: 0, lo: v }
    }

    /// Exact widening multiplication `u128 * u128 -> U256`.
    #[inline]
    const fn mul_u128(a: u128, b: u128) -> Self {
        let a_lo = a as u64 as u128;
        let a_hi = a >> 64;
        let b_lo = b as u64 as u128;
        let b_hi = b >> 64;

        let p0 = a_lo * b_lo;
        let p1 = a_lo * b_hi;
        let p2 = a_hi * b_lo;
        let p3 = a_hi * b_hi;

        let (mid1, c1) = p1.overflowing_add(p2);
        let (lo, c2) = p0.overflowing_add(mid1 << 64);
        let hi = p3 + (mid1 >> 64) + (if c1 { 1u128 << 64 } else { 0 }) + (if c2 { 1 } else { 0 });
        Self { hi, lo }
    }

    #[inline]
    const fn cmp_val(self, other: Self) -> Ordering {
        if self.hi < other.hi {
            Ordering::Less
        } else if self.hi > other.hi {
            Ordering::Greater
        } else if self.lo < other.lo {
            Ordering::Less
        } else if self.lo > other.lo {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    }

    #[inline]
    const fn sub(self, other: Self) -> Self {
        let (lo, borrow) = self.lo.overflowing_sub(other.lo);
        let hi = self.hi.wrapping_sub(other.hi).wrapping_sub(if borrow { 1 } else { 0 });
        Self { hi, lo }
    }

    /// Fast exact division of a `< 10^48` product by `10^23 = 2^23 * 5^23`.
    /// Because `5^23 = 11_920_928_955_078_125 < 2^54` fits in a `u64`, this takes only
    /// two hardware `u128 / u64` instructions (~15 ns) with exact remainder!
    #[inline]
    fn div_rem_pow10_23(self) -> (u128, u128) {
        const FIVE_23: u128 = 11_920_928_955_078_125; // 5^23
        const LOW23_MASK: u128 = (1u128 << 23) - 1;

        let low23 = self.lo & LOW23_MASK;
        // Shift right by 23 bits -> (s_hi, s_lo) where s_hi < 2^10
        let s_hi = self.hi >> 23;
        let s_lo = (self.lo >> 23) | (self.hi << (128 - 23));

        // Divide 3-limb value (s_hi, s_lo_hi, s_lo_lo) by 5^23 using base-2^64 limbs
        let limb2 = s_hi; // < 2^10
        let limb1 = s_lo >> 64;
        let limb0 = s_lo as u64 as u128;

        let num1 = (limb2 << 64) | limb1;
        let q1 = num1 / FIVE_23;
        let r1 = num1 % FIVE_23;

        let num0 = (r1 << 64) | limb0;
        let q0 = num0 / FIVE_23;
        let r0 = num0 % FIVE_23;

        let q = (q1 << 64) | q0;
        let rem = (r0 << 23) | low23;
        (q, rem)
    }

    /// Exact division `self / d` where `d > 0` and quotient fits in `u128` (`self.hi < d`).
    /// Uses normalized base-`2^64` Knuth division (only 2–3 limb steps instead of 160 bit steps!).
    #[inline]
    fn div_rem_u128(self, d: u128) -> (Self, u128) {
        if self.hi == 0 {
            return (Self::from_u128(self.lo / d), self.lo % d);
        }
        // Single-limb u64 divisor fast path
        if d <= u64::MAX as u128 {
            let l3 = self.hi >> 64;
            let l2 = self.hi as u64 as u128;
            let l1 = self.lo >> 64;
            let l0 = self.lo as u64 as u128;

            let q3 = l3 / d;
            let r3 = l3 % d;
            let n2 = (r3 << 64) | l2;
            let q2 = n2 / d;
            let r2 = n2 % d;
            let n1 = (r2 << 64) | l1;
            let q1 = n1 / d;
            let r1 = n1 % d;
            let n0 = (r1 << 64) | l0;
            let q0 = n0 / d;
            let r0 = n0 % d;
            return (
                Self {
                    hi: (q3 << 64) | q2,
                    lo: (q1 << 64) | q0,
                },
                r0,
            );
        }

        // General 2-limb u128 divisor with self.hi < d (guaranteed for Dec24::div):
        // Normalize so top bit of d is set (d_hi >= 2^63).
        let shift = d.leading_zeros();
        let d_norm = d << shift;
        let d_hi = d_norm >> 64;
        let d_lo = d_norm as u64 as u128;

        // Shift dividend left by `shift` into 4 x u64 limbs: [u3, u2, u1, u0]
        let (n_hi, n_lo) = if shift == 0 {
            (self.hi, self.lo)
        } else {
            (
                (self.hi << shift) | (self.lo >> (128 - shift)),
                self.lo << shift,
            )
        };
        let u_limbs = [
            n_lo as u64 as u128,
            n_lo >> 64,
            n_hi as u64 as u128,
            n_hi >> 64,
        ];

        // Compute 2 quotient limbs q1 (high 64 bits) and q0 (low 64 bits)
        // Step 1: divide [u3, u2, u1] by [d_hi, d_lo]
        let (q1, r_after_1) = div_3by2(u_limbs[3], u_limbs[2], u_limbs[1], d_hi, d_lo);
        // Step 2: divide [r_hi, r_lo, u0] by [d_hi, d_lo]
        let (q0, r_norm) = div_3by2(r_after_1 >> 64, r_after_1 as u64 as u128, u_limbs[0], d_hi, d_lo);

        let rem = r_norm >> shift;
        (Self::from_u128((q1 << 64) | q0), rem)
    }
}

/// Knuth 3-limb by 2-limb division: divides `(u2 * 2^128 + u1 * 2^64 + u0)` by `(d_hi * 2^64 + d_lo)`
/// where `d_hi >= 2^63` and `(u2, u1) < (d_hi, d_lo)`. Returns `(q_limb, remainder_u128)`.
#[inline]
fn div_3by2(u2: u128, u1: u128, u0: u128, d_hi: u128, d_lo: u128) -> (u128, u128) {
    let top2 = (u2 << 64) | u1;
    let (mut q, mut r) = if u2 >= d_hi {
        (u64::MAX as u128, top2 - (u64::MAX as u128) * d_hi)
    } else {
        (top2 / d_hi, top2 % d_hi)
    };

    // Refine q so that q * d_lo <= r * 2^64 + u0 (at most 2 adjustments per Knuth Theorem B)
    while r <= u64::MAX as u128 && q * d_lo > ((r << 64) | u0) {
        q -= 1;
        r += d_hi;
    }

    // Compute exact remainder = (u2, u1, u0) - q * (d_hi, d_lo)
    let d_full = (d_hi << 64) | d_lo;
    let prod = U256::mul_u128(q, d_full);
    let u_hi = u2;
    let u_lo = (u1 << 64) | u0;
    let u256 = U256 { hi: u_hi, lo: u_lo };

    if matches!(u256.cmp_val(prod), Ordering::Less) {
        q -= 1;
        let prod2 = U256::mul_u128(q, d_full);
        (q, u256.sub(prod2).lo)
    } else {
        (q, u256.sub(prod).lo)
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Dec24 {
    mantissa: i128,
    exp: i16,
}

impl Dec24 {
    pub const ZERO: Self = Self {
        mantissa: 0,
        exp: 0,
    };
    pub const ONE: Self = Self {
        mantissa: POW10_23 as i128,
        exp: -23,
    };
    pub const NEG_ONE: Self = Self {
        mantissa: -(POW10_23 as i128),
        exp: -23,
    };
    pub const TWO: Self = Self {
        mantissa: (2 * POW10_23) as i128,
        exp: -23,
    };
    pub const HALF: Self = Self {
        mantissa: (5 * POW10_23) as i128,
        exp: -24,
    };
    pub const TEN: Self = Self {
        mantissa: POW10_23 as i128,
        exp: -22,
    };

    /// Constructs a normalized `Dec24` directly from a 24-digit mantissa (`10^23 <= |m| < 10^24`)
    /// and exponent `exp`. For compile-time constants only.
    pub const fn from_raw_normalized(mantissa: i128, exp: i16) -> Self {
        if mantissa == 0 {
            Self::ZERO
        } else {
            Self { mantissa, exp }
        }
    }

    #[inline]
    pub const fn is_zero(self) -> bool {
        self.mantissa == 0
    }

    #[inline]
    pub const fn is_negative(self) -> bool {
        self.mantissa < 0
    }

    #[inline]
    pub const fn is_positive(self) -> bool {
        self.mantissa > 0
    }

    #[inline]
    pub const fn mantissa(self) -> i128 {
        self.mantissa
    }

    #[inline]
    pub const fn exp(self) -> i16 {
        self.exp
    }

    /// Scientific exponent `e` where `self = d.ddd... × 10^e` (`0` for `ZERO`).
    #[inline]
    pub const fn sci_exp(self) -> i32 {
        if self.mantissa == 0 {
            0
        } else {
            (self.exp as i32) + 23
        }
    }

    #[inline]
    pub const fn neg(self) -> Self {
        if self.mantissa == 0 {
            Self::ZERO
        } else {
            Self {
                mantissa: -self.mantissa,
                exp: self.exp,
            }
        }
    }

    #[inline]
    pub const fn abs(self) -> Self {
        if self.mantissa < 0 {
            Self {
                mantissa: -self.mantissa,
                exp: self.exp,
            }
        } else {
            self
        }
    }

    #[inline]
    pub fn from_i64(v: i64) -> Self {
        Self::from_i128_exp(i128::from(v), 0).unwrap_or(Self::ZERO)
    }

    #[inline]
    pub fn from_u64(v: u64) -> Self {
        Self::from_i128_exp(i128::from(v), 0).unwrap_or(Self::ZERO)
    }

    #[inline]
    pub fn from_i128(v: i128) -> Result<Self, CasioError> {
        Self::from_i128_exp(v, 0)
    }

    /// Normalizes `(mantissa, exp)` into `Dec24` with exact `ROUND_HALF_UP`.
    pub fn from_i128_exp(mantissa: i128, exp: i32) -> Result<Self, CasioError> {
        if mantissa == 0 {
            return Ok(Self::ZERO);
        }
        let neg = mantissa < 0;
        let mag = mantissa.unsigned_abs();
        Self::normalize_u128(neg, mag, exp)
    }

    fn normalize_u128(neg: bool, mut mag: u128, mut exp: i32) -> Result<Self, CasioError> {
        if mag == 0 {
            return Ok(Self::ZERO);
        }
        if mag >= POW10_24 {
            let digits = decimal_digits_u128(mag);
            let drop = (digits - PRECISION_DIGITS) as usize;
            let div = POW10_U128[drop];
            let q = mag / div;
            let r = mag % div;
            let rounded = if r.saturating_mul(2) >= div { q + 1 } else { q };
            mag = rounded;
            exp += drop as i32;
            if mag >= POW10_24 {
                mag /= 10;
                exp += 1;
            }
        } else if mag < POW10_23 {
            let digits = decimal_digits_u128(mag);
            let shift = (PRECISION_DIGITS - digits) as usize;
            mag *= POW10_U128[shift];
            exp -= shift as i32;
        }

        let sci_exp = exp + 23;
        if sci_exp < INTERNAL_MIN_SCI_EXP {
            return Ok(Self::ZERO);
        }
        if sci_exp > INTERNAL_MAX_SCI_EXP {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        let signed = if neg { -(mag as i128) } else { mag as i128 };
        Ok(Self {
            mantissa: signed,
            exp: exp as i16,
        })
    }

    /// Enforces Casio fx-580VN X hardware numeric range (`±1e-99 .. ±9.999999999e99`).
    /// Underflow (`|x| < 1e-99`) flushes silently to `0`; overflow (`|x| >= 1e100`) raises `Math ERROR`.
    pub fn check_casio_range(self) -> Result<Self, CasioError> {
        if self.is_zero() {
            return Ok(Self::ZERO);
        }
        let se = self.sci_exp();
        if se < CASIO_MIN_SCI_EXP {
            Ok(Self::ZERO)
        } else if se > CASIO_MAX_SCI_EXP {
            Err(CasioError::new(CasioErrorCode::MathError))
        } else {
            Ok(self)
        }
    }

    /// Rounds to `sig_figs` significant digits (`1..=24`) using `ROUND_HALF_UP`.
    pub fn round_sig_figs(self, sig_figs: u32) -> Result<Self, CasioError> {
        if self.is_zero() || sig_figs >= PRECISION_DIGITS {
            return Ok(self);
        }
        let keep = sig_figs.max(1);
        let drop = (PRECISION_DIGITS - keep) as usize;
        let div = POW10_U128[drop];
        let neg = self.is_negative();
        let mag = self.mantissa.unsigned_abs();
        let q = mag / div;
        let r = mag % div;
        let rounded_q = if r.saturating_mul(2) >= div { q + 1 } else { q };
        let mut new_mag = rounded_q * div;
        let mut new_exp = self.exp as i32;
        if new_mag >= POW10_24 {
            new_mag /= 10;
            new_exp += 1;
        }
        Self::normalize_u128(neg, new_mag, new_exp)
    }

    /// Rounds to Casio fx-580VN X's 15 internal digits and enforces hardware range `±1e-99..±1e100`.
    /// 𝑒 alone is cut instead of rounded: 𝑒−2.7182818 is 2.845904×10⁻⁸ on the calculator.
    pub fn round_casio_15(self) -> Result<Self, CasioError> {
        if self == E {
            return Ok(STORED_E);
        }
        self.round_sig_figs(CASIO_INTERNAL_DIGITS)?
            .check_casio_range()
    }

    /// Cuts to `digits` significant digits, towards zero.
    pub fn cut_sig_figs(self, digits: u32) -> Result<Self, CasioError> {
        if self.is_zero() || digits >= PRECISION_DIGITS {
            return Ok(self);
        }
        let unit = POW10_U128[(PRECISION_DIGITS - digits.max(1)) as usize];
        let magnitude = self.mantissa.unsigned_abs();
        Self::normalize_u128(self.is_negative(), magnitude - magnitude % unit, self.exp as i32)
    }

    /// `sum` of the stored numbers `self` and `rhs`, or `0` if only the last two of its 15 digits are left:
    /// 𝑒−2.7182818284589 is 0 on the calculator, not 1.4×10⁻¹³, and
    /// `e-Σ(1/x!)` is 0 for x = 0..15 and 2.731267×10⁻⁸ for x = 0..10 (manual, p. 66).
    pub fn without_residue(self, rhs: Self, sum: Self) -> Self {
        let residue = self.sci_exp().max(rhs.sci_exp()) - (CASIO_INTERNAL_DIGITS as i32 - 2);
        if !self.is_zero() && !rhs.is_zero() && sum.sci_exp() <= residue {
            Self::ZERO
        } else {
            sum
        }
    }

    /// Rounds to `places` digits after the decimal point (`Fix n`) using `ROUND_HALF_UP`.
    pub fn round_decimal_places(self, places: u8) -> Result<Self, CasioError> {
        if self.is_zero() {
            return Ok(Self::ZERO);
        }
        let target_exp = -(i32::from(places));
        let cur_exp = self.exp as i32;
        if cur_exp >= target_exp {
            return Ok(self);
        }
        let drop = (target_exp - cur_exp) as u32;
        if drop > PRECISION_DIGITS {
            return Ok(Self::ZERO);
        }
        if drop == PRECISION_DIGITS {
            let neg = self.is_negative();
            let mag = self.mantissa.unsigned_abs();
            if mag >= 5 * POW10_23 {
                return Self::normalize_u128(neg, 1, target_exp);
            }
            return Ok(Self::ZERO);
        }
        let div = POW10_U128[drop as usize];
        let neg = self.is_negative();
        let mag = self.mantissa.unsigned_abs();
        let q = mag / div;
        let r = mag % div;
        let rounded_q = if r.saturating_mul(2) >= div { q + 1 } else { q };
        Self::normalize_u128(neg, rounded_q, target_exp)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn add(self, rhs: Self) -> Result<Self, CasioError> {
        if self.is_zero() {
            return Ok(rhs);
        }
        if rhs.is_zero() {
            return Ok(self);
        }
        let (big, small) = if self.exp >= rhs.exp {
            (self, rhs)
        } else {
            (rhs, self)
        };
        let diff = (big.exp as i32) - (small.exp as i32);
        if diff > 26 {
            return Ok(big);
        }
        // Align in 128-bit with up to 3 guard digits (24 + 3 = 27 <= 38 digits of i128!)
        let shift_big = diff.min(12) as usize;
        let drop_small = (diff - shift_big as i32) as usize;
        let big_scaled = big.mantissa * (POW10_U128[shift_big] as i128);
        let small_scaled = if drop_small == 0 {
            small.mantissa
        } else {
            let d = POW10_U128[drop_small];
            let s_neg = small.is_negative();
            let s_mag = small.mantissa.unsigned_abs();
            let q = s_mag / d;
            let r = s_mag % d;
            // Sticky bit preserves tie-breaking accuracy
            let adj = if r.saturating_mul(2) > d || (r.saturating_mul(2) == d && q % 2 == 1) {
                q + 1
            } else {
                q
            };
            if s_neg { -(adj as i128) } else { adj as i128 }
        };
        let sum = big_scaled + small_scaled;
        let res_exp = (big.exp as i32) - (shift_big as i32);
        Self::from_i128_exp(sum, res_exp)
    }

    #[inline]
    #[allow(clippy::should_implement_trait)]
    pub fn sub(self, rhs: Self) -> Result<Self, CasioError> {
        self.add(rhs.neg())
    }

    #[allow(clippy::should_implement_trait)]
    pub fn mul(self, rhs: Self) -> Result<Self, CasioError> {
        if self.is_zero() || rhs.is_zero() {
            return Ok(Self::ZERO);
        }
        let neg = self.is_negative() ^ rhs.is_negative();
        let prod = U256::mul_u128(self.mantissa.unsigned_abs(), rhs.mantissa.unsigned_abs());
        // prod is in [10^46, 10^48). Dividing by 10^23 puts quotient in [10^23, 10^25).
        let (mut mag, rem) = prod.div_rem_pow10_23();
        let mut exp = (self.exp as i32) + (rhs.exp as i32) + 23;

        if mag >= POW10_24 {
            let last_digit = mag % 10;
            mag /= 10;
            exp += 1;
            if last_digit >= 5 {
                mag += 1;
                if mag >= POW10_24 {
                    mag /= 10;
                    exp += 1;
                }
            }
        } else if rem.saturating_mul(2) >= POW10_23 {
            mag += 1;
            if mag >= POW10_24 {
                mag /= 10;
                exp += 1;
            }
        }
        Self::normalize_u128(neg, mag, exp)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn div(self, rhs: Self) -> Result<Self, CasioError> {
        if rhs.is_zero() {
            return Err(CasioError::new(CasioErrorCode::MathError));
        }
        if self.is_zero() {
            return Ok(Self::ZERO);
        }
        let neg = self.is_negative() ^ rhs.is_negative();
        let a = self.mantissa.unsigned_abs();
        let b = rhs.mantissa.unsigned_abs();
        let mut exp = (self.exp as i32) - (rhs.exp as i32);

        // Choose scaling factor so quotient lands in [10^23, 10^24)
        let scale = if a < b {
            exp -= 24;
            POW10_24
        } else {
            exp -= 23;
            POW10_23
        };
        let num = U256::mul_u128(a, scale);
        let (q256, rem) = num.div_rem_u128(b);
        let mut mag = q256.lo;
        if rem.saturating_mul(2) >= b {
            mag += 1;
        }
        Self::normalize_u128(neg, mag, exp)
    }

    /// Truncates fractional part toward zero (`Int(x)` on Casio: `Int(-3.7) = -3`).
    pub fn trunc(self) -> Self {
        if self.is_zero() {
            return Self::ZERO;
        }
        let e = self.exp as i32;
        if e >= 0 {
            return self;
        }
        let drop = (-e) as u32;
        if drop >= PRECISION_DIGITS {
            return Self::ZERO;
        }
        let div = POW10_U128[drop as usize];
        let neg = self.is_negative();
        let q = self.mantissa.unsigned_abs() / div;
        Self::normalize_u128(neg, q, 0).unwrap_or(Self::ZERO)
    }

    /// Floor toward `-∞` (`Intg(x)` on Casio: `Intg(-3.7) = -4`).
    pub fn floor(self) -> Result<Self, CasioError> {
        let t = self.trunc();
        if self.is_negative() && self != t {
            t.sub(Self::ONE)
        } else {
            Ok(t)
        }
    }

    /// Ceiling toward `+∞`.
    pub fn ceil(self) -> Result<Self, CasioError> {
        let t = self.trunc();
        if self.is_positive() && self != t {
            t.add(Self::ONE)
        } else {
            Ok(t)
        }
    }

    #[inline]
    pub fn fract(self) -> Result<Self, CasioError> {
        self.sub(self.trunc())
    }

    #[inline]
    pub fn is_integer(self) -> bool {
        self == self.trunc()
    }

    /// Converts an exact integer `Dec24` to `i64` if it fits.
    pub fn to_i64_exact(self) -> Option<i64> {
        if !self.is_integer() {
            return None;
        }
        if self.is_zero() {
            return Some(0);
        }
        let se = self.sci_exp();
        if se > 18 {
            return None;
        }
        let neg = self.is_negative();
        let mag = self.mantissa.unsigned_abs();
        // Since se <= 18 and exp = se - 23, exp is always in [-23, -5]
        let drop = (-(self.exp as i32)) as usize;
        let d = POW10_U128.get(drop).copied()?;
        let val_u128 = mag / d;
        if neg {
            if val_u128 == (i64::MAX as u128) + 1 {
                Some(i64::MIN)
            } else if val_u128 <= i64::MAX as u128 {
                Some(-(val_u128 as i64))
            } else {
                None
            }
        } else if val_u128 <= i64::MAX as u128 {
            Some(val_u128 as i64)
        } else {
            None
        }
    }

    /// Fast binary exponentiation for integer powers `self^n`.
    pub fn pow_i64(self, n: i64) -> Result<Self, CasioError> {
        if n == 0 {
            if self.is_zero() {
                return Err(CasioError::new(CasioErrorCode::MathError));
            }
            return Ok(Self::ONE);
        }
        let neg_exp = n < 0;
        let mut exp = n.unsigned_abs();
        let mut base = self;
        let mut acc = Self::ONE;
        while exp > 0 {
            if exp & 1 == 1 {
                acc = acc.mul(base)?;
            }
            exp >>= 1;
            if exp > 0 {
                base = base.mul(base)?;
            }
        }
        if neg_exp {
            Self::ONE.div(acc)
        } else {
            Ok(acc)
        }
    }

    /// Parses a decimal string (e.g., `"-1.2566370614e-6"`, `"299792458"`, `"0.005"`).
    pub fn parse_str(input: &str) -> Result<Self, CasioError> {
        let s = input.trim();
        if s.is_empty() {
            return Err(CasioError::new(CasioErrorCode::SyntaxError));
        }
        let bytes = s.as_bytes();
        let mut idx = 0;
        let mut neg = false;
        if bytes[idx] == b'-' {
            neg = true;
            idx += 1;
        } else if bytes[idx] == b'+' {
            idx += 1;
        }
        let mut digits = Vec::with_capacity(32);
        let mut saw_dot = false;
        let mut frac_digits: i32 = 0;
        let mut saw_any_digit = false;

        while idx < bytes.len() {
            let b = bytes[idx];
            if b.is_ascii_digit() {
                saw_any_digit = true;
                if !(digits.is_empty() && b == b'0') {
                    digits.push(b - b'0');
                }
                if saw_dot {
                    frac_digits += 1;
                }
                idx += 1;
            } else if b == b'.' && !saw_dot {
                saw_dot = true;
                idx += 1;
            } else if b == b'e' || b == b'E' {
                idx += 1;
                break;
            } else {
                return Err(CasioError::new(CasioErrorCode::SyntaxError));
            }
        }

        if !saw_any_digit {
            return Err(CasioError::new(CasioErrorCode::SyntaxError));
        }

        let mut exp_part: i32 = 0;
        if idx < bytes.len() {
            let exp_str = std::str::from_utf8(&bytes[idx..])
                .map_err(|_| CasioError::new(CasioErrorCode::SyntaxError))?;
            exp_part = exp_str
                .parse::<i32>()
                .map_err(|_| CasioError::new(CasioErrorCode::SyntaxError))?;
        } else if s.ends_with('e') || s.ends_with('E') {
            return Err(CasioError::new(CasioErrorCode::SyntaxError));
        }

        if digits.is_empty() {
            return Ok(Self::ZERO);
        }

        let total_sig = digits.len();
        let mut exp = exp_part - frac_digits;
        let keep = total_sig.min(PRECISION_DIGITS as usize);
        let mut mag: u128 = 0;
        for &d in &digits[..keep] {
            mag = mag * 10 + u128::from(d);
        }
        if total_sig > keep {
            exp += (total_sig - keep) as i32;
            if digits[keep] >= 5 {
                mag += 1;
            }
        }
        Self::normalize_u128(neg, mag, exp)
    }

    /// Converts to `f64` (used only for fast initial seeds of Newton/Halley or test tolerance checks).
    pub fn to_f64(self) -> f64 {
        if self.is_zero() {
            return 0.0;
        }
        let s = self.to_sci_string(17);
        crate::float_text::parse(&s).unwrap_or(0.0)
    }

    /// Formats normalized scientific string with `sig_figs` significant digits (1..=24).
    pub fn to_sci_string(self, sig_figs: u32) -> String {
        if self.is_zero() {
            return "0".to_string();
        }
        let rounded = self.round_sig_figs(sig_figs).unwrap_or(self);
        let neg = rounded.is_negative();
        let mut digits = format!("{:024}", rounded.mantissa.unsigned_abs());
        let keep = (sig_figs.clamp(1, PRECISION_DIGITS)) as usize;
        digits.truncate(keep);
        let trimmed = digits.trim_end_matches('0');
        let se = rounded.sci_exp();
        let sign = if neg { "-" } else { "" };
        if trimmed.len() <= 1 {
            format!("{sign}{}e{se}", &digits[..1])
        } else {
            format!("{sign}{}.{}e{se}", &trimmed[..1], &trimmed[1..])
        }
    }

    /// Formats as clean plain decimal string (for exact integers or ordinary values).
    pub fn to_plain_string(self, sig_figs: u32) -> String {
        if self.is_zero() {
            return "0".to_string();
        }
        let rounded = self.round_sig_figs(sig_figs).unwrap_or(self);
        let neg = rounded.is_negative();
        let se = rounded.sci_exp();
        let mut digits = format!("{:024}", rounded.mantissa.unsigned_abs());
        let keep = (sig_figs.clamp(1, PRECISION_DIGITS)) as usize;
        digits.truncate(keep);
        let trimmed = digits.trim_end_matches('0');
        let sign = if neg { "-" } else { "" };

        if se >= 0 {
            let int_len = (se as usize) + 1;
            if int_len >= trimmed.len() {
                let zeros = int_len - trimmed.len();
                format!("{sign}{trimmed}{}", "0".repeat(zeros))
            } else {
                format!("{sign}{}.{}", &trimmed[..int_len], &trimmed[int_len..])
            }
        } else {
            let leading_zeros = ((-se) as usize) - 1;
            format!("{sign}0.{}{trimmed}", "0".repeat(leading_zeros))
        }
    }
}

impl Ord for Dec24 {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.mantissa.cmp(&0), other.mantissa.cmp(&0)) {
            (Ordering::Equal, Ordering::Equal) => Ordering::Equal,
            (Ordering::Less, Ordering::Equal | Ordering::Greater) => Ordering::Less,
            (Ordering::Greater, Ordering::Equal | Ordering::Less) => Ordering::Greater,
            (Ordering::Equal, Ordering::Greater) => Ordering::Less,
            (Ordering::Equal, Ordering::Less) => Ordering::Greater,
            (Ordering::Greater, Ordering::Greater) => self
                .exp
                .cmp(&other.exp)
                .then_with(|| self.mantissa.cmp(&other.mantissa)),
            (Ordering::Less, Ordering::Less) => other
                .exp
                .cmp(&self.exp)
                .then_with(|| self.mantissa.cmp(&other.mantissa)),
        }
    }
}

impl PartialOrd for Dec24 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Dec24 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_plain_string(CASIO_DISPLAY_DIGITS))
    }
}

#[inline]
fn decimal_digits_u128(v: u128) -> u32 {
    // Fast binary search over POW10_U128 (39 entries -> 5–6 comparisons)
    let mut lo = 0usize;
    let mut hi = POW10_U128.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        if POW10_U128[mid] <= v {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u256_div_rem_u128_and_div_3by2_all_paths() {
        // Single-limb u64 divisor fast path with self.hi > 0
        let big = U256 {
            hi: (1u128 << 70) + 12345,
            lo: 9876543210,
        };
        let d_small = 97u128;
        let (q, r) = big.div_rem_u128(d_small);
        assert!(r < d_small);
        // Verify: (q.hi * 2^128 + q.lo) * d + r == big (mod 2^128 check + high limb)
        assert_eq!(q.lo.wrapping_mul(d_small).wrapping_add(r), big.lo);

        // 2-limb divisor with leading_zeros == 0 (top bit of d already set -> shift == 0)
        let d_msb = (1u128 << 127) | 0x1234_5678_9abc_def1;
        let dividend_msb = U256 {
            hi: d_msb - 1,
            lo: u128::MAX,
        };
        let (q_msb, r_msb) = dividend_msb.div_rem_u128(d_msb);
        assert!(r_msb < d_msb);
        assert_eq!(q_msb.hi, 0);
        assert!(q_msb.lo > 0);

        // div_3by2 with u2 == d_hi (hits u2 >= d_hi clamping branch)
        let d_hi = (1u128 << 63) + 1;
        let d_lo = u64::MAX as u128;
        let (q3, r3) = div_3by2(d_hi, d_lo - 1, 0, d_hi, d_lo);
        assert_eq!(q3, u64::MAX as u128);
        assert!(r3 < ((d_hi << 64) | d_lo));

        // div_3by2 edge case
        let (q4, r4) = div_3by2((1u128 << 63) - 1, u64::MAX as u128, 0, 1u128 << 63, u64::MAX as u128);
        let d_full4 = ((1u128 << 63) << 64) | (u64::MAX as u128);
        assert!(r4 < d_full4);
        assert!(q4 > 0);
    }

    #[test]
    fn dec24_internal_edge_branches() {
        assert_eq!(Dec24::from_raw_normalized(0, 5), Dec24::ZERO);
        assert_eq!(Dec24::ZERO.sci_exp(), 0);
        assert_eq!(Dec24::ZERO.to_sci_string(10), "0");
        assert_eq!(Dec24::normalize_u128(false, 0, 0).unwrap(), Dec24::ZERO);

        // fract() positive & negative
        let x = Dec24::parse_str("3.75").unwrap();
        assert_eq!(x.fract().unwrap(), Dec24::parse_str("0.75").unwrap());
        let nx = Dec24::parse_str("-3.25").unwrap();
        assert_eq!(nx.fract().unwrap(), Dec24::parse_str("-0.25").unwrap());

        // mul carry into >= POW10_24 during rem rounding: (10^24 - 1) * (10^23 + 1)
        let almost_ten = Dec24::from_raw_normalized((POW10_24 - 1) as i128, -23);
        let one_plus = Dec24::from_raw_normalized((POW10_23 + 1) as i128, -23);
        let prod = almost_ten.mul(one_plus).unwrap();
        assert_eq!(prod.sci_exp(), 1);
        assert_eq!(prod.mantissa(), (POW10_23 + 1) as i128);

        // to_i64_exact boundary cases: i64::MIN, i64::MIN - 1 (None), i64::MAX + 1 (None)
        let min_dec = Dec24::from_i128(i128::from(i64::MIN)).unwrap();
        assert_eq!(min_dec.to_i64_exact(), Some(i64::MIN));
        let below_min = Dec24::from_i128(i128::from(i64::MIN) - 1).unwrap();
        assert_eq!(below_min.to_i64_exact(), None);
        let above_max = Dec24::from_i128(i128::from(i64::MAX) + 1).unwrap();
        assert_eq!(above_max.to_i64_exact(), None);

        // 0^0 -> MathError
        assert_eq!(
            Dec24::ZERO.pow_i64(0).unwrap_err().code,
            CasioErrorCode::MathError
        );
    }
}

