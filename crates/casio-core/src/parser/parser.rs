//! 13-level Pratt Parser for Casio fx-580VN X expressions.
//!
//! Binding power mapping (higher number = binds tighter):
//! - L11: `+`, `-`                        -> (10, 11)
//! - L10: `×`, `÷`, `÷R`                  -> (20, 21)
//! - L8 : `nPr`, `nCr`                    -> (30, 31)
//! - L7 : `ImplicitMul` (`2π`, `2(1+2)`)  -> (40, 41)  <-- tighter than `÷`!
//! - L6 : `CONV(...)` postfix             -> 50        <-- lower than unary minus (L5)!
//! - L5 : Unary `-`, `+`                  -> prefix 60 <-- lower than `^` / `²` (L3)!
//! - L4 : Fraction `/`, `⌟`               -> (70, 71)
//! - L3 : Power `^`                       -> (81, 86)  <-- tighter than unary minus (`-2^2 = -4`)!
//!   The same level as the postfix operators, from left to right (manual, p. 183): typed after the
//!   exponent is left, `2^(3)²` is (2³)² and `2^(3)^(2)` too. A nested exponent is `2^(3^(2))`.
//!   Postfix `²`, `³`, `⁻¹`, `!`, `%`, `°/r/g`, SI prefixes -> 85

use crate::parser::ast::{BinOp, ExprArena, ExprId, ExprNode, PostfixOp, UnaryOp};
use crate::parser::lexer::tokenize_in;
use crate::parser::tokens::{Token, TokenKind};
use crate::types::{CalcMode, CasioError, CasioErrorCode, VarSlot};

#[derive(Debug, Clone)]
pub enum Statement {
    Expr(ExprId),
    /// Assignment `Y = expr` (used in `CALC`) or equation `LHS = RHS` (used in `SOLVE`).
    Equation {
        lhs: ExprId,
        rhs: ExprId,
        assign_var: Option<VarSlot>,
    },
}

#[derive(Debug, Clone)]
pub struct ParsedProgram {
    pub arena: ExprArena,
    pub statements: Vec<Statement>,
}

pub fn parse_expression(
    input: &str,
) -> Result<(ExprArena, ExprId), CasioError> {
    let prog = parse_program(input)?;
    if prog.statements.len() != 1 {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    }
    match &prog.statements[0] {
        Statement::Expr(id) => Ok((prog.arena, *id)),
        Statement::Equation { .. } => Err(CasioError::new(CasioErrorCode::SyntaxError)),
    }
}

pub fn parse_program(
    input: &str,
) -> Result<ParsedProgram, CasioError> {
    parse_program_in(input, CalcMode::Calculate)
}

/// Parses a line of `mode`: Statistics has names of its own.
pub fn parse_program_in(
    input: &str,
    mode: CalcMode,
) -> Result<ParsedProgram, CasioError> {
    let tokens = tokenize_in(input, mode == CalcMode::Statistics)?;
    let mut parser = PrattParser {
        tokens,
        pos: 0,
        arena: ExprArena::with_capacity(input.len() / 2 + 8),
        depth: 0,
    };
    let mut statements = Vec::new();
    loop {
        if matches!(parser.peek().kind, TokenKind::Eof) {
            break;
        }
        let lhs = parser.parse_bp(0)?;
        let stmt = if matches!(parser.peek().kind, TokenKind::Assign) {
            parser.advance();
            let rhs = parser.parse_bp(0)?;
            let assign_var = match parser.arena.get(lhs) {
                Some(ExprNode::Var { slot, .. }) => Some(*slot),
                _ => None,
            };
            Statement::Equation {
                lhs,
                rhs,
                assign_var,
            }
        } else {
            Statement::Expr(lhs)
        };
        statements.push(stmt);

        match parser.peek().kind {
            TokenKind::Colon => {
                parser.advance();
                if matches!(parser.peek().kind, TokenKind::Eof) {
                    return Err(CasioError::with_span(
                        CasioErrorCode::SyntaxError,
                        parser.peek().start,
                        parser.peek().end,
                    ));
                }
            }
            TokenKind::Eof => break,
            _ => {
                let tok = parser.peek();
                return Err(CasioError::with_span(
                    CasioErrorCode::SyntaxError,
                    tok.start,
                    tok.end,
                ));
            }
        }
    }
    if statements.is_empty() {
        return Err(CasioError::new(CasioErrorCode::SyntaxError));
    }
    Ok(ParsedProgram {
        arena: parser.arena,
        statements,
    })
}

