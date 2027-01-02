//! Core domain types locked to Casio fx-580VN X hardware & SSOT specifications.

use std::fmt;

/// All 10 official Casio fx-580VN X error codes (verified against `error-codes.json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CasioErrorCode {
    MathError,
    StackError,
    SyntaxError,
    ArgumentError,
    DimensionError,
    VariableError,
    CannotSolve,
    RangeError,
    TimeOut,
    InsufficientMem,
}

impl CasioErrorCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MathError => "Math ERROR",
            Self::StackError => "Stack ERROR",
            Self::SyntaxError => "Syntax ERROR",
            Self::ArgumentError => "Argument ERROR",
            Self::DimensionError => "Dimension ERROR",
            Self::VariableError => "Variable ERROR",
            Self::CannotSolve => "Cannot Solve",
            Self::RangeError => "Range ERROR",
            Self::TimeOut => "Time Out",
            Self::InsufficientMem => "Insufficient MEM",
        }
    }

    pub fn from_str_code(s: &str) -> Option<Self> {
        match s {
            "Math ERROR" => Some(Self::MathError),
            "Stack ERROR" => Some(Self::StackError),
            "Syntax ERROR" => Some(Self::SyntaxError),
            "Argument ERROR" => Some(Self::ArgumentError),
            "Dimension ERROR" => Some(Self::DimensionError),
            "Variable ERROR" => Some(Self::VariableError),
            "Cannot Solve" => Some(Self::CannotSolve),
            "Range ERROR" => Some(Self::RangeError),
            "Time Out" => Some(Self::TimeOut),
            "Insufficient MEM" => Some(Self::InsufficientMem),
            _ => None,
        }
    }
}

impl fmt::Display for CasioErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Structured engine error carrying an optional byte/token span for `[◀]`/`[▶]` cursor jump.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorInfo {
    pub code: CasioErrorCode,
    pub span: Option<(usize, usize)>,
    pub detail: Option<String>,
}

/// One pointer wide: every `?` copies it, which was a large part of the WASM code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CasioError(Box<ErrorInfo>);

impl CasioError {
    #[cold]
    #[inline(never)]
    fn build(code: CasioErrorCode, span: Option<(usize, usize)>, detail: Option<String>) -> Self {
        Self(Box::new(ErrorInfo { code, span, detail }))
    }

    pub fn new(code: CasioErrorCode) -> Self {
        Self::build(code, None, None)
    }

    pub fn with_span(code: CasioErrorCode, start: usize, end: usize) -> Self {
        Self::build(code, Some((start, end)), None)
    }

    pub fn with_detail(code: CasioErrorCode, detail: impl Into<String>) -> Self {
        Self::build(code, None, Some(detail.into()))
    }
}

impl std::ops::Deref for CasioError {
    type Target = ErrorInfo;

    fn deref(&self) -> &ErrorInfo {
        &self.0
    }
}

impl std::ops::DerefMut for CasioError {
    fn deref_mut(&mut self) -> &mut ErrorInfo {
        &mut self.0
    }
}

impl fmt::Display for CasioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.detail {
            Some(d) => write!(f, "{}: {d}", self.code),
            None => write!(f, "{}", self.code),
        }
    }
}

impl std::error::Error for CasioError {}

/// Strictly locked 12 Casio fx-580VN X `MENU` modes (`1..9`, `A..C`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CalcMode {
    Calculate,
    Complex,
    BaseN,
    Matrix,
    Vector,
    Statistics,
    Distribution,
    Table,
    Equation,
    Inequality,
    Verify,
    Ratio,
}

impl CalcMode {
    pub const ALL: [CalcMode; 12] = [
        Self::Calculate,
        Self::Complex,
        Self::BaseN,
        Self::Matrix,
        Self::Vector,
        Self::Statistics,
        Self::Distribution,
        Self::Table,
        Self::Equation,
        Self::Inequality,
        Self::Verify,
        Self::Ratio,
    ];

