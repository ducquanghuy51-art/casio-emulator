//! Token definitions for the Casio fx-580VN X expression lexer.

use crate::types::{AngleUnit, MatSlot, VarSlot, VctSlot};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    /// Ordinary numeric literal (`123`, `0.5`, `3.14`).
    Number(String),
    /// Scientific literal `2E3`, `1E-60`, `1.5×10^3` — binds atomically (tighter than `÷`!).
    SciLiteral(String),
    /// Recurring decimal literal `0.(3)`, `1.2(34)` -> `(int_part, non_repeat, repeat)`.
    Recurring {
        int_part: String,
        non_repeat: String,
        repeat: String,
    },
    /// Sexagesimal literal `2°20'30"` -> `(deg, min, sec)`.
    Sexagesimal {
        deg: String,
        min: String,
        sec: String,
    },
    /// Built-in math constants `π`, Euler `e`, and imaginary unit `i`.
    Pi,
    EulerE,
    ImagI,
    /// SSOT scientific constant `CONST(symbol)` (47 CODATA 2014 constants).
    ConstRef(String),
    /// SSOT metric conversion postfix `CONV(code)` (Level 6).
    ConvOp(String),
    /// Memory variable (`A–F`, `x`, `y`, `z`), `M`, `Ans`, `PreAns`.
    Var(VarSlot),
    MemM,
    Ans,
    PreAns,
    /// Matrix & Vector slots (`MatA..MatD`, `MatAns`, `VctA..VctD`, `VctAns`).
    Mat(MatSlot),
    MatAns,
    Vct(VctSlot),
    VctAns,
    /// Result of the statistical data (`Σx²`, `x̄`, `n`, `a`), known only in Statistics.
    Stat(&'static str),
    /// Postfix `x̂`, `ŷ`, `x̂₁`, `x̂₂`, `▸t` (Level 6).
    StatEstimate(&'static str),
    /// Prefix function name (followed by `(`): `sin`, `cos`, `√`, `ln`, `Pol`, `integrate`, etc.
    Func(String),

    // Binary / unary operators
    Plus,
    Minus,
    Mul,         // explicit × or *
    ImplicitMul, // auto-inserted at Level 7 (higher than ÷ Level 10!)
    Div,         // ÷
    FracSlash,   // / (fraction bar at Level 4 or division; exact rational preservation)
    FracMark,    // ⌟ (linear fraction `7⌟3` and mixed fraction `2⌟1⌟3`, Level 4)
    DivRem,      // ÷R (Euclidean division with remainder, Level 10)
    Pow,         // ^ (Level 3)
    NPr,         // P (Level 8)
    NCr,         // C (Level 8)
    RootInfix,   // ˣ√ (Level 3, `LineI` form of the n-th root)
    PolarAngle,  // ∠ (Level 8, Complex polar coordinate)
    DotProd,     // • (Level 9, Vector dot product — higher than × Level 10!)

    // Postfix operators (Level 3 & output-format overrides)
    Bang,                      // !
    Percent,                   // %
    Square,                    // ²
    Cube,                      // ³
    Reciprocal,                // ⁻¹
    AngleOverride(AngleUnit),  // °, r, g
    EngPrefix(i32),            // SI prefix power of 10: f(-15)..E(18)
    ToPolar,                   // ▶r∠θ
    ToRect,                    // ▶a+bi

    // Punctuation & statement separators
    LParen,
    RParen,
    Comma,
    Colon,  // : multi-statement separator
    Assign, // = (used in CALC assignment and SOLVE equation)
    Eof,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
}

impl Token {
    pub const fn new(kind: TokenKind, start: usize, end: usize) -> Self {
        Self { kind, start, end }
    }
}
