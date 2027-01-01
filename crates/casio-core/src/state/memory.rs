//! Persistent & mode-scoped memory store for Casio fx-580VN X.
//!
//! Covers: `Ans`, `PreAns` (Calculate only), 9 variables (`A–F, x, y, z`), independent
//! memory `M`, `MatA–MatD` + `MatAns`, `VctA–VctD` + `VctAns`, Statistics table,
//! Distribution list, Table functions `f(x)`/`g(x)`, calculation history, and Base-N state.

use crate::types::{BaseNRadix, MatSlot, VarSlot, VctSlot};

/// Placeholder scalar value until M1 replaces the payload with `Dec24` + `ExactForm`.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredScalar {
    pub re: String,
    pub im: String,
}

impl Default for StoredScalar {
    fn default() -> Self {
        Self::zero()
    }
}

impl StoredScalar {
    pub fn zero() -> Self {
        Self {
            re: "0".to_string(),
            im: "0".to_string(),
        }
    }

    pub fn real(val: impl Into<String>) -> Self {
        Self {
            re: val.into(),
            im: "0".to_string(),
        }
    }

    pub fn complex(re: impl Into<String>, im: impl Into<String>) -> Self {
        Self {
            re: re.into(),
            im: im.into(),
        }
    }

    pub fn is_zero(&self) -> bool {
        (self.re == "0" || self.re == "-0") && (self.im == "0" || self.im == "-0")
    }

    pub fn is_complex(&self) -> bool {
        self.im != "0" && self.im != "-0"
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
pub struct StatRow {
    pub x: String,
    pub y: Option<String>,
    pub freq: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HistoryEntry {
    pub expression: String,
    pub result_display: String,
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
    pub stat_rows: Vec<StatRow>,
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
