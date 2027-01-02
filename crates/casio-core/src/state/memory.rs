//! Persistent & mode-scoped memory store for Casio fx-580VN X.
//!
//! Covers: `Ans`, `PreAns` (Calculate only), 9 variables (`A–F, x, y, z`), independent
//! memory `M`, `MatA–MatD` + `MatAns`, `VctA–VctD` + `VctAns`, Statistics table,
//! Distribution list, Table functions `f(x)`/`g(x)`, calculation history, and Base-N state.

use crate::kernel::dec24::Dec24;
use crate::kernel::exact_rational::ExactRational;
use crate::kernel::exact_surd::{ExactSurd, ExactValue, RealValue, SurdTerm};
use crate::modes::m06_statistics::StatType;
use crate::types::{BaseNRadix, CasioError, MatSlot, VarSlot, VctSlot};

/// Exact form kept with a stored number. The `RECALL` screen of the manual (p. 49) prints `√(2)`,
/// `1⌟3` and `2°15'18"`, and π as `3.14159265`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoredForm {
    Decimal,
    Fraction(ExactRational),
    /// `(c₁√r₁ + c₂√r₂)/den`; the second term is missing when its coefficient is 0.
    Root { terms: [SurdTerm; 2], den: i128 },
    Sexagesimal,
}

/// Stack-only scalar value stored in Casio fx-580VN X memory (`Ans`, `PreAns`, `M`, `A–F`, `x–z`).
/// Uses `Dec24` directly (`Copy`, zero heap allocation, zero string parsing on variable read hot paths).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoredScalar {
    pub re: Dec24,
    pub im: Dec24,
    pub form: StoredForm,
}

impl Default for StoredScalar {
    fn default() -> Self {
        Self::ZERO
    }
}

impl StoredScalar {
    pub const ZERO: Self = Self {
        re: Dec24::ZERO,
        im: Dec24::ZERO,
        form: StoredForm::Decimal,
    };

    pub const fn zero() -> Self {
        Self::ZERO
    }

    pub const fn from_dec(re: Dec24) -> Self {
        Self { re, im: Dec24::ZERO, form: StoredForm::Decimal }
    }

    /// A result with its fraction or root.
    pub fn from_real(value: &RealValue) -> Result<Self, CasioError> {
        let none = SurdTerm { coeff: 0, radicand: 1 };
        let form = match &value.exact {
            Some(ExactValue::Rational(r)) => StoredForm::Fraction(*r),
            Some(ExactValue::Surd(s)) => StoredForm::Root {
                terms: [*s.terms.first().unwrap_or(&none), *s.terms.get(1).unwrap_or(&none)],
                den: s.den,
            },
            Some(ExactValue::PiMultiple(_)) | None => StoredForm::Decimal,
        };
        Ok(Self { re: value.dec.round_casio_15()?, im: Dec24::ZERO, form })
    }

    /// The fraction or root kept with the number.
    pub fn exact(&self) -> Option<ExactValue> {
        match self.form {
            StoredForm::Fraction(r) => Some(ExactValue::Rational(r)),
            StoredForm::Root { terms, den } => Some(ExactValue::Surd(ExactSurd {
                terms: terms.into_iter().filter(|term| term.coeff != 0).collect(),
                den,
            })),
            StoredForm::Decimal | StoredForm::Sexagesimal => None,
        }
    }

    pub const fn is_fraction(&self) -> bool {
        matches!(self.form, StoredForm::Fraction(r) if !r.is_integer())
    }

    pub const fn from_complex_dec(re: Dec24, im: Dec24) -> Self {
        Self { re, im, form: StoredForm::Decimal }
    }

    /// Parses a decimal string into a real `StoredScalar` (used for JSON/test initialization).
    pub fn real(val: impl AsRef<str>) -> Self {
        let re = Dec24::parse_str(val.as_ref()).unwrap_or(Dec24::ZERO);
        Self::from_dec(re)
    }

    /// Parses decimal strings into a complex `StoredScalar`.
    pub fn complex(re: impl AsRef<str>, im: impl AsRef<str>) -> Self {
        let r = Dec24::parse_str(re.as_ref()).unwrap_or(Dec24::ZERO);
        let i = Dec24::parse_str(im.as_ref()).unwrap_or(Dec24::ZERO);
        Self::from_complex_dec(r, i)
    }

