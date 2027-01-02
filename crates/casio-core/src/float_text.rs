//! `f64` to and from decimal text, digit for digit what `std` gives.
//!
//! `std` carries tables of powers of ten that do not compress: about 20 KB of the gzipped WASM.
//! Here the powers are built on a small big integer when they are needed. Only JSON and the seeds
//! of iterations use `f64`; results are `Dec24`.

use std::cmp::Ordering;

/// Unsigned integer, 32-bit limbs, lowest first, no zero limb on top.
struct Big(Vec<u32>);

impl Big {
    fn new(v: u64) -> Self {
        let mut out = Self(vec![v as u32, (v >> 32) as u32]);
        out.trim();
        out
    }

    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    fn mul_add(&mut self, factor: u32, add: u32) {
        let mut carry = u64::from(add);
        for limb in &mut self.0 {
            carry += u64::from(*limb) * u64::from(factor);
            *limb = carry as u32;
            carry >>= 32;
        }
        if carry > 0 {
            self.0.push(carry as u32);
        }
    }

    fn mul_pow5(&mut self, mut n: u32) {
        while n >= 13 {
            self.mul_add(1_220_703_125, 0);
            n -= 13;
        }
        self.mul_add(5u32.pow(n), 0);
    }

    fn shl(&mut self, bits: u32) {
        self.mul_add(1 << (bits % 32), 0);
        if !self.0.is_empty() {
            let zeros = std::iter::repeat_n(0, (bits / 32) as usize);
            self.0.splice(0..0, zeros);
        }
    }

    fn bits(&self) -> i32 {
        self.0
            .last()
            .map_or(0, |top| self.0.len() as i32 * 32 - top.leading_zeros() as i32)
    }

    fn cmp(&self, other: &Self) -> Ordering {
        (self.0.len().cmp(&other.0.len()))
            .then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }

    /// Needs `self >= other`.
    fn sub(&mut self, other: &Self) {
        let mut borrow = 0i64;
        for (i, limb) in self.0.iter_mut().enumerate() {
            borrow += i64::from(*limb) - i64::from(other.0.get(i).copied().unwrap_or(0));
            *limb = borrow as u32;
            borrow >>= 32;
        }
        self.trim();
    }

    fn add(&mut self, other: &Self) {
        self.0.resize(self.0.len().max(other.0.len()), 0);
        let mut carry = 0u64;
        for (i, limb) in self.0.iter_mut().enumerate() {
            carry += u64::from(*limb) + u64::from(other.0.get(i).copied().unwrap_or(0));
            *limb = carry as u32;
            carry >>= 32;
        }
        if carry > 0 {
            self.0.push(carry as u32);
        }
    }
}

/// `10^n`, exact for `n <= 22`.
fn pow10(n: u32) -> f64 {
    (0..n).fold(1.0, |p, _| p * 10.0)
}

