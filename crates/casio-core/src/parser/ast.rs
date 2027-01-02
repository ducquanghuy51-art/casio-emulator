//! Flat Arena AST (zero recursive heap `Box`es — cache-friendly for Native & WASM).

use crate::types::{AngleUnit, MatSlot, VarSlot, VctSlot};

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct ExprId(pub usize);

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum UnaryOp {
    Neg,
    Pos,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    ImplicitMul,
    Div,
    Frac,
    DivRem,
    Pow,
    NPr,
    NCr,
    PolarAngle,
    DotProd,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum PostfixOp {
    Factorial,
    Percent,
    Square,
    Cube,
    Reciprocal,
    AngleOverride(AngleUnit),
    EngPrefix(i32),
    ToPolar,
    ToRect,
    /// `x̂`, `ŷ`, `x̂₁`, `x̂₂`, `▸t`.
    StatEstimate(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprNode {
    Number {
        raw: String,
        is_sci_literal: bool,
        span: (usize, usize),
    },
    Recurring {
        int_part: String,
        non_repeat: String,
        repeat: String,
        span: (usize, usize),
    },
    Sexagesimal {
        deg: String,
        min: String,
        sec: String,
        span: (usize, usize),
    },
    Pi {
        span: (usize, usize),
    },
    EulerE {
        span: (usize, usize),
    },
    ImagI {
        span: (usize, usize),
    },
    ConstRef {
        symbol: String,
        span: (usize, usize),
    },
    Var {
        slot: VarSlot,
        span: (usize, usize),
    },
    MemM {
        span: (usize, usize),
    },
    Ans {
        span: (usize, usize),
    },
    PreAns {
        span: (usize, usize),
    },
    Mat {
        slot: MatSlot,
        span: (usize, usize),
    },
    MatAns {
        span: (usize, usize),
    },
    Vct {
        slot: VctSlot,
        span: (usize, usize),
    },
    VctAns {
        span: (usize, usize),
    },
    /// Result of the statistical data.
    Stat {
        name: &'static str,
        span: (usize, usize),
    },
    Unary {
        op: UnaryOp,
        operand: ExprId,
        span: (usize, usize),
    },
    Binary {
        op: BinOp,
        lhs: ExprId,
        rhs: ExprId,
        span: (usize, usize),
    },
    Postfix {
        op: PostfixOp,
        operand: ExprId,
        span: (usize, usize),
    },
    Conv {
        code: String,
        operand: ExprId,
        span: (usize, usize),
    },
    Call {
        name: String,
        args: Vec<ExprId>,
        span: (usize, usize),
    },
}

impl ExprNode {
    pub const fn span(&self) -> (usize, usize) {
        match self {
            Self::Number { span, .. }
            | Self::Recurring { span, .. }
            | Self::Sexagesimal { span, .. }
            | Self::Pi { span }
            | Self::EulerE { span }
            | Self::ImagI { span }
            | Self::ConstRef { span, .. }
            | Self::Var { span, .. }
            | Self::MemM { span }
            | Self::Ans { span }
            | Self::PreAns { span }
            | Self::Mat { span, .. }
            | Self::MatAns { span }
            | Self::Vct { span, .. }
            | Self::VctAns { span }
            | Self::Stat { span, .. }
            | Self::Unary { span, .. }
            | Self::Binary { span, .. }
            | Self::Postfix { span, .. }
            | Self::Conv { span, .. }
            | Self::Call { span, .. } => *span,
        }
    }
}

/// Arena storing all AST nodes in a single contiguous `Vec`.
#[derive(Debug, Default, Clone)]
pub struct ExprArena {
    nodes: Vec<ExprNode>,
    /// Brackets typed round each node. The tree does not need them, the command stack does.
    brackets: Vec<u8>,
}

impl ExprArena {
    pub fn with_capacity(cap: usize) -> Self {
        Self {
            nodes: Vec::with_capacity(cap),
            brackets: Vec::with_capacity(cap),
        }
    }

    pub fn alloc(&mut self, node: ExprNode) -> ExprId {
        let id = ExprId(self.nodes.len());
        self.nodes.push(node);
        self.brackets.push(0);
        id
    }

    pub(crate) fn add_brackets(&mut self, id: ExprId, count: i8) {
        if let Some(brackets) = self.brackets.get_mut(id.0) {
            *brackets = brackets.saturating_add_signed(count);
        }
    }

    pub fn brackets(&self, id: ExprId) -> u8 {
        self.brackets.get(id.0).copied().unwrap_or(0)
    }

    pub fn get(&self, id: ExprId) -> Option<&ExprNode> {
        self.nodes.get(id.0)
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}
