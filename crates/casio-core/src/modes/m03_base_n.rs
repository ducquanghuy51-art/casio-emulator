//! Mode 3: `Base-N` evaluator (signed 32-bit two's complement `i32`, `DEC`/`HEX`/`BIN`/`OCT`,
//! radix override prefixes `d`/`h`/`b`/`o`, bitwise `and`/`or`/`xor`/`xnor`/`Not`/`Neg`,
//! truncation-toward-zero integer division, and strict 32-bit signed overflow checking).

use crate::parser::stack_tracker::StackTracker;
use crate::state::MachineState;
use crate::types::{BaseNRadix, CalcMode, CasioError, CasioErrorCode};

#[derive(Debug, Clone)]
pub struct BaseNEvalOutput {
    pub value: i32,
    pub display_radix: BaseNRadix,
    pub display: String,
    pub dec: i32,
    pub hex: String,
    pub oct: String,
    pub bin: String,
}

/// Formats a signed 32-bit integer in the specified Casio `Base-N` radix.
pub fn format_base_n(val: i32, radix: BaseNRadix) -> String {
    match radix {
        BaseNRadix::Dec => format!("{val}"),
        BaseNRadix::Hex => format!("{:X}", val as u32),
        BaseNRadix::Oct => format!("{:o}", val as u32),
        BaseNRadix::Bin => format!("{:b}", val as u32),
    }
}