/// Nearest `f64` to `digits * 10^exp` (ties to even); `digits` are ASCII digits.
pub fn from_digits(digits: &[u8], exp: i64) -> f64 {
    /// More digits than any point halfway between two `f64` has.
    const MAX_DIGITS: usize = 800;

    let start = digits.iter().position(|&d| d != b'0').unwrap_or(digits.len());
    let end = digits.iter().rposition(|&d| d != b'0').map_or(start, |i| i + 1);
    let mut exp = exp.saturating_add((digits.len() - end) as i64);
    let digits = &digits[start..end];
    let magnitude = exp.saturating_add(digits.len() as i64);
    if digits.is_empty() || magnitude < -330 {
        return 0.0;
    }
    if magnitude > 310 {
        return f64::INFINITY;
    }
    let small = || digits.iter().fold(0u64, |m, d| m * 10 + u64::from(d - b'0'));
    if digits.len() <= 15 && exp.abs() <= 22 {
        let (m, p) = (small() as f64, pow10(exp.unsigned_abs() as u32));
        return if exp < 0 { m / p } else { m * p };
    }
    if digits.len() <= 19 && (-27..0).contains(&exp) {
        // The 17 digits of a `Dec24`: m * 2^shift / 5^n fits in 128 bits.
        let (m, pow5) = (u128::from(small()), 5u128.pow(exp.unsigned_abs() as u32));
        let shift = m.leading_zeros() as i32;
        let (q, rest) = ((m << shift) / pow5, (m << shift) % pow5);
        let extra = 75 - q.leading_zeros();
        let below = q << (128 - extra);
        let mantissa = (q >> extra) as u64;
        let half = 1u128 << 127;
        let up = below > half || (below == half && (rest > 0 || mantissa % 2 == 1));
        let field = (52 + extra as i32 - shift + exp as i32 + 1022) as u64;
        return f64::from_bits((field << 52) + mantissa + u64::from(up));
    }

    let mut num = Big(Vec::new());
    for chunk in digits[..digits.len().min(MAX_DIGITS)].chunks(9) {
        let value = chunk.iter().fold(0, |v, d| v * 10 + u32::from(d - b'0'));
        num.mul_add(10u32.pow(chunk.len() as u32), value);
    }
    if digits.len() > MAX_DIGITS {
        exp += (digits.len() - MAX_DIGITS) as i64 - 1;
        num.mul_add(10, 1);
    }

    // num * 2^binary_exp / den, then den <= num < 2 * den.
    let mut den = Big::new(1);
    let side = if exp < 0 { &mut den } else { &mut num };
    side.mul_pow5(exp.unsigned_abs() as u32);
    let mut shift = num.bits() - den.bits();
    let side = if shift < 0 { &mut num } else { &mut den };
    side.shl(shift.unsigned_abs());
    if num.cmp(&den) == Ordering::Less {
        num.mul_add(2, 0);
        shift -= 1;
    }
    let binary_exp = exp as i32 + shift;

    let keep = (binary_exp + 1075).clamp(0, 53);
    let mut mantissa = 0u64;
    for _ in 0..keep {
        let bit = num.cmp(&den) != Ordering::Less;
        if bit {
            num.sub(&den);
        }
        num.mul_add(2, 0);
        mantissa = mantissa * 2 + u64::from(bit);
    }
    if keep > 0 || binary_exp == -1075 {
        // The next bit is the half; `num` holds twice the remainder.
        mantissa += match num.cmp(&den) {
            Ordering::Less => 0,
            Ordering::Equal => mantissa & 1,
            Ordering::Greater => 1,
        };
    }
    // Adding the mantissa to the exponent field carries into it, up to infinity.
    let field = (binary_exp + 1022).max(0) as u64;
    if field >= 0x7FE {
        return f64::INFINITY;
    }
    f64::from_bits((field << 52) + mantissa)
}

/// Value of a JSON number or of `Dec24::to_sci_string`: `-12.5e-7`.
pub fn parse(s: &str) -> Option<f64> {
    let (s, negative) = match s.strip_prefix('-') {
        Some(rest) => (rest, true),
        None => (s, false),
    };
    let (number, exp) = match s.find(['e', 'E']) {
        // An exponent too long for i64 is as good as infinite.
        Some(i) => {
            let text = &s[i + 1..];
            let digits = text.trim_start_matches(['+', '-']);
            if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let size = digits.parse::<i64>().unwrap_or(i64::MAX);
            (&s[..i], if text.starts_with('-') { -size } else { size })
        }
        None => (s, 0),
    };
    let (whole, fraction) = number.split_once('.').unwrap_or((number, ""));
    let digits = [whole, fraction].concat();
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let v = from_digits(digits.as_bytes(), exp.saturating_sub(fraction.len() as i64));
    Some(if negative { -v } else { v })
}