/// Left binding power of fractions (Level 4).
const FRAC_BP: u8 = 70;
const ROOT_BP: u8 = 81;
/// How deep the parser calls itself. Far above what the command stack holds: a nested fraction
/// takes two calls and no command.
const MAX_DEPTH: usize = 128;

struct PrattParser {
    tokens: Vec<Token>,
    pos: usize,
    arena: ExprArena,
    depth: usize,
}

impl PrattParser {
    fn peek(&self) -> &Token {
        self.tokens
            .get(self.pos)
            .unwrap_or(&self.tokens[self.tokens.len() - 1])
    }

    fn advance(&mut self) -> Token {
        let idx = self.pos.min(self.tokens.len() - 1);
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        self.tokens[idx].clone()
    }

    fn parse_bp(&mut self, min_bp: u8) -> Result<ExprId, CasioError> {
        if self.depth >= MAX_DEPTH {
            let tok = self.peek();
            return Err(CasioError::with_span(CasioErrorCode::StackError, tok.start, tok.end));
        }
        self.depth += 1;
        let expr = self.parse_operators(min_bp);
        self.depth -= 1;
        expr
    }

    fn parse_operators(&mut self, min_bp: u8) -> Result<ExprId, CasioError> {
        let mut lhs = self.parse_prefix()?;

        loop {
            let tok = self.peek().clone();

            // 1. Check postfix operators (Level 3 = 85, Level 6 CONV = 50)
            if let Some((postfix_bp, is_conv)) = postfix_binding_power(&tok.kind) {
                if postfix_bp < min_bp {
                    break;
                }
                self.advance();
                let lhs_span = self.arena.get(lhs).map_or((0, 0), ExprNode::span);
                let span = (lhs_span.0, tok.end);
                lhs = if is_conv {
                    let TokenKind::ConvOp(code) = tok.kind else {
                        return Err(CasioError::with_span(
                            CasioErrorCode::SyntaxError,
                            tok.start,
                            tok.end,
                        ));
                    };
                    self.arena.alloc(ExprNode::Conv {
                        code,
                        operand: lhs,
                        span,
                    })
                } else {
                    let op = match tok.kind {
                        TokenKind::Bang => PostfixOp::Factorial,
                        TokenKind::Percent => PostfixOp::Percent,
                        TokenKind::Square => PostfixOp::Square,
                        TokenKind::Cube => PostfixOp::Cube,
                        TokenKind::Reciprocal => PostfixOp::Reciprocal,
                        TokenKind::AngleOverride(u) => PostfixOp::AngleOverride(u),
                        TokenKind::EngPrefix(e) => PostfixOp::EngPrefix(e),
                        TokenKind::ToPolar => PostfixOp::ToPolar,
                        TokenKind::ToRect => PostfixOp::ToRect,
                        TokenKind::StatEstimate(name) => PostfixOp::StatEstimate(name),
                        _ => {
                            return Err(CasioError::with_span(
                                CasioErrorCode::SyntaxError,
                                tok.start,
                                tok.end,
                            ));
                        }
                    };
                    self.arena.alloc(ExprNode::Postfix {
                        op,
                        operand: lhs,
                        span,
                    })
                };
                continue;
            }

            if matches!(tok.kind, TokenKind::FracMark) {
                if FRAC_BP < min_bp {
                    break;
                }
                lhs = self.parse_frac_mark(lhs)?;
                continue;
            }

            // `5ˣ√(32)`
            if matches!(tok.kind, TokenKind::RootInfix) {
                if ROOT_BP < min_bp {
                    break;
                }
                self.advance();
                let radicand = self.parse_prefix()?;
                lhs = self.nth_root(lhs, radicand);
                continue;
            }

            // 2. Check infix binary operators
            let Some((l_bp, r_bp, bin_op)) = infix_binding_power(&tok.kind) else {
                break;
            };
            if l_bp < min_bp {
                break;
            }
            self.advance();
            let rhs = self.parse_bp(r_bp)?;
            match tok.kind {
                TokenKind::FracSlash => self.drop_template_brackets(&[lhs, rhs]),
                // `^(` is one command, like `sin(`
                TokenKind::Pow => self.drop_template_brackets(&[rhs]),
                _ => {}
            }
            lhs = self.alloc_binary(bin_op, lhs, rhs);
        }

        Ok(lhs)
    }