    pub const fn mode_id(self) -> &'static str {
        match self {
            Self::Calculate => "MODE_1_CALCULATE",
            Self::Complex => "MODE_2_COMPLEX",
            Self::BaseN => "MODE_3_BASE_N",
            Self::Matrix => "MODE_4_MATRIX",
            Self::Vector => "MODE_5_VECTOR",
            Self::Statistics => "MODE_6_STATISTICS",
            Self::Distribution => "MODE_7_DISTRIBUTION",
            Self::Table => "MODE_8_TABLE",
            Self::Equation => "MODE_9_EQUATION_FUNC",
            Self::Inequality => "MODE_A_INEQUALITY",
            Self::Verify => "MODE_B_VERIFY",
            Self::Ratio => "MODE_C_RATIO",
        }
    }

    pub const fn menu_code(self) -> &'static str {
        match self {
            Self::Calculate => "1",
            Self::Complex => "2",
            Self::BaseN => "3",
            Self::Matrix => "4",
            Self::Vector => "5",
            Self::Statistics => "6",
            Self::Distribution => "7",
            Self::Table => "8",
            Self::Equation => "9",
            Self::Inequality => "A",
            Self::Verify => "B",
            Self::Ratio => "C",
        }
    }

    pub const fn conformance_name(self) -> &'static str {
        match self {
            Self::Calculate => "Calculate",
            Self::Complex => "Complex",
            Self::BaseN => "Base-N",
            Self::Matrix => "Matrix",
            Self::Vector => "Vector",
            Self::Statistics => "Statistics",
            Self::Distribution => "Distribution",
            Self::Table => "Table",
            Self::Equation => "Equation",
            Self::Inequality => "Inequality",
            Self::Verify => "Verify",
            Self::Ratio => "Ratio",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "1" | "Calculate" | "MODE_1_CALCULATE" => Some(Self::Calculate),
            "2" | "Complex" | "MODE_2_COMPLEX" => Some(Self::Complex),
            "3" | "Base-N" | "MODE_3_BASE_N" => Some(Self::BaseN),
            "4" | "Matrix" | "MODE_4_MATRIX" => Some(Self::Matrix),
            "5" | "Vector" | "MODE_5_VECTOR" => Some(Self::Vector),
            "6" | "Statistics" | "MODE_6_STATISTICS" => Some(Self::Statistics),
            "7" | "Distribution" | "MODE_7_DISTRIBUTION" => Some(Self::Distribution),
            "8" | "Table" | "MODE_8_TABLE" => Some(Self::Table),
            "9" | "Equation" | "Equation/Func" | "MODE_9_EQUATION_FUNC" => Some(Self::Equation),
            "A" | "a" | "Inequality" | "MODE_A_INEQUALITY" => Some(Self::Inequality),
            "B" | "b" | "Verify" | "MODE_B_VERIFY" => Some(Self::Verify),
            "C" | "c" | "Ratio" | "MODE_C_RATIO" => Some(Self::Ratio),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputOutputFormat {
    MathIMathO,
    MathIDecimalO,
    LineILineO,
    LineIDecimalO,
}

impl InputOutputFormat {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "MathI/MathO" => Some(Self::MathIMathO),
            "MathI/DecimalO" => Some(Self::MathIDecimalO),
            "LineI/LineO" => Some(Self::LineILineO),
            "LineI/DecimalO" => Some(Self::LineIDecimalO),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MathIMathO => "MathI/MathO",
            Self::MathIDecimalO => "MathI/DecimalO",
            Self::LineILineO => "LineI/LineO",
            Self::LineIDecimalO => "LineI/DecimalO",
        }
    }

    pub const fn is_math_input(self) -> bool {
        matches!(self, Self::MathIMathO | Self::MathIDecimalO)
    }

    pub const fn is_math_output(self) -> bool {
        matches!(self, Self::MathIMathO)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngleUnit {
    Degree,
    Radian,
    Gradian,
}

impl AngleUnit {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Deg" | "DEG" | "Degree" => Some(Self::Degree),
            "Rad" | "RAD" | "Radian" => Some(Self::Radian),
            "Gra" | "GRA" | "Gradian" => Some(Self::Gradian),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Degree => "Degree",
            Self::Radian => "Radian",
            Self::Gradian => "Gradian",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberFormat {
    Fix(u8),
    Sci(u8),
    Norm1,
    Norm2,
}

impl NumberFormat {
    pub fn parse(s: &str) -> Option<Self> {
        let trimmed = s.trim();
        if trimmed == "Norm 1" || trimmed == "Norm1" {
            return Some(Self::Norm1);
        }
        if trimmed == "Norm 2" || trimmed == "Norm2" {
            return Some(Self::Norm2);
        }
        if let Some(rest) = trimmed.strip_prefix("Fix") {
            let n = rest.trim().parse::<u8>().ok()?;
            if n <= 9 {
                return Some(Self::Fix(n));
            }
        }
        if let Some(rest) = trimmed.strip_prefix("Sci") {
            let n = rest.trim().parse::<u8>().ok()?;
            if n <= 9 {
                return Some(Self::Sci(n));
            }
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FractionResult {
    Improper, // d/c (default)
    Mixed,    // ab/c
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComplexFormat {
    Rectangular, // a+bi (default)
    Polar,       // r∠θ
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableMode {
    SingleFx,    // f(x), max 45 rows
    DualFxGx,    // f(x), g(x), max 30 rows (default)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecimalMark {
    Dot,   // '.' decimal, ',' separator (default)
    Comma, // ',' decimal, ';' separator
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiLineFont {
    Normal,
    Small,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiLanguage {
    English,
    Vietnamese,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseNRadix {
    Dec,
    Hex,
    Bin,
    Oct,
}

impl BaseNRadix {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "DEC" | "Dec" | "dec" => Some(Self::Dec),
            "HEX" | "Hex" | "hex" => Some(Self::Hex),
            "BIN" | "Bin" | "bin" => Some(Self::Bin),
            "OCT" | "Oct" | "oct" => Some(Self::Oct),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dec => "DEC",
            Self::Hex => "HEX",
            Self::Bin => "BIN",
            Self::Oct => "OCT",
        }
    }
}

/// 9 general scalar variable slots on Casio fx-580VN X (`A..F, x, y, z`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VarSlot {
    A = 0,
    B = 1,
    C = 2,
    D = 3,
    E = 4,
    F = 5,
    X = 6,
    Y = 7,
    Z = 8,
}

impl VarSlot {
    pub const ALL: [Self; 9] = [
        Self::A, Self::B, Self::C, Self::D, Self::E, Self::F, Self::X, Self::Y, Self::Z,
    ];
    pub const COUNT: usize = 9;

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "A" => Some(Self::A),
            "B" => Some(Self::B),
            "C" => Some(Self::C),
            "D" => Some(Self::D),
            "E" => Some(Self::E),
            "F" => Some(Self::F),
            "x" | "X" => Some(Self::X),
            "y" | "Y" => Some(Self::Y),
            "z" | "Z" => Some(Self::Z),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::E => "E",
            Self::F => "F",
            Self::X => "x",
            Self::Y => "y",
            Self::Z => "z",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MatSlot {
    MatA = 0,
    MatB = 1,
    MatC = 2,
    MatD = 3,
}

impl MatSlot {
    pub const COUNT: usize = 4;

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "MatA" => Some(Self::MatA),
            "MatB" => Some(Self::MatB),
            "MatC" => Some(Self::MatC),
            "MatD" => Some(Self::MatD),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::MatA => "MatA",
            Self::MatB => "MatB",
            Self::MatC => "MatC",
            Self::MatD => "MatD",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VctSlot {
    VctA = 0,
    VctB = 1,
    VctC = 2,
    VctD = 3,
}

impl VctSlot {
    pub const COUNT: usize = 4;

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "VctA" => Some(Self::VctA),
            "VctB" => Some(Self::VctB),
            "VctC" => Some(Self::VctC),
            "VctD" => Some(Self::VctD),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::VctA => "VctA",
            Self::VctB => "VctB",
            Self::VctC => "VctC",
            Self::VctD => "VctD",
        }
    }
}

/// All 17 official LCD status indicators (verified against `status-indicators.json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusIndicatorId {
    Shift,
    Alpha,
    Mem,
    Sto,
    Deg,
    Rad,
    Gra,
    Fix,
    Sci,
    Math,
    EngSym,
    ComplexRect,
    ComplexPolar,
    Disp,
    ScrollV,
    ScrollH,
    Verify,
}

impl StatusIndicatorId {
    pub const fn ssot_id(self) -> &'static str {
        match self {
            Self::Shift => "IND_SHIFT",
            Self::Alpha => "IND_ALPHA",
            Self::Mem => "IND_MEM",
            Self::Sto => "IND_STO",
            Self::Deg => "IND_DEG",
            Self::Rad => "IND_RAD",
            Self::Gra => "IND_GRA",
            Self::Fix => "IND_FIX",
            Self::Sci => "IND_SCI",
            Self::Math => "IND_MATH",
            Self::EngSym => "IND_ENG_SYM",
            Self::ComplexRect => "IND_COMPLEX_RECT",
            Self::ComplexPolar => "IND_COMPLEX_POLAR",
            Self::Disp => "IND_DISP",
            Self::ScrollV => "IND_SCROLL_V",
            Self::ScrollH => "IND_SCROLL_H",
            Self::Verify => "IND_VERIFY",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScrollFlags {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
}

/// What the current screen contains, for shells that draw it instead of printing `output_lines`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScreenView {
    /// `MENU` grid with the highlighted mode (`1`–`C`).
    Menu { selected: &'static str },
    /// Menus, type lists and "Select 2~4" questions.
    List(ListView),
    /// `RESET` confirmation and result, `Contrast`.
    Dialog {
        name: &'static str,
        step: &'static str,
        target: &'static str,
    },
    /// Variable table of `RECALL`.
    Recall { vars: Vec<(&'static str, String)> },
    /// Expression entry. `prefix` is fixed text before it (`f(𝑥)=`), `mode_label` the name at the
    /// bottom right while nothing has been typed.
    Input {
        prefix: &'static str,
        mode_label: Vec<&'static str>,
        /// Statistics: the calculations above the line and their results.
        transcript: Vec<(String, String)>,
    },
    /// Question of `CALC` and `SOLVE`: a variable below the expression.
    Prompt {
        expression: String,
        name: &'static str,
        value: String,
        /// Caret position inside `value` while it is being typed.
        cursor: Option<usize>,
    },
    /// Solution of `SOLVE` with the check `L-R`.
    Solved {
        expression: String,
        name: &'static str,
        value: String,
        residual: String,
    },
    /// Cells with one highlighted: editors, forms, tables.
    Cells(CellsView),
    /// One value below a heading, such as a root of an equation.
    Result {
        heading: Vec<String>,
        text: String,
        /// Steps of 8 pixels that `RIGHT` has moved a value wider than the screen.
        pan: usize,
    },
    /// Labelled values in small characters: statistics, regression.
    Values {
        layout: ValuesLayout,
        heading: Option<String>,
        rows: Vec<(String, String)>,
        page: usize,
        pages: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValuesLayout {
    /// Two columns without a heading.
    Plain,
    /// Coefficients below the regression formula.
    Formula,
    /// End points below the form of a solution set, values at the right edge.
    Bounds,
}

impl ValuesLayout {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Formula => "formula",
            Self::Bounds => "bounds",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellsLayout {
    /// Square brackets, title `MatA=`. Vectors are one column.
    Matrix,
    /// Ruled columns with headings in `labels`; `title` stands to the right of them.
    Table,
    /// One value per line after its label.
    Form,
    /// One equation per row, right-hand side in the last column.
    Simul,
    /// Coefficients from the highest power down, three on a line. `labels` is the relation sign.
    Poly,
    /// `title` is the proportion, `A:B=X:D`.
    Ratio,
}

impl CellsLayout {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Matrix => "matrix",
            Self::Table => "table",
            Self::Form => "form",
            Self::Simul => "simul",
            Self::Poly => "poly",
            Self::Ratio => "ratio",
        }
    }
}

/// The part of a grid that is on the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellsView {
    pub layout: CellsLayout,
    pub title: String,
    pub labels: Vec<&'static str>,
    /// Text that fits the cells: at most six characters, cut off without rounding.
    pub cells: Vec<Vec<String>>,
    /// Rows scrolled off above the first one in `cells`.
    pub start: usize,
    /// Whether more rows follow the last one in `cells`.
    pub more: bool,
    /// Highlighted cell, counted within `cells`.
    pub row: usize,
    pub col: usize,
    /// Highlighted value in full.
    pub value: String,
    /// Text being typed and the caret position in it.
    pub typing: Option<(String, usize)>,
}

impl CellsView {
    /// The grid in plain text, the highlighted cell in brackets.
    pub fn lines(&self) -> Vec<String> {
        let form = self.layout == CellsLayout::Form;
        let title = (!self.title.is_empty()).then(|| self.title.clone());
        let labels = (!form && !self.labels.is_empty()).then(|| self.labels.join("  "));
        let rows = self.cells.iter().enumerate().map(|(r, row)| {
            let mark = |(c, text): (usize, &String)| {
                if (r, c) == (self.row, self.col) {
                    format!("[{text}]")
                } else {
                    text.clone()
                }
            };
            let cells: Vec<String> = row.iter().enumerate().map(mark).collect();
            match self.labels.get(r).filter(|_| form) {
                Some(label) => format!("{label} = {}", cells.join("  ")),
                None => cells.join("  "),
            }
        });
        title.into_iter().chain(labels).chain(rows).collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ListView {
    /// Lines of cells; every cell is ready to draw (`3:MatA`).
    pub rows: Vec<Vec<String>>,
    /// Cells on a full line.
    pub columns: usize,
    /// Small 6×9 characters (`CONST`, `CONV` submenus).
    pub small: bool,
    pub page: usize,
    pub pages: usize,
    /// `LEFT` returns to the previous list.
    pub can_go_back: bool,
    /// Question on the last line (`Fix:Select 0~9`).
    pub prompt: Option<&'static str>,
}

/// Pure headless display frame returned to any UI shell (CLI, Web/WASM, Flutter, Native).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualDisplayFrame {
    pub mode: CalcMode,
    pub indicators: Vec<StatusIndicatorId>,
    pub input_line: String,
    pub output_lines: Vec<String>,
    pub cursor_index: usize,
    pub error_code: Option<CasioErrorCode>,
    pub scroll: ScrollFlags,
    /// `None` for screens that only have text so far.
    pub view: Option<ScreenView>,
}

/// How a line of text is split into elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineSyntax {
    /// `√(2)`, `(1)/(2)`… are templates.
    Math,
    Linear,
    /// `A`–`F` are digits.
    BaseN,
}

/// Written between a digit and the letter `E` or `e` when the letter is not the exponent mark of
/// `2E3`. It has no width.
pub const INVISIBLE_TIMES: char = '\u{2062}';

/// Written in front of a parenthesis that was never typed. The parser needs it, the LCD does not show
/// it: the `)` of a parenthesis left open in a box of a template, and the pair around a fraction with a
/// power.
pub const IMPLIED_PARENTHESIS: char = '\u{2063}';

/// What key `×10ˣ` types. After a digit the line has `E` instead, as in `2E3`.
pub const EXPONENT_MARK: &str = "ᴇ";

/// The 11 engineer symbols in `OPTN` › Engineer Symbol order, with their power of ten. The calculator
/// writes them bold, which keeps `𝐌` (mega) and `𝐄` (exa) apart from the variables `M` and `E`.
pub const ENGINEER_SYMBOLS: [(char, i32); 11] = [
    ('𝐦', -3),
    ('𝛍', -6),
    ('𝐧', -9),
    ('𝐩', -12),
    ('𝐟', -15),
    ('𝐤', 3),
    ('𝐌', 6),
    ('𝐆', 9),
    ('𝐓', 12),
    ('𝐏', 15),
    ('𝐄', 18),
];

pub fn engineer_symbol_exp(symbol: char) -> Option<i32> {
    ENGINEER_SYMBOLS.iter().find(|(c, _)| *c == symbol).map(|&(_, e)| e)
}

/// Suffix for `×10^exp` when Engineer Symbol is On: `""` for 10^0, `None` when no symbol exists.
pub fn engineer_symbol_suffix(exp: i32) -> Option<String> {
    if exp == 0 {
        return Some(String::new());
    }
    ENGINEER_SYMBOLS.iter().find(|(_, e)| *e == exp).map(|(c, _)| c.to_string())
}