/// ASCII digits `d1 d2 ...` and `point` with `v = 0.d1d2... * 10^point`, for finite `v > 0`.
/// Without `count`, the shortest digits that read back as `v`; with it, that many rounded digits.
fn to_digits(v: f64, count: Option<usize>) -> (Vec<u8>, i32) {
    let bits = v.to_bits();
    let field = (bits >> 52) as i32;
    let fraction = bits & ((1 << 52) - 1);
    let (mantissa, exp) = if field == 0 {
        (fraction, -1074)
    } else {
        (fraction | 1 << 52, field - 1075)
    };
    let even = mantissa % 2 == 0;
    let narrow = fraction == 0 && field > 1;
    if count.is_none() && (-127..=0).contains(&exp) {
        // v = num / 2^shift: the first number of decimal places that gets within half a gap.
        let shift = exp.unsigned_abs();
        for places in 0..=22 {
            let pow10 = 10u128.pow(places);
            let num = u128::from(mantissa) * pow10;
            let down = num >> shift;
            let rest = num - (down << shift);
            let q = down + u128::from(rest >= (1u128 << shift) - rest);
            let miss = 2 * num.abs_diff(q << shift);
            let close = if narrow {
                miss == 0 && q < 1_000_000_000_000_000
            } else {
                miss < pow10 || (miss == pow10 && even)
            };
            if close && q > 0 {
                let text = (q as u64).to_string();
                let digits = text.trim_end_matches('0').as_bytes().to_vec();
                return (digits, text.len() as i32 - places as i32);
            }
        }
    }

    // Steele and White: v = num / den, half-gaps to the neighbours low / den and high / den.
    let (up, down) = (exp.max(0) as u32, (-exp).max(0) as u32);
    let mut num = Big::new(mantissa);
    num.shl(up + 2);
    let mut den = Big::new(1);
    den.shl(down + 2);
    let mut low = Big::new(if narrow { 1 } else { 2 });
    low.shl(up);
    let mut high = Big::new(2);
    high.shl(up);

    let mut point = v.log10().floor() as i32;
    for side in [&mut num, &mut low, &mut high] {
        side.mul_pow5((-point).max(0) as u32);
        side.shl((-point).max(0) as u32);
    }
    den.mul_pow5(point.max(0) as u32);
    den.shl(point.max(0) as u32);
    // `reaches(a, b)`: a is over b, or on it when the neighbours round to v.
    let reaches = |a: &Big, b: &Big| match a.cmp(b) {
        Ordering::Greater => true,
        Ordering::Equal => even,
        Ordering::Less => false,
    };
    let too_big = |num: &mut Big, high: &Big, den: &Big| match count {
        None => {
            num.add(high);
            let over = reaches(num, den);
            num.sub(high);
            over
        }
        Some(_) => num.cmp(den) != Ordering::Less,
    };
    // `log10` may be off by one: settle on 0.1 <= v / 10^point < 1, the upper gap included.
    while too_big(&mut num, &high, &den) {
        den.mul_add(10, 0);
        point += 1;
    }

    let mut digits = Vec::with_capacity(17);
    loop {
        for side in [&mut num, &mut low, &mut high] {
            side.mul_add(10, 0);
        }
        let mut digit = b'0';
        while num.cmp(&den) != Ordering::Less {
            num.sub(&den);
            digit += 1;
        }
        if digits.is_empty() && digit == b'0' && !too_big(&mut num, &high, &den) {
            point -= 1;
            continue;
        }
        digits.push(digit);
        let (stop_low, stop_high) = match count {
            None => (reaches(&low, &num), too_big(&mut num, &high, &den)),
            Some(n) => (digits.len() >= n, digits.len() >= n),
        };
        if stop_low || stop_high {
            num.mul_add(2, 0);
            let half = num.cmp(&den);
            let tie = count.is_none() || (digit - b'0') % 2 == 1;
            if stop_high && (!stop_low || half == Ordering::Greater || (half == Ordering::Equal && tie))
            {
                // Round up: 1.99 -> 2.
                while digits.last() == Some(&b'9') {
                    digits.pop();
                }
                match digits.last_mut() {
                    Some(d) => *d += 1,
                    None => {
                        digits.push(b'1');
                        point += 1;
                    }
                }
            }
            return (digits, point);
        }
    }
}

/// `format!("{v}")`: the shortest text that reads back as `v`, never with an exponent.
pub fn shortest(v: f64) -> String {
    let mut out = String::new();
    if v.is_sign_negative() {
        out.push('-');
    }
    if v == 0.0 {
        out.push('0');
        return out;
    }
    let (digits, point) = to_digits(v.abs(), None);
    if point <= 0 {
        out.push_str("0.");
    }
    out.extend(std::iter::repeat_n('0', (-point).max(0) as usize));
    for (i, &d) in digits.iter().enumerate() {
        if point > 0 && i == point as usize {
            out.push('.');
        }
        out.push(char::from(d));
    }
    out.extend(std::iter::repeat_n(
        '0',
        (point.max(0) as usize).saturating_sub(digits.len()),
    ));
    out
}