    /// A template writes its slots as `(1)/(2)`: nobody typed those brackets.
    fn drop_template_brackets(&mut self, slots: &[ExprId]) {
        if slots.iter().all(|&slot| self.arena.brackets(slot) > 0) {
            for &slot in slots {
                self.arena.add_brackets(slot, -1);
            }
        }
    }

    /// `a⌟b` is a fraction, `w⌟n⌟d` a mixed fraction. A negative whole part negates the whole
    /// number, as it is read: `(-2)⌟1⌟3` is −2⅓.
    fn parse_frac_mark(&mut self, first: ExprId) -> Result<ExprId, CasioError> {
        self.advance();
        let second = self.parse_bp(FRAC_BP + 1)?;
        if !matches!(self.peek().kind, TokenKind::FracMark) {
            return Ok(self.alloc_binary(BinOp::Frac, first, second));
        }
        self.advance();
        let third = self.parse_bp(FRAC_BP + 1)?;
        if matches!(self.peek().kind, TokenKind::FracMark) {
            let bad = self.peek();
            return Err(CasioError::with_span(
                CasioErrorCode::SyntaxError,
                bad.start,
                bad.end,
            ));
        }
        self.drop_template_brackets(&[first, second, third]);
        let frac = self.alloc_binary(BinOp::Frac, second, third);
        let Some(ExprNode::Unary { op: UnaryOp::Neg, operand, span }) = self.arena.get(first)
        else {
            return Ok(self.alloc_binary(BinOp::Add, first, frac));
        };
        let (whole, start) = (*operand, span.0);
        let operand = self.alloc_binary(BinOp::Add, whole, frac);
        let end = self.arena.get(frac).map_or(start, |n| n.span().1);
        Ok(self.arena.alloc(ExprNode::Unary {
            op: UnaryOp::Neg,
            operand,
            span: (start, end),
        }))
    }

    /// The n-th root of `radicand` is its power 1/`degree`.
    fn nth_root(&mut self, degree: ExprId, radicand: ExprId) -> ExprId {
        let span = self.arena.get(degree).map_or((0, 0), ExprNode::span);
        let one = self.arena.alloc(ExprNode::Number {
            raw: "1".to_string(),
            is_sci_literal: false,
            span,
        });
        // Not a typed fraction, which `LineO` results would follow
        let exponent = self.alloc_binary(BinOp::Div, one, degree);
        self.alloc_binary(BinOp::Pow, radicand, exponent)
    }

    fn alloc_binary(&mut self, op: BinOp, lhs: ExprId, rhs: ExprId) -> ExprId {
        let start = self.arena.get(lhs).map_or(0, |n| n.span().0);
        let end = self.arena.get(rhs).map_or(0, |n| n.span().1);
        self.arena.alloc(ExprNode::Binary {
            op,
            lhs,
            rhs,
            span: (start, end),
        })
    }

