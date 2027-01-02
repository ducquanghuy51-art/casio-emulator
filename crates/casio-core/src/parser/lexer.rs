//! Lexer for Casio fx-580VN X expressions with `×10^x`/`E` atomic literals, recurring decimals,
//! sexagesimal literals (`2°20'30"`), `CONST(...)`, `CONV(...)`, SI prefixes, angle overrides,
//! and automatic insertion of Level-7 `ImplicitMul`.

use crate::parser::tokens::{Token, TokenKind};
use crate::types::{
    AngleUnit, CasioError, CasioErrorCode, IMPLIED_PARENTHESIS, INVISIBLE_TIMES, MatSlot, VarSlot, VctSlot,
    engineer_symbol_exp,
};

pub fn tokenize(input: &str) -> Result<Vec<Token>, CasioError> {
    tokenize_in(input, false)
}

/// `÷R`, and not a division by a function whose name starts with R, such as `6÷Rnd(4)`.
pub fn starts_with_remainder_sign(text: &str) -> bool {
    text.strip_prefix('÷').is_some_and(|rest| {
        let functions = ["Rnd", "Ran#", "RanInt#", "Rec", "Ref", "Rref", "ReP"];
        rest.starts_with('R') && !functions.iter().any(|name| rest.starts_with(name))
    })
}

/// `statistics`: the names that only Statistics has are words too.
pub fn tokenize_in(input: &str, statistics: bool) -> Result<Vec<Token>, CasioError> {
    let mut raw = scan_raw_tokens(input, statistics)?;
    insert_implicit_multiplication(&mut raw);
    raw.push(Token::new(TokenKind::Eof, input.len(), input.len()));
    Ok(raw)
}

