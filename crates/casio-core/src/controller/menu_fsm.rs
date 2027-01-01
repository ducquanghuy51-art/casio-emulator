//! Finite State Machine (FSM) screen states for Casio fx-580VN X interactive navigation:
//! `MENU`, `SETUP`, `OPTN`, `RESET`, `SOLVE`, `Matrix`, `Vector`, `Statistics`, `Distribution`,
//! `Table`, `Equation/Func`, `Inequality`, `Verify`, `Ratio`, multi-screen results & error screens.

use crate::controller::editor::ExprEditor;
use crate::modes::m06_statistics::StatType;
use crate::modes::m07_distribution::DistType;
use crate::modes::m10_inequality::IneqOp;
use crate::modes::m12_ratio::RatioType;
use crate::types::{CasioErrorCode, MatSlot, VarSlot, VctSlot};

#[derive(Debug, Clone, PartialEq)]
pub enum ScreenState {
    /// Standard expression input & evaluation screen (`Calculate`, `Complex`, `Base-N`, `Matrix` calc, `Vector` calc, `Verify`).
    NormalInput,
    /// `KEY_MENU` 12-mode grid (`1..9`, `A..C`).
    MainMenu,
    /// `SHIFT + MENU` 4-page `SETUP` menu.
    SetupMenu { page: u8 },
    /// `SHIFT + 9` `RESET` menu (`1: Setup`, `2: Memory`, `3: Init All`).
    ResetMenu { pending_confirm: Option<u8> },
    /// Context-sensitive `OPTN` menu returning to `return_to` screen if cancelled.
    OptnMenu { page: u8, return_to: Box<ScreenState> },

    /// `SHIFT + CALC` (`SOLVE`) seed prompt for `equation` targeting `target`.
    SolvePrompt {
        equation: String,
        target: VarSlot,
        seed_committed: bool,
        seed_value: String,
        cell_editor: ExprEditor,
    },

    // --- Mode 4: Matrix interactive wizards ---
    MatrixSelectSlot { edit_existing: bool },
    MatrixSelectRows { slot: MatSlot },
    MatrixSelectCols { slot: MatSlot, rows: u8 },
    MatrixGrid {
        slot: MatSlot,
        rows: u8,
        cols: u8,
        cells: Vec<String>,
        cursor: usize,
        cell_editor: ExprEditor,
    },

    // --- Mode 5: Vector interactive wizards ---
    VectorSelectSlot { edit_existing: bool },
    VectorSelectDim { slot: VctSlot },
    VectorGrid {
        slot: VctSlot,
        dim: u8,
        cells: Vec<String>,
        cursor: usize,
        cell_editor: ExprEditor,
    },

    // --- Mode 6: Statistics interactive wizards ---
    StatSelectType { page: u8 },
    StatTable {
        stat_type: StatType,
        /// Dynamic rows: `(x, y, freq)`.
        rows: Vec<(String, String, String)>,
        row_idx: usize,
        col_idx: usize, // 0 = x, 1 = y (if 2-var), 2 = freq (if freq_on)
        cell_editor: ExprEditor,
    },

    // --- Mode 7: Distribution interactive wizards ---
    DistSelectType { page: u8 },
    DistListOrVar { dist_type: DistType },
    DistListEditor {
        dist_type: DistType,
        items: Vec<String>,
        cell_editor: ExprEditor,
    },
    DistParamForm {
        dist_type: DistType,
        x_list: Option<Vec<String>>,
        field_names: Vec<&'static str>,
        values: Vec<String>,
        idx: usize,
        committed_all: bool,
        cell_editor: ExprEditor,
    },

    // --- Mode 8: Table interactive wizards ---
    TableInputFx { editor: ExprEditor },
    TableInputGx { fx: String, editor: ExprEditor },
    TableRangeForm {
        fx: String,
        gx: Option<String>,
        values: [String; 3], // Start, End, Step
        idx: usize,
        committed_all: bool,
        cell_editor: ExprEditor,
    },

    // --- Mode 9: Equation/Func interactive wizards ---
    EqnSelectType,
    EqnSimulSelectN,
    EqnSimulGrid {
        unknowns: usize,
        cells: Vec<String>, // unknowns * (unknowns + 1)
        idx: usize,
        committed_all: bool,
        cell_editor: ExprEditor,
    },
    EqnPolySelectDeg,
    EqnPolyGrid {
        degree: usize,
        cells: Vec<String>, // degree + 1
        idx: usize,
        committed_all: bool,
        cell_editor: ExprEditor,
    },

    // --- Mode A: Inequality interactive wizards ---
    IneqSelectDeg,
    IneqSelectOp { degree: usize },
    IneqGrid {
        degree: usize,
        op: IneqOp,
        cells: Vec<String>, // degree + 1
        idx: usize,
        committed_all: bool,
        cell_editor: ExprEditor,
    },

    // --- Mode C: Ratio interactive wizards ---
    RatioSelectType,
    RatioGrid {
        ratio_type: RatioType,
        cells: [String; 3], // (A, B, D) or (A, B, C)
        idx: usize,
        committed_all: bool,
        cell_editor: ExprEditor,
    },

    /// Multi-screen scrollable output (`Solve`, `Simul`, `Poly`, `1-Var`, `Regression`, `Dist List`, `Table`).
    MultiScreenResult {
        screens: Vec<String>,
        index: usize,
        primary_decimal: Option<f64>,
    },

    /// Hardware error screen (`Math ERROR`, `Syntax ERROR`, `Stack ERROR`, etc.) with cursor jump span.
    ErrorScreen {
        code: CasioErrorCode,
        span: Option<(usize, usize)>,
    },
}

/// Returns the default entry screen when switching into `mode` via `KEY_MENU`.
pub fn initial_screen_for_mode(mode: crate::types::CalcMode) -> ScreenState {
    match mode {
        crate::types::CalcMode::Calculate
        | crate::types::CalcMode::Complex
        | crate::types::CalcMode::BaseN
        | crate::types::CalcMode::Verify => ScreenState::NormalInput,
        crate::types::CalcMode::Matrix => ScreenState::MatrixSelectSlot {
            edit_existing: false,
        },
        crate::types::CalcMode::Vector => ScreenState::VectorSelectSlot {
            edit_existing: false,
        },
        crate::types::CalcMode::Statistics => ScreenState::StatSelectType { page: 0 },
        crate::types::CalcMode::Distribution => ScreenState::DistSelectType { page: 0 },
        crate::types::CalcMode::Table => ScreenState::TableInputFx {
            editor: ExprEditor::new(),
        },
        crate::types::CalcMode::Equation => ScreenState::EqnSelectType,
        crate::types::CalcMode::Inequality => ScreenState::IneqSelectDeg,
        crate::types::CalcMode::Ratio => ScreenState::RatioSelectType,
    }
}