    fn parse_prefix(&mut self) -> Result<ExprId, CasioError> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::Number(raw) => Ok(self.arena.alloc(ExprNode::Number {
                raw,
                is_sci_literal: false,
                span: (tok.start, tok.end),
            })),
            TokenKind::SciLiteral(raw) => Ok(self.arena.alloc(ExprNode::Number {
                raw,
                is_sci_literal: true,
                span: (tok.start, tok.end),
            })),
            TokenKind::Recurring {
                int_part,
                non_repeat,
                repeat,
            } => Ok(self.arena.alloc(ExprNode::Recurring {
                int_part,
                non_repeat,
                repeat,
                span: (tok.start, tok.end),
            })),
            TokenKind::Sexagesimal { deg, min, sec } => Ok(self.arena.alloc(ExprNode::Sexagesimal {
                deg,
                min,
                sec,
                span: (tok.start, tok.end),
            })),
            TokenKind::Pi => Ok(self.arena.alloc(ExprNode::Pi {
                span: (tok.start, tok.end),
            })),
            TokenKind::EulerE => Ok(self.arena.alloc(ExprNode::EulerE {
                span: (tok.start, tok.end),
            })),
            TokenKind::ImagI => Ok(self.arena.alloc(ExprNode::ImagI {
                span: (tok.start, tok.end),
            })),
            TokenKind::ConstRef(symbol) => Ok(self.arena.alloc(ExprNode::ConstRef {
                symbol,
                span: (tok.start, tok.end),
            })),
            TokenKind::Var(slot) => Ok(self.arena.alloc(ExprNode::Var {
                slot,
                span: (tok.start, tok.end),
            })),
            TokenKind::MemM => Ok(self.arena.alloc(ExprNode::MemM {
                span: (tok.start, tok.end),
            })),
            TokenKind::Ans => Ok(self.arena.alloc(ExprNode::Ans {
                span: (tok.start, tok.end),
            })),
            TokenKind::PreAns => Ok(self.arena.alloc(ExprNode::PreAns {
                span: (tok.start, tok.end),
            })),
            TokenKind::Mat(slot) => Ok(self.arena.alloc(ExprNode::Mat {
                slot,
                span: (tok.start, tok.end),
            })),
            TokenKind::MatAns => Ok(self.arena.alloc(ExprNode::MatAns {
                span: (tok.start, tok.end),
            })),
            TokenKind::Vct(slot) => Ok(self.arena.alloc(ExprNode::Vct {
                slot,
                span: (tok.start, tok.end),
            })),
            TokenKind::VctAns => Ok(self.arena.alloc(ExprNode::VctAns {
                span: (tok.start, tok.end),
            })),
            TokenKind::Stat(name) => Ok(self.arena.alloc(ExprNode::Stat {
                name,
                span: (tok.start, tok.end),
            })),
            TokenKind::Minus => {
                // Unary minus at Level 5 (bp = 60): lower than `^` (81), higher than `CONV` (50)
                let operand = self.parse_bp(60)?;
                let op_span = self.arena.get(operand).map_or((0, 0), ExprNode::span);
                Ok(self.arena.alloc(ExprNode::Unary {
                    op: UnaryOp::Neg,
                    operand,
                    span: (tok.start, op_span.1),
                }))
            }
            TokenKind::Plus => {
                let operand = self.parse_bp(60)?;
                let op_span = self.arena.get(operand).map_or((0, 0), ExprNode::span);
                Ok(self.arena.alloc(ExprNode::Unary {
                    op: UnaryOp::Pos,
                    operand,
                    span: (tok.start, op_span.1),
                }))
            }
            TokenKind::LParen => {
                let inner = self.parse_bp(0)?;
                match self.peek().kind {
                    TokenKind::RParen => {
                        self.advance();
                    }
                    // Casio fx-580VN X auto-closes trailing unclosed `(` at end of expression (`PREC-007`)!
                    TokenKind::Eof | TokenKind::Colon | TokenKind::Assign => {}
                    _ => {
                        let bad = self.peek();
                        return Err(CasioError::with_span(
                            CasioErrorCode::SyntaxError,
                            bad.start,
                            bad.end,
                        ));
                    }
                }
                self.arena.add_brackets(inner, 1);
                Ok(inner)
            }
            TokenKind::Func(name) => {
                // Zero-arg `Ran#` does not require parentheses
                if name == "Ran#" && !matches!(self.peek().kind, TokenKind::LParen) {
                    return Ok(self.arena.alloc(ExprNode::Call {
                        name,
                        args: Vec::new(),
                        span: (tok.start, tok.end),
                    }));
                }
                // Allow shorthand `√2` without parens if followed directly by primary
                if (name == "sqrt" || name == "cbrt")
                    && !matches!(self.peek().kind, TokenKind::LParen)
                {
                    let arg = self.parse_bp(80)?;
                    let a_span = self.arena.get(arg).map_or((0, 0), ExprNode::span);
                    return Ok(self.arena.alloc(ExprNode::Call {
                        name,
                        args: vec![arg],
                        span: (tok.start, a_span.1),
                    }));
                }
                if !matches!(self.peek().kind, TokenKind::LParen) {
                    let bad = self.peek();
                    return Err(CasioError::with_span(
                        CasioErrorCode::SyntaxError,
                        bad.start,
                        bad.end,
                    ));
                }
                self.advance(); // consume '('
                let mut args = Vec::new();
                if !matches!(self.peek().kind, TokenKind::RParen | TokenKind::Eof) {
                    loop {
                        args.push(self.parse_bp(0)?);
                        match self.peek().kind {
                            TokenKind::Comma => {
                                self.advance();
                            }
                            TokenKind::RParen => break,
                            TokenKind::Eof | TokenKind::Colon | TokenKind::Assign => break,
                            _ => {
                                let bad = self.peek();
                                return Err(CasioError::with_span(
                                    CasioErrorCode::SyntaxError,
                                    bad.start,
                                    bad.end,
                                ));
                            }
                        }
                    }
                }
                let end_byte = if matches!(self.peek().kind, TokenKind::RParen) {
                    self.advance().end
                } else {
                    self.peek().end
                };
                if name == "root" {
                    let [degree, radicand] = args[..] else {
                        return Err(CasioError::with_span(
                            CasioErrorCode::ArgumentError,
                            tok.start,
                            end_byte,
                        ));
                    };
                    self.arena.add_brackets(radicand, 1);
                    return Ok(self.nth_root(degree, radicand));
                }
                Ok(self.arena.alloc(ExprNode::Call {
                    name,
                    args,
                    span: (tok.start, end_byte),
                }))
            }
            _ => Err(CasioError::with_span(
                CasioErrorCode::SyntaxError,
                tok.start,
                tok.end,
            )),
        }
    }
}