fn scan_raw_tokens(input: &str, statistics: bool) -> Result<Vec<Token>, CasioError> {
    let mut tokens: Vec<Token> = Vec::with_capacity(input.len() / 2 + 4);
    let chars: Vec<(usize, char)> = input.char_indices().collect();
    let mut i = 0usize;

    while i < chars.len() {
        let (start, ch) = chars[i];
        if ch.is_whitespace() || matches!(ch, INVISIBLE_TIMES | IMPLIED_PARENTHESIS) {
            i += 1;
            continue;
        }

        if statistics && let Some(token) = scan_statistics_word(&input[start..], start) {
            i = advance_to_byte(&chars, i, token.end);
            tokens.push(token);
            continue;
        }

        // 1. Numeric / SciLiteral / Recurring / Sexagesimal literal
        if ch.is_ascii_digit()
            || (ch == '.'
                && i + 1 < chars.len()
                && (chars[i + 1].1.is_ascii_digit() || matches!(chars[i + 1].1, '(' | '₍')))
        {
            let (tok, next_i) = scan_number_or_special(input, &chars, i)?;
            tokens.push(tok);
            i = next_i;
            continue;
        }

        // 2. Symbols & Unicode operators
        match ch {
            '+' => {
                tokens.push(Token::new(TokenKind::Plus, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            '-' | '−' => {
                tokens.push(Token::new(TokenKind::Minus, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            '×' | '*' => {
                tokens.push(Token::new(TokenKind::Mul, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            '÷' => {
                if starts_with_remainder_sign(&input[start..]) {
                    let end = chars[i + 1].0 + 1;
                    tokens.push(Token::new(TokenKind::DivRem, start, end));
                    i += 2;
                } else {
                    tokens.push(Token::new(TokenKind::Div, start, start + ch.len_utf8()));
                    i += 1;
                }
                continue;
            }
            '/' => {
                tokens.push(Token::new(
                    TokenKind::FracSlash,
                    start,
                    start + ch.len_utf8(),
                ));
                i += 1;
                continue;
            }
            '^' => {
                tokens.push(Token::new(TokenKind::Pow, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            '!' => {
                tokens.push(Token::new(TokenKind::Bang, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            '%' => {
                tokens.push(Token::new(TokenKind::Percent, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            '²' => {
                tokens.push(Token::new(TokenKind::Square, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            '³' => {
                tokens.push(Token::new(TokenKind::Cube, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            '(' => {
                tokens.push(Token::new(TokenKind::LParen, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            ')' => {
                tokens.push(Token::new(TokenKind::RParen, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            ',' => {
                tokens.push(Token::new(TokenKind::Comma, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            ':' => {
                tokens.push(Token::new(TokenKind::Colon, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            '=' => {
                tokens.push(Token::new(TokenKind::Assign, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            'π' => {
                tokens.push(Token::new(TokenKind::Pi, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            '√' => {
                tokens.push(Token::new(
                    TokenKind::Func("sqrt".to_string()),
                    start,
                    start + ch.len_utf8(),
                ));
                i += 1;
                continue;
            }
            '∛' => {
                tokens.push(Token::new(
                    TokenKind::Func("cbrt".to_string()),
                    start,
                    start + ch.len_utf8(),
                ));
                i += 1;
                continue;
            }
            '°' | '◦' => {
                tokens.push(Token::new(
                    TokenKind::AngleOverride(AngleUnit::Degree),
                    start,
                    start + ch.len_utf8(),
                ));
                i += 1;
                continue;
            }
            'μ' => {
                tokens.push(Token::new(
                    TokenKind::EngPrefix(-6),
                    start,
                    start + ch.len_utf8(),
                ));
                i += 1;
                continue;
            }
            '⏨' => {
                // Key `10^■`: `2⏨^(3)` is 2×10³, not 210³
                if tokens.last().is_some_and(|t| is_value_ending(&t.kind)) {
                    tokens.push(Token::new(TokenKind::ImplicitMul, start, start));
                }
                tokens.push(Token::new(
                    TokenKind::Number("10".to_string()),
                    start,
                    start + ch.len_utf8(),
                ));
                i += 1;
                continue;
            }
            '𝑷' | '𝑪' => {
                let kind = if ch == '𝑷' { TokenKind::NPr } else { TokenKind::NCr };
                tokens.push(Token::new(kind, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            'ˣ' if chars.get(i + 1).is_some_and(|&(_, c)| c == '√') => {
                let end = chars[i + 1].0 + '√'.len_utf8();
                tokens.push(Token::new(TokenKind::RootInfix, start, end));
                i += 2;
                continue;
            }
            '⌟' => {
                tokens.push(Token::new(TokenKind::FracMark, start, start + ch.len_utf8()));
                i += 1;
                continue;
            }
            '∫' => {
                tokens.push(Token::new(
                    TokenKind::Func("integrate".to_string()),
                    start,
                    start + ch.len_utf8(),
                ));
                i += 1;
                continue;
            }
            'Σ' => {
                tokens.push(Token::new(
                    TokenKind::Func("sum".to_string()),
                    start,
                    start + ch.len_utf8(),
                ));
                i += 1;
                continue;
            }
            '∏' => {
                tokens.push(Token::new(
                    TokenKind::Func("prod".to_string()),
                    start,
                    start + ch.len_utf8(),
                ));
                i += 1;
                continue;
            }
            '∠' => {
                tokens.push(Token::new(
                    TokenKind::PolarAngle,
                    start,
                    start + ch.len_utf8(),
                ));
                i += 1;
                continue;
            }
            '•' => {
                tokens.push(Token::new(
                    TokenKind::DotProd,
                    start,
                    start + ch.len_utf8(),
                ));
                i += 1;
                continue;
            }
            '▶' => {
                let rest = &input[start..];
                if rest.starts_with("▶r∠θ") {
                    let end = start + "▶r∠θ".len();
                    let next_i = advance_to_byte(&chars, i, end);
                    tokens.push(Token::new(TokenKind::ToPolar, start, end));
                    i = next_i;
                    continue;
                }
                if rest.starts_with("▶a+bi") {
                    let end = start + "▶a+bi".len();
                    let next_i = advance_to_byte(&chars, i, end);
                    tokens.push(Token::new(TokenKind::ToRect, start, end));
                    i = next_i;
                    continue;
                }
                return Err(CasioError::with_span(
                    CasioErrorCode::SyntaxError,
                    start,
                    start + ch.len_utf8(),
                ));
            }
            '⁻' => {
                // Handle Unicode `⁻¹`
                if i + 1 < chars.len() && chars[i + 1].1 == '¹' {
                    let end = chars[i + 1].0 + chars[i + 1].1.len_utf8();
                    tokens.push(Token::new(TokenKind::Reciprocal, start, end));
                    i += 2;
                    continue;
                }
                return Err(CasioError::with_span(
                    CasioErrorCode::SyntaxError,
                    start,
                    start + ch.len_utf8(),
                ));
            }
            _ => {}
        }

        if let Some(exp) = engineer_symbol_exp(ch) {
            tokens.push(Token::new(TokenKind::EngPrefix(exp), start, start + ch.len_utf8()));
            i += 1;
            continue;
        }

        // 3. Identifiers, multi-char functions, CONST(...), CONV(...), variables, nPr/nCr, SI prefixes
        if ch.is_ascii_alphabetic() {
            let (tok, next_i) =
                scan_identifier(input, &chars, i, tokens.last())?;
            tokens.push(tok);
            i = next_i;
            continue;
        }

        return Err(CasioError::with_span(
            CasioErrorCode::SyntaxError,
            start,
            start + ch.len_utf8(),
        ));
    }

    Ok(tokens)
}

fn scan_number_or_special(
    input: &str,
    chars: &[(usize, char)],
    start_i: usize,
) -> Result<(Token, usize), CasioError> {
    let start_byte = chars[start_i].0;
    let mut i = start_i;

    while i < chars.len() && chars[i].1.is_ascii_digit() {
        i += 1;
    }

    // Sexagesimal literal: `a°b'c"`, or `a◦b◦c◦` as the `°'"` key types it. The seconds may be left out.
    if let Some((min_end, min)) = sexagesimal_part(input, chars, i, &['°', '◦'], &['\'', '′', '◦']) {
        let deg = input[start_byte..chars[i].0].to_string();
        let (last, sec) = sexagesimal_part(input, chars, min_end, &['\'', '′', '◦'], &['"', '″', '◦'])
            .unwrap_or_else(|| (min_end, "0".to_string()));
        let end_byte = chars[last].0 + chars[last].1.len_utf8();
        if let Some(&(at, c)) = chars.get(last + 1)
            && (c.is_ascii_digit() || c == '.')
        {
            return Err(CasioError::with_span(CasioErrorCode::SyntaxError, at, at + 1));
        }
        let kind = TokenKind::Sexagesimal { deg, min, sec };
        return Ok((Token::new(kind, start_byte, end_byte), last + 1));
    }

    // Decimal fraction / recurring decimal `0.(3)` or `1.2(34)`
    if i < chars.len() && chars[i].1 == '.' {
        let int_end = chars[i].0;
        i += 1;
        let frac_start_i = i;
        while i < chars.len() && chars[i].1.is_ascii_digit() {
            i += 1;
        }
        // Check recurring `(...digits...)` immediately after `.` or fractional digits
        if i < chars.len() && matches!(chars[i].1, '(' | '₍') {
            let mut r = i + 1;
            while r < chars.len() && chars[r].1.is_ascii_digit() {
                r += 1;
            }
            if r > i + 1 && r < chars.len() && matches!(chars[r].1, ')' | '₎') {
                let int_part = input[start_byte..int_end].to_string();
                let non_repeat = if frac_start_i < i {
                    input[chars[frac_start_i].0..chars[i].0].to_string()
                } else {
                    String::new()
                };
                let repeat = input[chars[i + 1].0..chars[r].0].to_string();
                let end_byte = chars[r].0 + chars[r].1.len_utf8();
                return Ok((
                    Token::new(
                        TokenKind::Recurring {
                            int_part,
                            non_repeat,
                            repeat,
                        },
                        start_byte,
                        end_byte,
                    ),
                    r + 1,
                ));
            }
        }
    }

    // Scientific notation literal `2E3`, `1e-7`, `1E-60` (binds atomically!)
    if i < chars.len() && matches!(chars[i].1, 'e' | 'E') {
        let mut e_i = i + 1;
        if e_i < chars.len() && matches!(chars[e_i].1, '+' | '-' | '−') {
            e_i += 1;
        }
        let exp_digits_start = e_i;
        while e_i < chars.len() && chars[e_i].1.is_ascii_digit() {
            e_i += 1;
        }
        if e_i > exp_digits_start {
            let end_byte = if e_i < chars.len() {
                chars[e_i].0
            } else {
                input.len()
            };
            // `7E3` `×10ˣ`: no number has two exponents
            if let Some(&(at, 'E')) = chars.get(e_i) {
                return Err(CasioError::with_span(CasioErrorCode::SyntaxError, at, at + 1));
            }
            let normalized = input[start_byte..end_byte].replace('−', "-");
            return Ok((
                Token::new(TokenKind::SciLiteral(normalized), start_byte, end_byte),
                e_i,
            ));
        }
        // `2` `×10ˣ` without an exponent. The variable E comes after a mark: `2⁢E`
        if chars[i].1 == 'E' {
            let at = chars[i].0;
            return Err(CasioError::with_span(CasioErrorCode::SyntaxError, at, at + 1));
        }
    }

    let end_byte = if i < chars.len() {
        chars[i].0
    } else {
        input.len()
    };
    Ok((
        Token::new(
            TokenKind::Number(input[start_byte..end_byte].to_string()),
            start_byte,
            end_byte,
        ),
        i,
    ))
}

/// Digits after the mark at `mark`, up to the next mark: where that one is, and the digits.
fn sexagesimal_part(
    input: &str,
    chars: &[(usize, char)],
    mark: usize,
    opening: &[char],
    closing: &[char],
) -> Option<(usize, String)> {
    chars.get(mark).filter(|(_, c)| opening.contains(c))?;
    let rest = &chars[mark + 1..];
    let len = rest.iter().take_while(|(_, c)| c.is_ascii_digit() || *c == '.').count();
    let (end, _) = rest.get(len).filter(|(_, c)| len > 0 && closing.contains(c))?;
    Some((mark + 1 + len, input[rest[0].0..*end].to_string()))
}

/// Names that `OPTN` types in Statistics, longest first where one starts like another.
const STAT_VALUES: [&str; 30] = [
    "min(x)", "max(x)", "min(y)", "max(y)", "Σx²y", "Σx²", "Σx³", "Σx⁴", "Σxy", "Σx", "Σy²", "Σy",
    "σ²x", "σ²y", "σx", "σy", "s²x", "s²y", "sx", "sy", "x̄", "ȳ", "Med", "Q₁", "Q₃", "n", "a", "b",
    "c", "r",
];
const STAT_ESTIMATES: [&str; 5] = ["x̂₁", "x̂₂", "x̂", "ŷ", "▸t"];
const STAT_AREAS: [&str; 3] = ["P(", "Q(", "R("];
/// Functions that start with the name of a coefficient.
const NOT_A_COEFFICIENT: [&str; 7] = ["asin", "acos", "atan", "abs", "cos", "cbrt", "root"];

fn scan_statistics_word(rest: &str, start: usize) -> Option<Token> {
    let find = |names: &[&'static str]| {
        names.iter().copied().find(|name| rest.starts_with(name))
    };
    let (kind, len) = if let Some(name) = find(&STAT_ESTIMATES) {
        (TokenKind::StatEstimate(name), name.len())
    } else if let Some(area) = find(&STAT_AREAS) {
        (TokenKind::Func(area[..1].to_string()), 1)
    } else if find(&NOT_A_COEFFICIENT).is_none() {
        let name = find(&STAT_VALUES)?;
        (TokenKind::Stat(name), name.len())
    } else {
        return None;
    };
    Some(Token::new(kind, start, start + len))
}

fn scan_identifier(
    input: &str,
    chars: &[(usize, char)],
    start_i: usize,
    prev: Option<&Token>,
) -> Result<(Token, usize), CasioError> {
    let start_byte = chars[start_i].0;

    // Special syntax: `CONST(...)` and `CONV(...)`
    let rest = &input[start_byte..];
    for name in ["CONST(", "CONV("] {
        let Some(after) = rest.strip_prefix(name) else {
            continue;
        };
        // Units have parentheses of their own: `CONV(gal(US)▸L)`
        let Some((inner, tail)) = group(after) else {
            return Err(CasioError::with_span(
                CasioErrorCode::SyntaxError,
                start_byte,
                input.len(),
            ));
        };
        let symbol = inner.trim().to_string();
        let kind = if name == "CONST(" {
            TokenKind::ConstRef(symbol)
        } else {
            TokenKind::ConvOp(symbol)
        };
        let end_byte = input.len() - tail.len();
        let next_i = advance_to_byte(chars, start_i, end_byte);
        return Ok((Token::new(kind, start_byte, end_byte), next_i));
    }

    // Check longest known keywords / multi-char functions first
    let known_funcs: &[(&str, &str)] = &[
        ("integrate", "integrate"),
        ("Identity", "Identity"),
        ("log_base", "log_base"),
        ("RanInt#", "RanInt#"),
        ("Conjg", "Conjg"),
        ("Angle", "Angle"),
        ("UnitV", "UnitV"),
        ("asinh", "asinh"),
        ("acosh", "acosh"),
        ("atanh", "atanh"),
        ("Ran#", "Ran#"),
        ("sinh", "sinh"),
        ("cosh", "cosh"),
        ("tanh", "tanh"),
        ("asin", "asin"),
        ("acos", "acos"),
        ("atan", "atan"),
        ("sqrt", "sqrt"),
        ("cbrt", "cbrt"),
        ("diff", "diff"),
        ("prod", "prod"),
        ("Intg", "Intg"),
        ("sin", "sin"),
        ("cos", "cos"),
        ("tan", "tan"),
        ("log", "log"),
        ("Abs", "Abs"),
        ("abs", "Abs"),
        ("Arg", "Arg"),
        ("ReP", "ReP"),
        ("ImP", "ImP"),
        ("Det", "Det"),
        ("Trn", "Trn"),
        ("Int", "Int"),
        ("Rnd", "Rnd"),
        ("Pol", "Pol"),
        ("Rec", "Rec"),
        ("GCD", "GCD"),
        ("LCM", "LCM"),
        ("sum", "sum"),
        ("root", "root"),
        ("ln", "ln"),
    ];

    // Check PreAns / Ans / Matrix / Vector identifiers before single letters
    for (kw, kind) in [("PreAns", TokenKind::PreAns), ("Ans", TokenKind::Ans)] {
        // No word starts with these two, so `Ansx` is Ans×x
        if rest.starts_with(kw) {
            let end_byte = start_byte + kw.len();
            let token = Token::new(kind, start_byte, end_byte);
            return Ok((token, advance_to_byte(chars, start_i, end_byte)));
        }
    }
    if let Some(tok) = try_keyword(chars, start_i, rest, "MatAns", TokenKind::MatAns) {
        return Ok(tok);
    }
    if let Some(tok) = try_keyword(chars, start_i, rest, "VctAns", TokenKind::VctAns) {
        return Ok(tok);
    }
    if let Some(tok) = try_keyword(chars, start_i, rest, "MatA", TokenKind::Mat(MatSlot::MatA)) {
        return Ok(tok);
    }
    if let Some(tok) = try_keyword(chars, start_i, rest, "MatB", TokenKind::Mat(MatSlot::MatB)) {
        return Ok(tok);
    }
    if let Some(tok) = try_keyword(chars, start_i, rest, "MatC", TokenKind::Mat(MatSlot::MatC)) {
        return Ok(tok);
    }
    if let Some(tok) = try_keyword(chars, start_i, rest, "MatD", TokenKind::Mat(MatSlot::MatD)) {
        return Ok(tok);
    }
    if let Some(tok) = try_keyword(chars, start_i, rest, "VctA", TokenKind::Vct(VctSlot::VctA)) {
        return Ok(tok);
    }
    if let Some(tok) = try_keyword(chars, start_i, rest, "VctB", TokenKind::Vct(VctSlot::VctB)) {
        return Ok(tok);
    }
    if let Some(tok) = try_keyword(chars, start_i, rest, "VctC", TokenKind::Vct(VctSlot::VctC)) {
        return Ok(tok);
    }
    if let Some(tok) = try_keyword(chars, start_i, rest, "VctD", TokenKind::Vct(VctSlot::VctD)) {
        return Ok(tok);
    }
    if let Some(tok) = try_keyword(chars, start_i, rest, "pi", TokenKind::Pi) {
        return Ok(tok);
    }

    for &(kw, canonical) in known_funcs {
        if rest.starts_with(kw) {
            let end_byte = start_byte + kw.len();
            // Ensure word boundary (next char is not alphanumeric/underscore, unless it's `Ran#` or `(`)
            let next_ch = input[end_byte..].chars().next();
            let valid_boundary = kw == "Ran#"
                || kw == "RanInt#"
                || !matches!(next_ch, Some(c) if c.is_ascii_alphanumeric() || c == '_');
            if valid_boundary {
                let next_i = advance_to_byte(chars, start_i, end_byte);
                return Ok((
                    Token::new(TokenKind::Func(canonical.to_string()), start_byte, end_byte),
                    next_i,
                ));
            }
        }
    }

    // Single character tokens: nPr (`P`), nCr (`C`), angle overrides (`r`, `g`), SI prefixes, vars, `i`
    let ch = chars[start_i].1;
    let end_byte = start_byte + ch.len_utf8();
    let prev_is_value = prev.is_some_and(|t| is_value_ending(&t.kind));
    let next_is_digit_or_lparen = chars
        .get(start_i + 1)
        .is_some_and(|&(_, c)| c.is_ascii_digit() || c == '(');

    // Combinatorics `10P4`, `10C4`. The mark says that the variable C was typed
    let marked = start_i > 0 && chars[start_i - 1].1 == INVISIBLE_TIMES;
    if prev_is_value && next_is_digit_or_lparen && !marked {
        if ch == 'P' {
            return Ok((Token::new(TokenKind::NPr, start_byte, end_byte), start_i + 1));
        }
        if ch == 'C' {
            return Ok((Token::new(TokenKind::NCr, start_byte, end_byte), start_i + 1));
        }
    }

    // Angle unit overrides `r` (radian) and `g` (gradian) after a value
    if prev_is_value && ch == 'r' {
        return Ok((
            Token::new(TokenKind::AngleOverride(AngleUnit::Radian), start_byte, end_byte),
            start_i + 1,
        ));
    }
    if prev_is_value && ch == 'g' {
        return Ok((
            Token::new(TokenKind::AngleOverride(AngleUnit::Gradian), start_byte, end_byte),
            start_i + 1,
        ));
    }

    // Plain-text spellings of SI prefixes. `M` and `E` are always variables here: the calculator
    // writes those prefixes bold (`𝐌`, `𝐄`), which `engineer_symbol_exp` handles.
    if prev_is_value {
        let si_exp = match ch {
            'f' => Some(-15),
            'p' => Some(-12),
            'n' => Some(-9),
            'm' => Some(-3),
            'k' => Some(3),
            'G' => Some(9),
            'T' => Some(12),
            'P' => Some(15),
            _ => None,
        };
        if let Some(e) = si_exp {
            return Ok((
                Token::new(TokenKind::EngPrefix(e), start_byte, end_byte),
                start_i + 1,
            ));
        }
    }

    // Euler's constant `e`
    if ch == 'e' {
        return Ok((Token::new(TokenKind::EulerE, start_byte, end_byte), start_i + 1));
    }

    // Imaginary unit `i`
    if ch == 'i' {
        return Ok((Token::new(TokenKind::ImagI, start_byte, end_byte), start_i + 1));
    }

    // Independent memory `M`
    if ch == 'M' {
        return Ok((Token::new(TokenKind::MemM, start_byte, end_byte), start_i + 1));
    }

    // 9 scalar variables `A–F, x, y, z`
    let mut single_buf = [0u8; 4];
    let s = ch.encode_utf8(&mut single_buf);
    if let Some(slot) = VarSlot::parse(s) {
        return Ok((
            Token::new(TokenKind::Var(slot), start_byte, end_byte),
            start_i + 1,
        ));
    }

    Err(CasioError::with_span(
        CasioErrorCode::SyntaxError,
        start_byte,
        end_byte,
    ))
}

fn try_keyword(
    chars: &[(usize, char)],
    start_i: usize,
    rest: &str,
    kw: &str,
    kind: TokenKind,
) -> Option<(Token, usize)> {
    if !rest.starts_with(kw) {
        return None;
    }
    let start_byte = chars[start_i].0;
    let end_byte = start_byte + kw.len();
    let next_ch = rest[kw.len()..].chars().next();
    if matches!(next_ch, Some(c) if c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let next_i = advance_to_byte(chars, start_i, end_byte);
    Some((Token::new(kind, start_byte, end_byte), next_i))
}

fn advance_to_byte(chars: &[(usize, char)], start_i: usize, target_byte: usize) -> usize {
    let mut idx = start_i;
    while idx < chars.len() && chars[idx].0 < target_byte {
        idx += 1;
    }
    idx
}

fn is_value_ending(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Number(_)
            | TokenKind::SciLiteral(_)
            | TokenKind::Recurring { .. }
            | TokenKind::Sexagesimal { .. }
            | TokenKind::Pi
            | TokenKind::EulerE
            | TokenKind::ImagI
            | TokenKind::ConstRef(_)
            | TokenKind::Var(_)
            | TokenKind::MemM
            | TokenKind::Ans
            | TokenKind::PreAns
            | TokenKind::Mat(_)
            | TokenKind::MatAns
            | TokenKind::Vct(_)
            | TokenKind::VctAns
            | TokenKind::Stat(_)
            | TokenKind::StatEstimate(_)
            | TokenKind::RParen
            | TokenKind::Bang
            | TokenKind::Percent
            | TokenKind::Square
            | TokenKind::Cube
            | TokenKind::Reciprocal
            | TokenKind::AngleOverride(_)
            | TokenKind::EngPrefix(_)
            | TokenKind::ConvOp(_)
    )
}

fn is_implicit_mul_rhs_start(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::LParen
            | TokenKind::Pi
            | TokenKind::EulerE
            | TokenKind::ImagI
            | TokenKind::ConstRef(_)
            | TokenKind::Var(_)
            | TokenKind::MemM
            | TokenKind::Ans
            | TokenKind::PreAns
            | TokenKind::Mat(_)
            | TokenKind::MatAns
            | TokenKind::Vct(_)
            | TokenKind::VctAns
            | TokenKind::Stat(_)
            | TokenKind::Func(_)
    )
}

/// Inserts `TokenKind::ImplicitMul` (Level 7) between adjacent value-ending and RHS-starting tokens
/// (e.g. `2(1+2)` -> `2 ⊗ (1+2)`, `2π` -> `2 ⊗ π`, `2A` -> `2 ⊗ A`, `2sin(30)` -> `2 ⊗ sin(30)`).
fn insert_implicit_multiplication(tokens: &mut Vec<Token>) {
    if tokens.len() < 2 {
        return;
    }
    let mut out: Vec<Token> = Vec::with_capacity(tokens.len() + 8);
    for tok in tokens.drain(..) {
        if let Some(prev) = out.last()
            && is_value_ending(&prev.kind)
            && is_implicit_mul_rhs_start(&tok.kind)
        {
            out.push(Token::new(TokenKind::ImplicitMul, prev.end, tok.start));
        }
        out.push(tok);
    }
    *tokens = out;
}

/// Text up to the `)` that closes the group `s` starts in, and the text after it.
pub(crate) fn group(s: &str) -> Option<(&str, &str)> {
    let mut depth = 0usize;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' if depth == 0 => return Some((&s[..i], &s[i + 1..])),
            ')' => depth -= 1,
            _ => {}
        }
    }
    None
}
