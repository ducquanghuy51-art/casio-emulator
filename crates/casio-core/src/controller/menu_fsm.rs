//! Finite State Machine (FSM) screen states for Casio fx-580VN X interactive navigation:
//! `MENU`, `SETUP`, `OPTN`, `RESET`, `SOLVE`, `Matrix`, `Vector`, `Statistics`, `Distribution`,
//! `Table`, `Equation/Func`, `Inequality`, `Verify`, `Ratio`, multi-screen results & error screens.

use crate::controller::editor::ExprEditor;
use crate::modes::m06_statistics::StatType;
use crate::modes::m07_distribution::DistType;
use crate::modes::m10_inequality::IneqOp;
use crate::modes::m12_ratio::RatioType;
use crate::types::{CasioErrorCode, MatSlot, VarSlot, VctSlot};

/// Sub-menu kinds opened from `SHIFT + MENU` (`SETUP`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupSubKind {
    InputOutput,
    AngleUnit,
    NumberFormat,
    NumberFormatFix,
    NumberFormatSci,
    NumberFormatNorm,
    EngineerSymbol,
    FractionResult,
    ComplexFormat,
    StatFreq,
    EqnComplexRoots,
    TableMode,
    RecurringDec,
    DecimalMark,
    DigitSeparator,
    MultiLineFont,
    Language,
}

/// Sub-menu kinds opened from `OPTN` in `Calculate` mode (`1: Hyperbolic`, `2: Angle Unit`, `3: Engineer Symbol`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcOptnSubKind {
    Hyperbolic,
    AngleUnit,
    EngineerSymbol { page: u8 },
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScreenState {
    /// Standard expression input & evaluation screen (`Calculate`, `Complex`, `Base-N`, `Matrix` calc, `Vector` calc, `Verify`).
    NormalInput,
    /// `KEY_MENU` 12-mode grid (`1..9`, `A..C`).
    MainMenu,
    /// `SHIFT + MENU` 4-page `SETUP` menu.
    SetupMenu { page: u8 },
    /// `SHIFT + MENU` sub-menu selecting a concrete option.
    SetupSubMenu { kind: SetupSubKind },
    /// `SHIFT + 9` `RESET` menu (`1: Setup`, `2: Memory`, `3: Init All`).
    ResetMenu { pending_confirm: Option<u8> },
    /// Context-sensitive `OPTN` menu returning to `return_to` screen if cancelled.
    OptnMenu { page: u8, return_to: Box<ScreenState> },
    /// `Calculate` mode `OPTN` sub-menu (`Hyperbolic`, `Angle Unit`, `Engineer Symbol`).
    CalcOptnSub {
        kind: CalcOptnSubKind,
        return_to: Box<ScreenState>,
    },
    /// `SHIFT + 7` (`CONST`) scientific constants menu (4 categories, 47 CODATA 2014 constants).
    ConstMenu { category: Option<u8>, page: u8 },
    /// `SHIFT + 8` (`CONV`) metric conversions menu (4 categories, 40 NIST SP 811 pairs).
    ConvMenu { category: Option<u8>, page: u8 },
    /// `SHIFT + STO` (`RCL`) variable memory recall overview screen.
    RecallScreen,

    /// `CALC` interactive variable evaluation prompt.
    CalcPrompt {
        expression: String,
        vars: Vec<VarSlot>,
        idx: usize,
        values: Vec<String>,
        cell_editor: ExprEditor,
    },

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

impl ScreenState {
    /// Stable symbolic screen identifier for UI shell rendering & JSON serialization.
    pub const fn screen_name(&self) -> &'static str {
        match self {
            Self::NormalInput => "NormalInput",
            Self::MainMenu => "MainMenu",
            Self::SetupMenu { .. } => "SetupMenu",
            Self::SetupSubMenu { .. } => "SetupSubMenu",
            Self::ResetMenu { .. } => "ResetMenu",
            Self::OptnMenu { .. } => "OptnMenu",
            Self::CalcOptnSub { .. } => "CalcOptnSub",
            Self::ConstMenu { .. } => "ConstMenu",
            Self::ConvMenu { .. } => "ConvMenu",
            Self::RecallScreen => "RecallScreen",
            Self::CalcPrompt { .. } => "CalcPrompt",
            Self::SolvePrompt { .. } => "SolvePrompt",
            Self::MatrixSelectSlot { .. } => "MatrixSelectSlot",
            Self::MatrixSelectRows { .. } => "MatrixSelectRows",
            Self::MatrixSelectCols { .. } => "MatrixSelectCols",
            Self::MatrixGrid { .. } => "MatrixGrid",
            Self::VectorSelectSlot { .. } => "VectorSelectSlot",
            Self::VectorSelectDim { .. } => "VectorSelectDim",
            Self::VectorGrid { .. } => "VectorGrid",
            Self::StatSelectType { .. } => "StatSelectType",
            Self::StatTable { .. } => "StatTable",
            Self::DistSelectType { .. } => "DistSelectType",
            Self::DistListOrVar { .. } => "DistListOrVar",
            Self::DistListEditor { .. } => "DistListEditor",
            Self::DistParamForm { .. } => "DistParamForm",
            Self::TableInputFx { .. } => "TableInputFx",
            Self::TableInputGx { .. } => "TableInputGx",
            Self::TableRangeForm { .. } => "TableRangeForm",
            Self::EqnSelectType => "EqnSelectType",
            Self::EqnSimulSelectN => "EqnSimulSelectN",
            Self::EqnSimulGrid { .. } => "EqnSimulGrid",
            Self::EqnPolySelectDeg => "EqnPolySelectDeg",
            Self::EqnPolyGrid { .. } => "EqnPolyGrid",
            Self::IneqSelectDeg => "IneqSelectDeg",
            Self::IneqSelectOp { .. } => "IneqSelectOp",
            Self::IneqGrid { .. } => "IneqGrid",
            Self::RatioSelectType => "RatioSelectType",
            Self::RatioGrid { .. } => "RatioGrid",
            Self::MultiScreenResult { .. } => "MultiScreenResult",
            Self::ErrorScreen { .. } => "ErrorScreen",
        }
    }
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