fn postfix_binding_power(kind: &TokenKind) -> Option<(u8, bool)> {
    match kind {
        TokenKind::Bang
        | TokenKind::Percent
        | TokenKind::Square
        | TokenKind::Cube
        | TokenKind::Reciprocal
        | TokenKind::AngleOverride(_)
        | TokenKind::EngPrefix(_) => Some((85, false)),
        TokenKind::ConvOp(_) => Some((50, true)),
        TokenKind::StatEstimate(_) => Some((50, false)),
        TokenKind::ToPolar | TokenKind::ToRect => Some((5, false)),
        _ => None,
    }
}

fn infix_binding_power(kind: &TokenKind) -> Option<(u8, u8, BinOp)> {
    match kind {
        TokenKind::Plus => Some((10, 11, BinOp::Add)),
        TokenKind::Minus => Some((10, 11, BinOp::Sub)),
        TokenKind::Mul => Some((20, 21, BinOp::Mul)),
        TokenKind::Div => Some((20, 21, BinOp::Div)),
        TokenKind::DivRem => Some((20, 21, BinOp::DivRem)),
        TokenKind::DotProd => Some((25, 26, BinOp::DotProd)),
        TokenKind::NPr => Some((30, 31, BinOp::NPr)),
        TokenKind::NCr => Some((30, 31, BinOp::NCr)),
        TokenKind::PolarAngle => Some((30, 31, BinOp::PolarAngle)),
        TokenKind::ImplicitMul => Some((40, 41, BinOp::ImplicitMul)),
        TokenKind::FracSlash => Some((FRAC_BP, FRAC_BP + 1, BinOp::Frac)),
        TokenKind::Pow => Some((81, 86, BinOp::Pow)),
        _ => None,
    }
}