    pub fn re_string(&self) -> String {
        self.re.to_plain_string(15)
    }

    pub fn im_string(&self) -> String {
        self.im.to_plain_string(15)
    }

    pub const fn is_zero(&self) -> bool {
        self.re.is_zero() && self.im.is_zero()
    }

    pub const fn is_complex(&self) -> bool {
        !self.im.is_zero()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatrixData {
    pub rows: u8,
    pub cols: u8,
    pub entries: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VectorData {
    pub dim: u8,
    pub entries: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HistoryEntry {
    pub expression: String,
    pub result_display: String,
    /// Real value of the result, for the keys that rewrite it.
    pub value: Option<RealValue>,
    /// `Ans` after this calculation.
    pub answer: StoredScalar,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MemoryStore {
    pub ans: StoredScalar,
    pub pre_ans: StoredScalar,
    pub vars: [StoredScalar; VarSlot::COUNT],
    pub independent_m: StoredScalar,
    pub matrices: [Option<MatrixData>; MatSlot::COUNT],
    pub mat_ans: Option<MatrixData>,
    pub vectors: [Option<VectorData>; VctSlot::COUNT],
    pub vct_ans: Option<VectorData>,
    /// Chosen in `Select Type`; `None` until then.
    pub stat_type: Option<StatType>,
    /// Statistics editor rows `(x, y, freq)`.
    pub stat_rows: Vec<(String, String, String)>,
    pub dist_list: Vec<String>,
    pub table_fx: Option<String>,
    pub table_gx: Option<String>,
    pub history: Vec<HistoryEntry>,
    pub base_n_radix: BaseNRadix,
    pub base_n_ans: i32,
    pub rng_seed: u64,
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryStore {
    pub fn new() -> Self {
        Self {
            ans: StoredScalar::zero(),
            pre_ans: StoredScalar::zero(),
            vars: std::array::from_fn(|_| StoredScalar::zero()),
            independent_m: StoredScalar::zero(),
            matrices: std::array::from_fn(|_| None),
            mat_ans: None,
            vectors: std::array::from_fn(|_| None),
            vct_ans: None,
            stat_type: None,
            stat_rows: Vec::new(),
            dist_list: Vec::new(),
            table_fx: None,
            table_gx: None,
            history: Vec::new(),
            base_n_radix: BaseNRadix::Dec,
            base_n_ans: 0,
            rng_seed: 0x580F_580F_1234_5678,
        }
    }

    pub fn get_var(&self, slot: VarSlot) -> &StoredScalar {
        &self.vars[slot as usize]
    }

    pub fn set_var(&mut self, slot: VarSlot, val: StoredScalar) {
        self.vars[slot as usize] = val;
    }

    /// Updates `PreAns <- Ans` and `Ans <- new_ans` (in Calculate mode).
    pub fn push_ans_calculate(&mut self, new_ans: StoredScalar) {
        let prev = std::mem::replace(&mut self.ans, new_ans);
        self.pre_ans = prev;
    }

    pub fn get_matrix(&self, slot: MatSlot) -> Option<&MatrixData> {
        self.matrices[slot as usize].as_ref()
    }

    pub fn set_matrix(&mut self, slot: MatSlot, data: MatrixData) {
        self.matrices[slot as usize] = Some(data);
    }

    pub fn get_vector(&self, slot: VctSlot) -> Option<&VectorData> {
        self.vectors[slot as usize].as_ref()
    }

    pub fn set_vector(&mut self, slot: VctSlot, data: VectorData) {
        self.vectors[slot as usize] = Some(data);
    }

    pub fn clear_matrices(&mut self) {
        self.matrices.fill(None);
        self.mat_ans = None;
    }

    pub fn clear_vectors(&mut self) {
        self.vectors.fill(None);
        self.vct_ans = None;
    }

    pub fn clear_statistics(&mut self) {
        self.stat_type = None;
        self.stat_rows.clear();
    }

    pub fn clear_distribution(&mut self) {
        self.dist_list.clear();
    }

    pub fn clear_table(&mut self) {
        self.table_fx = None;
        self.table_gx = None;
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    /// Implements `SHIFT + 9 -> 2: Memory` (preserves SETUP, clears variables/M/Ans/mode data).
    pub fn clear_all_memory(&mut self) {
        let seed = self.rng_seed;
        *self = Self::new();
        self.rng_seed = seed;
    }
}
