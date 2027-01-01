//! Deterministic seedable PRNG (`SplitMix64`) for Casio `Ran#` and `RanInt#(a, b)`.
//!
//! Guarantees 100% reproducibility across runs and across Native/WASM targets when seeded.

use crate::kernel::dec24::Dec24;
use crate::kernel::domain_guard;
use crate::kernel::exact_rational::ExactRational;
use crate::kernel::exact_surd::RealValue;
use crate::types::CasioError;

#[derive(Debug, Clone)]
pub struct SeedableRng {
    state: u64,
}

impl SeedableRng {
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub const fn seed(&self) -> u64 {
        self.state
    }

    pub fn reseed(&mut self, seed: u64) {
        self.state = seed;
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Casio `Ran#`: generates a 3-decimal-place pseudo-random number in `0.000 ..= 0.999`
    /// (`k / 1000` for `k in 0..1000`).
    pub fn ran_hash(&mut self) -> Result<RealValue, CasioError> {
        let k = (self.next_u64() % 1000) as i128;
        match ExactRational::new(k, 1000) {
            Some(r) => RealValue::from_rational(r),
            None => Ok(RealValue::from_dec(Dec24::from_i128_exp(k, -3)?)),
        }
    }

    /// Casio `RanInt#(a, b)`: uniform integer in `[a, b]` inclusive (`a < b`, `|a|, |b| < 10^10`).
    pub fn ran_int(&mut self, a: Dec24, b: Dec24) -> Result<RealValue, CasioError> {
        let (ai, bi) = domain_guard::check_ran_int_domain(a, b)?;
        let span = (bi - ai) as u64 + 1;
        let offset = self.next_u64() % span;
        Ok(RealValue::from_int(ai + (offset as i64)))
    }
}