/// `v` rounded to 16 digits, as `format!("{v:.15e}")` writes it, for finite `v`.
pub fn sci16(v: f64) -> String {
    if v == 0.0 {
        return "0e0".to_string();
    }
    let (digits, point) = to_digits(v.abs(), Some(16));
    let sign = if v < 0.0 { "-" } else { "" };
    let digits = String::from_utf8_lossy(&digits);
    format!("{sign}{digits}e{}", point - digits.len() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(v: f64) {
        let text = format!("{v}");
        assert_eq!(shortest(v), text, "{:#x}", v.to_bits());
        for s in [&text, &format!("{v:e}"), &format!("{v:.25e}"), &format!("{v:.800}")] {
            assert_eq!(parse(s).map(f64::to_bits), Some(s.parse::<f64>().unwrap().to_bits()), "{s}");
        }
        if v != 0.0 {
            let exact = format!("{v:.15e}");
            let (digits, exp) = exact.split_once('e').unwrap();
            let ours = sci16(v);
            let (our_digits, our_exp) = ours.split_once('e').unwrap();
            // A carry may have dropped zeros at the end.
            let kept = our_digits.trim_start_matches('-').len() as i32;
            assert_eq!(our_exp.parse::<i32>().unwrap() + kept - 1, exp.parse::<i32>().unwrap());
            assert_eq!(our_digits.trim_end_matches('0'), digits.replace('.', "").trim_end_matches('0'));
        }
    }

    #[test]
    fn same_text_as_std() {
        for v in [
            0.0, -0.0, 0.1, 0.5, -2.5, 1e15, 1e16, 1e22, 1e23, 123e-9, 9.5e-5, 1.0 / 3.0,
            f64::MAX, f64::MIN_POSITIVE, 5e-324, 9_007_199_254_740_993.0,
        ] {
            check(v);
        }
        for e in -1074..1024 {
            let v = f64::from_bits(if e < -1022 { 1 << (e + 1074) } else { ((e + 1023) as u64) << 52 });
            check(v);
            check(f64::from_bits(v.to_bits() - 1));
            check(f64::from_bits(v.to_bits() + 1));
        }
        for odd in (1..1 << 21).step_by(if cfg!(debug_assertions) { 1022 } else { 2 }) {
            check(f64::from(odd) / 131_072.0); // 17 digits that end in 5
        }
        // xorshift: every bit pattern, then decimals like those of the calculator.
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        let rounds = std::env::var("FLOAT_TEXT_ROUNDS").map_or(3_000, |n| n.parse().unwrap());
        for _ in 0..rounds {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let v = f64::from_bits(seed);
            if v.is_finite() {
                check(v);
            }
            check((seed >> 32) as f64 / pow10((seed % 20) as u32));
            let s = format!("{}.{:019}e{}", seed % 10, seed, (seed >> 5) % 640);
            let down = s.replace('e', "e-");
            for s in [s, down] {
                assert_eq!(parse(&s), Some(s.parse().unwrap()), "{s}");
            }
        }
    }

    #[test]
    fn halfway_and_out_of_range() {
        for s in [
            "9007199254740993", "9007199254740995", "9007199254740993.00000000000000000001",
            "2.4703282292062327e-324", "2.4703282292062328e-324", "2.2250738585072011e-308",
            "1.7976931348623158e308", "1.7976931348623159e308", "1e309", "1e-400", "0e99999",
            "1e99999999999999999999", "1e-99999999999999999999", "0.000e-5", "00012.50",
        ] {
            assert_eq!(parse(s), Some(s.parse().unwrap()), "{s}");
        }
        let half = format!("{:.1100}", f64::from_bits(1) / 1.0);
        let just_over = format!("{}1", half.trim_end_matches('0'));
        assert_eq!(parse(&just_over), Some(just_over.parse().unwrap()));
        for s in ["", "-", ".", "1e", "1e+", "x", "1.2.3", "1e5x"] {
            assert_eq!(parse(s), None, "{s}");
        }
    }
}