/// Evaluates a `Base-N` expression in `active_radix` and optionally converts the final
/// display to `convert_to` (matching pressing `[x²]`/`[x^■]`/`[log_■□]`/`[ln]` after `[=]`).
pub fn eval_base_n_expression(
    state: &mut MachineState,
    input: &str,
    active_radix: BaseNRadix,
    convert_to: Option<BaseNRadix>,
) -> Result<BaseNEvalOutput, CasioError> {
    state.memory.base_n_radix = active_radix;
    let tokens = tokenize_base_n(input, active_radix)?;
    let mut parser = BaseNParser {
        tokens,
        pos: 0,
        active_radix,
        ans: state.memory.base_n_ans,
        stack: StackTracker::new(CalcMode::BaseN),
    };
    let val = parser.parse_bp(0)?;
    if !matches!(parser.peek().kind, BTokKind::Eof) {
        let tok = parser.peek();
        return Err(CasioError::with_span(
            CasioErrorCode::SyntaxError,
            tok.start,
            tok.end,
        ));
    }

    state.memory.base_n_ans = val;
    let display_radix = convert_to.unwrap_or(active_radix);
    state.memory.base_n_radix = display_radix;

    Ok(BaseNEvalOutput {
        value: val,
        display_radix,
        display: format_base_n(val, display_radix),
        dec: val,
        hex: format_base_n(val, BaseNRadix::Hex),
        oct: format_base_n(val, BaseNRadix::Oct),
        bin: format_base_n(val, BaseNRadix::Bin),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum BTokKind {
    /// Positive decimal magnitude (`u64`) to allow `-2147483648` cleanly while rejecting `+2147483648`.
    DecMagnitude(u64),
    /// Bit-pattern 32-bit value from `HEX`/`BIN`/`OCT` literal (or `h`/`b`/`o` prefix).
    Bits32(i32),
    Ans,
    Plus,
    Minus,
    Mul,
    Div,
    And,
    Or,
    Xor,
    Xnor,
    FuncNot,
    FuncNeg,
    LParen,
    RParen,
    Eof,
}

#[derive(Debug, Clone)]
struct BTok {
    kind: BTokKind,
    start: usize,
    end: usize,
}

fn tokenize_base_n(input: &str, active_radix: BaseNRadix) -> Result<Vec<BTok>, CasioError> {
    let mut out = Vec::new();
    let chars: Vec<(usize, char)> = input.char_indices().collect();
    let mut i = 0usize;

    while i < chars.len() {
        let (start, ch) = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        match ch {
            '+' => {
                out.push(BTok {
                    kind: BTokKind::Plus,
                    start,
                    end: start + 1,
                });
                i += 1;
                continue;
            }
            '-' | '−' => {
                out.push(BTok {
                    kind: BTokKind::Minus,
                    start,
                    end: start + ch.len_utf8(),
                });
                i += 1;
                continue;
            }
            '×' | '*' => {
                out.push(BTok {
                    kind: BTokKind::Mul,
                    start,
                    end: start + ch.len_utf8(),
                });
                i += 1;
                continue;
            }
            '÷' | '/' => {
                out.push(BTok {
                    kind: BTokKind::Div,
                    start,
                    end: start + ch.len_utf8(),
                });
                i += 1;
                continue;
            }
            '(' => {
                out.push(BTok {
                    kind: BTokKind::LParen,
                    start,
                    end: start + 1,
                });
                i += 1;
                continue;
            }
            ')' => {
                out.push(BTok {
                    kind: BTokKind::RParen,
                    start,
                    end: start + 1,
                });
                i += 1;
                continue;
            }
            '.' => {
                // Decimals are forbidden in Base-N mode
                return Err(CasioError::with_span(
                    CasioErrorCode::SyntaxError,
                    start,
                    start + 1,
                ));
            }
            _ => {}
        }

        let rest = &input[start..];

        // 1. Check multi-char Base-N keywords (word-boundary checked)
        if let Some((tok, next_i)) = try_kw(&chars, i, rest, "xnor", BTokKind::Xnor)
            .or_else(|| try_kw(&chars, i, rest, "xor", BTokKind::Xor))
            .or_else(|| try_kw(&chars, i, rest, "and", BTokKind::And))
            .or_else(|| try_kw(&chars, i, rest, "or", BTokKind::Or))
            .or_else(|| try_kw(&chars, i, rest, "Not", BTokKind::FuncNot))
            .or_else(|| try_kw(&chars, i, rest, "Neg", BTokKind::FuncNeg))
            .or_else(|| try_kw(&chars, i, rest, "Ans", BTokKind::Ans))
        {
            out.push(tok);
            i = next_i;
            continue;
        }

        // 2. Check radix override prefixes (`d`, `h`, `b`, `o`) followed by literal digits
        if let Some(prefix_radix) = match ch {
            'd' => Some(BaseNRadix::Dec),
            'h' => Some(BaseNRadix::Hex),
            'b' => Some(BaseNRadix::Bin),
            'o' => Some(BaseNRadix::Oct),
            _ => None,
        } {
            let (tok, next_i) = scan_radix_literal(input, &chars, i + 1, start, prefix_radix)?;
            out.push(tok);
            i = next_i;
            continue;
        }

        // 3. Literal in the currently active radix (must be valid digits for `active_radix`)
        if ch.is_ascii_digit() || matches!(ch, 'A'..='F') {
            let (tok, next_i) = scan_radix_literal(input, &chars, i, start, active_radix)?;
            out.push(tok);
            i = next_i;
            continue;
        }

        return Err(CasioError::with_span(
            CasioErrorCode::SyntaxError,
            start,
            start + ch.len_utf8(),
        ));
    }

    out.push(BTok {
        kind: BTokKind::Eof,
        start: input.len(),
        end: input.len(),
    });
    Ok(out)
}

fn try_kw(
    chars: &[(usize, char)],
    start_i: usize,
    rest: &str,
    kw: &str,
    kind: BTokKind,
) -> Option<(BTok, usize)> {
    if !rest.starts_with(kw) {
        return None;
    }
    let start_byte = chars[start_i].0;
    let end_byte = start_byte + kw.len();
    let next_ch = rest[kw.len()..].chars().next();
    if matches!(next_ch, Some(c) if c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let mut idx = start_i;
    while idx < chars.len() && chars[idx].0 < end_byte {
        idx += 1;
    }
    Some((
        BTok {
            kind,
            start: start_byte,
            end: end_byte,
        },
        idx,
    ))
}

fn is_valid_digit(ch: char, radix: BaseNRadix) -> bool {
    match radix {
        BaseNRadix::Bin => matches!(ch, '0' | '1'),
        BaseNRadix::Oct => matches!(ch, '0'..='7'),
        BaseNRadix::Dec => ch.is_ascii_digit(),
        BaseNRadix::Hex => ch.is_ascii_digit() || matches!(ch, 'A'..='F'),
    }
}

fn scan_radix_literal(
    input: &str,
    chars: &[(usize, char)],
    digits_start_i: usize,
    token_start_byte: usize,
    radix: BaseNRadix,
) -> Result<(BTok, usize), CasioError> {
    // Consume all contiguous alphanumeric characters (so `8` in OCT or `A` in DEC triggers Syntax ERROR!)
    let mut i = digits_start_i;
    while i < chars.len() && (chars[i].1.is_ascii_digit() || matches!(chars[i].1, 'A'..='F')) {
        i += 1;
    }
    if i == digits_start_i {
        return Err(CasioError::with_span(
            CasioErrorCode::SyntaxError,
            token_start_byte,
            if i < chars.len() {
                chars[i].0
            } else {
                input.len()
            },
        ));
    }

    let end_byte = if i < chars.len() {
        chars[i].0
    } else {
        input.len()
    };

    // Reject decimal point immediately attached to integer literal (e.g. `1.5`)
    if i < chars.len() && chars[i].1 == '.' {
        return Err(CasioError::with_span(
            CasioErrorCode::SyntaxError,
            token_start_byte,
            chars[i].0 + 1,
        ));
    }

    let digits = &input[chars[digits_start_i].0..end_byte];
    for ch in digits.chars() {
        if !is_valid_digit(ch, radix) {
            return Err(CasioError::with_span(
                CasioErrorCode::SyntaxError,
                token_start_byte,
                end_byte,
            ));
        }
    }

    let kind = match radix {
        BaseNRadix::Dec => {
            let mag = digits.parse::<u64>().map_err(|_| {
                CasioError::with_span(CasioErrorCode::MathError, token_start_byte, end_byte)
            })?;
            BTokKind::DecMagnitude(mag)
        }
        BaseNRadix::Hex => {
            let bits = u32::from_str_radix(digits, 16).map_err(|_| {
                CasioError::with_span(CasioErrorCode::MathError, token_start_byte, end_byte)
            })?;
            BTokKind::Bits32(bits as i32)
        }
        BaseNRadix::Oct => {
            let bits = u32::from_str_radix(digits, 8).map_err(|_| {
                CasioError::with_span(CasioErrorCode::MathError, token_start_byte, end_byte)
            })?;
            BTokKind::Bits32(bits as i32)
        }
        BaseNRadix::Bin => {
            let bits = u32::from_str_radix(digits, 2).map_err(|_| {
                CasioError::with_span(CasioErrorCode::MathError, token_start_byte, end_byte)
            })?;
            BTokKind::Bits32(bits as i32)
        }
    };

    Ok((
        BTok {
            kind,
            start: token_start_byte,
            end: end_byte,
        },
        i,
    ))
}

struct BaseNParser {
    tokens: Vec<BTok>,
    pos: usize,
    active_radix: BaseNRadix,
    ans: i32,
    stack: StackTracker,
}

impl BaseNParser {
    fn peek(&self) -> &BTok {
        self.tokens
            .get(self.pos)
            .unwrap_or(&self.tokens[self.tokens.len() - 1])
    }

    fn advance(&mut self) -> BTok {
        let idx = self.pos.min(self.tokens.len() - 1);
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        self.tokens[idx].clone()
    }

    fn parse_bp(&mut self, min_bp: u8) -> Result<i32, CasioError> {
        let mut lhs = self.parse_prefix()?;

        loop {
            let tok = self.peek().clone();
            let Some((l_bp, r_bp)) = infix_bp(&tok.kind) else {
                break;
            };
            if l_bp < min_bp {
                break;
            }
            self.advance();
            let span = (tok.start, tok.end);
            self.stack.push_command(span)?;
            self.stack.push_numeric(span)?;
            let rhs = self.parse_bp(r_bp)?;
            self.stack.push_numeric(span)?;
            self.stack.pop_numeric();
            self.stack.pop_numeric();
            self.stack.pop_command();

            lhs = match tok.kind {
                BTokKind::Plus => lhs
                    .checked_add(rhs)
                    .ok_or_else(|| CasioError::new(CasioErrorCode::MathError))?,
                BTokKind::Minus => lhs
                    .checked_sub(rhs)
                    .ok_or_else(|| CasioError::new(CasioErrorCode::MathError))?,
                BTokKind::Mul => lhs
                    .checked_mul(rhs)
                    .ok_or_else(|| CasioError::new(CasioErrorCode::MathError))?,
                BTokKind::Div => {
                    if rhs == 0 {
                        return Err(CasioError::new(CasioErrorCode::MathError));
                    }
                    lhs.checked_div(rhs)
                        .ok_or_else(|| CasioError::new(CasioErrorCode::MathError))?
                }
                BTokKind::And => ((lhs as u32) & (rhs as u32)) as i32,
                BTokKind::Or => ((lhs as u32) | (rhs as u32)) as i32,
                BTokKind::Xor => ((lhs as u32) ^ (rhs as u32)) as i32,
                BTokKind::Xnor => (!((lhs as u32) ^ (rhs as u32))) as i32,
                _ => {
                    return Err(CasioError::with_span(
                        CasioErrorCode::SyntaxError,
                        tok.start,
                        tok.end,
                    ));
                }
            };
        }

        Ok(lhs)
    }

    fn parse_prefix(&mut self) -> Result<i32, CasioError> {
        let tok = self.advance();
        let span = (tok.start, tok.end);
        match tok.kind {
            BTokKind::DecMagnitude(mag) => {
                if mag > i32::MAX as u64 {
                    return Err(CasioError::with_span(
                        CasioErrorCode::MathError,
                        tok.start,
                        tok.end,
                    ));
                }
                Ok(mag as i32)
            }
            BTokKind::Bits32(v) => Ok(v),
            BTokKind::Ans => Ok(self.ans),
            BTokKind::Minus => {
                if self.active_radix != BaseNRadix::Dec {
                    return Err(CasioError::with_span(
                        CasioErrorCode::SyntaxError,
                        tok.start,
                        tok.end,
                    ));
                }
                // Handle `-2147483648` (`i32::MIN`) cleanly without overflowing positive `i32::MAX`
                if let BTokKind::DecMagnitude(mag) = self.peek().kind
                    && mag == (i32::MAX as u64) + 1
                {
                    self.advance();
                    return Ok(i32::MIN);
                }
                self.stack.push_command(span)?;
                let inner = self.parse_bp(40)?;
                self.stack.pop_command();
                inner
                    .checked_neg()
                    .ok_or_else(|| CasioError::new(CasioErrorCode::MathError))
            }
            BTokKind::Plus => {
                self.stack.push_command(span)?;
                let inner = self.parse_bp(40)?;
                self.stack.pop_command();
                Ok(inner)
            }
            BTokKind::FuncNot | BTokKind::FuncNeg => {
                self.stack.push_command(span)?;
                let val = if matches!(self.peek().kind, BTokKind::LParen) {
                    self.advance();
                    let inner = self.parse_bp(0)?;
                    match self.peek().kind {
                        BTokKind::RParen => {
                            self.advance();
                        }
                        BTokKind::Eof => {}
                        _ => {
                            let bad = self.peek();
                            return Err(CasioError::with_span(
                                CasioErrorCode::SyntaxError,
                                bad.start,
                                bad.end,
                            ));
                        }
                    }
                    inner
                } else {
                    self.parse_bp(40)?
                };
                self.stack.pop_command();
                if tok.kind == BTokKind::FuncNot {
                    Ok((!(val as u32)) as i32)
                } else {
                    Ok(val.wrapping_neg())
                }
            }
            BTokKind::LParen => {
                self.stack.push_command(span)?;
                let inner = self.parse_bp(0)?;
                match self.peek().kind {
                    BTokKind::RParen => {
                        self.advance();
                    }
                    BTokKind::Eof => {}
                    _ => {
                        let bad = self.peek();
                        return Err(CasioError::with_span(
                            CasioErrorCode::SyntaxError,
                            bad.start,
                            bad.end,
                        ));
                    }
                }
                self.stack.pop_command();
                Ok(inner)
            }
            _ => Err(CasioError::with_span(
                CasioErrorCode::SyntaxError,
                tok.start,
                tok.end,
            )),
        }
    }
}

fn infix_bp(kind: &BTokKind) -> Option<(u8, u8)> {
    match kind {
        BTokKind::Or | BTokKind::Xor | BTokKind::Xnor => Some((5, 6)), // Level 13
        BTokKind::And => Some((10, 11)),                               // Level 12
        BTokKind::Plus | BTokKind::Minus => Some((20, 21)),            // Level 11
        BTokKind::Mul | BTokKind::Div => Some((30, 31)),               // Level 10
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::MachineState;

    #[test]
    fn base_n_mixed_radices_and_bitwise_precedence() {
        let mut st = MachineState::new();
        st.switch_mode(CalcMode::BaseN);

        let r1 = eval_base_n_expression(&mut st, "hFF+b1010+o10+d5", BaseNRadix::Dec, None).unwrap();
        assert_eq!(r1.value, 278);
        assert_eq!(r1.hex, "116");
        assert_eq!(r1.oct, "426");
        assert_eq!(r1.bin, "100010110");

        let r2 = eval_base_n_expression(&mut st, "1010 or 1100 and 0101", BaseNRadix::Bin, None).unwrap();
        assert_eq!(r2.display, "1110");
        assert_eq!(r2.dec, 14);

        let r3 = eval_base_n_expression(&mut st, "0F xnor F0", BaseNRadix::Hex, None).unwrap();
        assert_eq!(r3.display, "FFFFFF00");
        assert_eq!(r3.dec, -256);

        let err_ovf = eval_base_n_expression(&mut st, "2147483647+1", BaseNRadix::Dec, None).unwrap_err();
        assert_eq!(err_ovf.code, CasioErrorCode::MathError);

        let err_oct = eval_base_n_expression(&mut st, "8+1", BaseNRadix::Oct, None).unwrap_err();
        assert_eq!(err_oct.code, CasioErrorCode::SyntaxError);
    }
}
