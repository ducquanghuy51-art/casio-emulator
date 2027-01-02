//! Expression editor of the Casio fx-580VN X: 2D templates in `MathI`, one line of text in `LineI`.
//!
//! The line is a list of elements. A key adds one element, and `◀`, `▶` and `DEL` work on whole
//! elements (`sin(`, `Ans`, a slot border), as on the calculator. Modes read the line through
//! [`ExprEditor::flatten_with_cursor`].

use crate::controller::keymap::TemplateKind;
use crate::parser::lexer::group;
use crate::types::{EXPONENT_MARK, INVISIBLE_TIMES, LineSyntax, VarSlot};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Element {
    Text(String),
    /// Start of a template. Its slots are separated by `NextSlot` and end at `Close`.
    Open(TemplateKind),
    NextSlot,
    Close,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Snapshot {
    line: Vec<Element>,
    caret: usize,
}

/// Interactive expression editor supporting `MathI` templates and `LineI` text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExprEditor {
    line: Vec<Element>,
    /// Index of the element after the caret.
    caret: usize,
    overwrite_mode: bool,
    undo_stack: Vec<Snapshot>,
}

/// Template around an element position.
struct Enclosing {
    open: usize,
    /// Positions of the slot borders: every `NextSlot`, then `Close`.
    borders: Vec<usize>,
    slot: usize,
}

impl ExprEditor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.line.clear();
        self.caret = 0;
        self.undo_stack.clear();
    }

    pub fn set_text(&mut self, text: &str, syntax: LineSyntax) {
        self.clear();
        self.line = split_elements(text, syntax);
        self.caret = self.line.len();
    }

    pub fn is_empty(&self) -> bool {
        self.line.is_empty()
    }

    /// Byte offset of the caret inside `to_expression_string()`.
    pub fn cursor_index(&self) -> usize {
        self.flatten_with_cursor().1
    }

    pub fn toggle_overwrite(&mut self) {
        self.overwrite_mode = !self.overwrite_mode;
    }

    pub fn is_overwrite(&self) -> bool {
        self.overwrite_mode
    }

    /// Puts the caret before the element that holds byte `byte_pos` of `to_expression_string()`.
    pub fn set_cursor_clamped(&mut self, byte_pos: usize) {
        let (_, starts) = self.flatten();
        self.caret = starts.iter().rposition(|&start| start <= byte_pos).unwrap_or(0);
    }

    fn save_undo(&mut self) {
        if self.undo_stack.len() >= 32 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(Snapshot { line: self.line.clone(), caret: self.caret });
    }

    pub fn undo(&mut self) {
        if let Some(Snapshot { line, caret }) = self.undo_stack.pop() {
            self.line = line;
            self.caret = caret;
        }
    }

    /// Inserts one key's text at the caret.
    pub fn insert_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.save_undo();
        if self.overwrite_mode && matches!(self.line.get(self.caret), Some(Element::Text(_))) {
            self.line.remove(self.caret);
        }
        // The constant 𝑒 and the variable E are not the exponent mark of `2E3`
        let element = if text == "e" { format!("{INVISIBLE_TIMES}e") } else { text.to_string() };
        self.line.insert(self.caret, Element::Text(element));
        self.caret += 1;
    }

    /// Inserts what a text key types. In `MathI` a power with nothing in front of it opens an empty
    /// base and leaves the caret there (`06-primary-square-2d.png`).
    pub fn insert_key(&mut self, text: &str, math_input: bool) {
        let needs_base =
            math_input && ["²", "³", "⁻¹"].contains(&text) && !self.caret_follows_value();
        self.insert_text(text);
        if needs_base {
            self.caret -= 1;
        }
    }

    pub fn insert_var(&mut self, slot: VarSlot) {
        match slot {
            VarSlot::E => self.insert_text(&format!("{INVISIBLE_TIMES}E")),
            _ => self.insert_text(slot.name()),
        }
    }

    /// Opens a 2D `MathI` template, or inserts its one-line form when `math_input` is false.
    pub fn insert_template(&mut self, kind: TemplateKind, math_input: bool) {
        if !math_input {
            // Recurring decimals are typed in `MathI` only: nothing happens here
            self.insert_text(linear_form(kind));
            return;
        }
        // `1 [a/b] 2` continues the value as `1/2`; elsewhere the key opens the fraction ■/□
        if kind == TemplateKind::Frac && self.caret_follows_value() {
            self.insert_text("/");
            return;
        }
        self.save_undo();
        let mut template = vec![Element::Open(kind)];
        template.extend((1..slot_count(kind)).map(|_| Element::NextSlot));
        template.push(Element::Close);
        self.line.splice(self.caret..self.caret, template);
        self.caret += 1;
    }

    fn caret_follows_value(&self) -> bool {
        match self.caret.checked_sub(1).map(|i| &self.line[i]) {
            Some(Element::Close) => true,
            Some(Element::Text(t)) if t == "÷R" => false,
            Some(Element::Text(t)) => t.chars().next_back().is_some_and(|c| {
                c.is_ascii_alphanumeric() || matches!(c, ')' | '²' | '³' | '¹' | 'π' | '!' | '%')
            }),
            _ => false,
        }
    }

    fn enclosing(&self) -> Option<Enclosing> {
        let mut depth = 0usize;
        let open = (0..self.caret).rev().find(|&i| match self.line[i] {
            Element::Close => {
                depth += 1;
                false
            }
            Element::Open(_) if depth == 0 => true,
            Element::Open(_) => {
                depth -= 1;
                false
            }
            _ => false,
        })?;
        let borders = self.borders(open);
        let slot = borders.iter().filter(|&&b| b < self.caret).count();
        Some(Enclosing { open, borders, slot })
    }

    fn borders(&self, open: usize) -> Vec<usize> {
        let mut depth = 0usize;
        let mut borders = Vec::new();
        for (i, element) in self.line.iter().enumerate().skip(open + 1) {
            match element {
                Element::Open(_) => depth += 1,
                Element::NextSlot if depth == 0 => borders.push(i),
                Element::Close if depth == 0 => {
                    borders.push(i);
                    break;
                }
                Element::Close => depth -= 1,
                _ => {}
            }
        }
        borders
    }

    /// `▼` inside a template with two slots above each other; `true` when the caret moved.
    pub fn move_down_slot(&mut self) -> bool {
        self.move_vertically(|(upper, lower)| (upper, lower))
    }

    pub fn move_up_slot(&mut self) -> bool {
        self.move_vertically(|(upper, lower)| (lower, upper))
    }

    /// `direction` turns the pair (upper slot, lower slot) into (from, to).
    fn move_vertically(&mut self, direction: fn((usize, usize)) -> (usize, usize)) -> bool {
        let Some(at) = self.enclosing() else {
            return false;
        };
        let stacked = match self.line[at.open] {
            Element::Open(TemplateKind::Frac) => (0, 1),
            Element::Open(TemplateKind::MixedFrac) => (1, 2), // slot 0 is the whole part
            Element::Open(TemplateKind::Integrate | TemplateKind::Sum | TemplateKind::Prod) => (2, 1),
            _ => return false,
        };
        let (from, to) = direction(stacked);
        if at.slot != from {
            return false;
        }
        self.caret = at.borders[to];
        true
    }

    pub fn move_right(&mut self) {
        self.caret = (self.caret + 1).min(self.line.len());
    }

    pub fn move_left(&mut self) {
        self.caret = self.caret.saturating_sub(1);
    }

    /// `SHIFT ◀`: just before the template around the caret, else to the start of the line.
    pub fn jump_left(&mut self) {
        self.caret = self.enclosing().map_or(0, |at| at.open);
    }

    /// `SHIFT ▶`: just after the template around the caret, else to the end of the line.
    pub fn jump_right(&mut self) {
        self.caret = match self.enclosing() {
            Some(at) => at.borders.last().map_or(self.line.len(), |close| close + 1),
            None => self.line.len(),
        };
    }

    pub fn move_to_start(&mut self) {
        self.caret = 0;
    }

    pub fn move_to_end(&mut self) {
        self.caret = self.line.len();
    }

    /// Deletes the element before the caret. After a template it works on the template's last slot,
    /// at the start of a template it removes the template and keeps what the slots hold.
    pub fn delete_back(&mut self) {
        if self.caret == 0 {
            return;
        }
        self.save_undo();
        if self.line[self.caret - 1] == Element::Close {
            self.caret -= 1;
        }
        match self.line[self.caret - 1] {
            Element::Text(_) => {
                self.caret -= 1;
                self.line.remove(self.caret);
            }
            Element::Open(_) => {
                self.caret -= 1;
                for border in self.borders(self.caret).into_iter().rev() {
                    self.line.remove(border);
                }
                self.line.remove(self.caret);
            }
            Element::NextSlot | Element::Close => self.caret -= 1,
        }
    }

    /// Expression text for the parser and the mode evaluators.
    pub fn to_expression_string(&self) -> String {
        self.flatten().0
    }

    /// The expression text and the caret as a byte offset in it.
    pub fn flatten_with_cursor(&self) -> (String, usize) {
        let (text, starts) = self.flatten();
        let caret = starts[self.caret];
        (text, caret)
    }

    /// The expression text and the byte offset where each element starts, then the text length.
    /// Parentheses left open inside a slot are closed at its end.
    fn flatten(&self) -> (String, Vec<usize>) {
        let mut text = String::new();
        let mut starts = Vec::with_capacity(self.line.len() + 1);
        // (template, slot, parentheses open in that slot)
        let mut open: Vec<(TemplateKind, usize, usize)> = Vec::new();
        for element in &self.line {
            starts.push(text.len());
            match element {
                Element::Text(t) => {
                    let after_digit =
                        text.ends_with(|c: char| c.is_ascii_digit() || c == '.');
                    separate_group(&mut text, t);
                    text.push_str(match t.as_str() {
                        EXPONENT_MARK if after_digit => "E",
                        t if after_digit => t,
                        t => t.trim_start_matches(INVISIBLE_TIMES),
                    });
                    if let Some((_, _, depth)) = open.last_mut() {
                        for c in t.chars() {
                            match c {
                                '(' => *depth += 1,
                                ')' => *depth = depth.saturating_sub(1),
                                _ => {}
                            }
                        }
                    }
                }
                Element::Open(kind) => {
                    separate_group(&mut text, template_head(*kind));
                    text.push_str(template_head(*kind));
                    open.push((*kind, 0, 0));
                }
                Element::NextSlot => {
                    if let Some((kind, slot, depth)) = open.last_mut() {
                        text.push_str(&")".repeat(*depth));
                        text.push_str(slot_separator(*kind));
                        *slot += 1;
                        *depth = 0;
                    }
                }
                Element::Close => {
                    if let Some((kind, _, depth)) = open.pop() {
                        text.push_str(&")".repeat(depth));
                        text.push(template_end(kind));
                    }
                }
            }
        }
        starts.push(text.len());
        (text, starts)
    }

    /// Text typed so far with the caret position in characters, `None` before the first key.
    pub fn typed(&self) -> Option<(String, usize)> {
        let (text, offset) = self.flatten_with_cursor();
        let caret = text[..offset].chars().count();
        (!self.is_empty()).then_some((text, caret))
    }
}

fn slot_count(kind: TemplateKind) -> usize {
    match kind {
        TemplateKind::Sqrt
        | TemplateKind::Cbrt
        | TemplateKind::Pow
        | TemplateKind::ExpE
        | TemplateKind::Exp10
        | TemplateKind::Abs
        | TemplateKind::Recurring => 1,
        TemplateKind::Diff | TemplateKind::LogBase | TemplateKind::NthRoot | TemplateKind::Frac => 2,
        TemplateKind::MixedFrac
        | TemplateKind::Integrate
        | TemplateKind::Sum
        | TemplateKind::Prod => 3,
    }
}

fn template_head(kind: TemplateKind) -> &'static str {
    match kind {
        TemplateKind::Sqrt => "√(",
        TemplateKind::Cbrt => "∛(",
        TemplateKind::Pow => "^(",
        TemplateKind::ExpE => "e^(",
        TemplateKind::Exp10 => "⏨^(",
        TemplateKind::Frac | TemplateKind::MixedFrac => "(",
        TemplateKind::LogBase => "log_base(",
        TemplateKind::NthRoot => "root(",
        TemplateKind::Integrate => "integrate(",
        TemplateKind::Diff => "diff(",
        TemplateKind::Sum => "sum(",
        TemplateKind::Prod => "prod(",
        TemplateKind::Abs => "Abs(",
        TemplateKind::Recurring => "₍",
    }
}

const fn template_end(kind: TemplateKind) -> char {
    match kind {
        TemplateKind::Recurring => '₎',
        _ => ')',
    }
}

/// Two products that plain text writes like something else, kept apart by a mark: `1.5(3)` and the
/// recurring decimal `1.5₍3₎`, the coefficient `a` before `cos(` and the function `acos(`.
fn separate_group(text: &mut String, next: &str) {
    let number = text.trim_end_matches(|c: char| c.is_ascii_digit());
    if (next.starts_with('(') && number.ends_with('.'))
        || (text.ends_with('a') && starts_trigonometric(next))
    {
        text.push(INVISIBLE_TIMES);
    }
}

fn starts_trigonometric(text: &str) -> bool {
    ["sin", "cos", "tan"].iter().any(|name| text.starts_with(name))
}

fn slot_separator(kind: TemplateKind) -> &'static str {
    match kind {
        TemplateKind::Frac => ")/(",
        TemplateKind::MixedFrac => ")⌟(",
        _ => ",",
    }
}

/// What the template keys type in `LineI`.
fn linear_form(kind: TemplateKind) -> &'static str {
    match kind {
        TemplateKind::Frac | TemplateKind::MixedFrac => "⌟",
        TemplateKind::LogBase => "log(",
        TemplateKind::NthRoot => "ˣ√(",
        TemplateKind::Recurring => "",
        _ => template_head(kind),
    }
}

/// Templates written as a call, longest head first.
const CALL_TEMPLATES: [TemplateKind; 12] = [
    TemplateKind::Integrate,
    TemplateKind::LogBase,
    TemplateKind::NthRoot,
    TemplateKind::Diff,
    TemplateKind::Prod,
    TemplateKind::Sum,
    TemplateKind::Abs,
    TemplateKind::Exp10,
    TemplateKind::ExpE,
    TemplateKind::Sqrt,
    TemplateKind::Cbrt,
    TemplateKind::Pow,
];

/// Words that one key or menu item types, longest first where one starts like another.
const WORDS: &[&str] = &[
    "integrate(", "Identity(", "log_base(", "RanInt#(", "Conjg(", "Angle(", "UnitV(", "asinh(",
    "acosh(", "atanh(", "PreAns", "MatAns", "VctAns", "▶r∠θ", "▶a+bi", "diff(", "prod(", "root(",
    "sinh(", "cosh(", "tanh(", "asin(", "acos(", "atan(", "Intg(", "Ran#", "MatA", "MatB", "MatC",
    "MatD", "VctA", "VctB", "VctC", "VctD", "sin(", "cos(", "tan(", "log(", "Abs(", "Arg(", "ReP(",
    "ImP(", "Det(", "Trn(", "Int(", "Rnd(", "Pol(", "Rec(", "GCD(", "LCM(", "Ref(", "sum(", "Rref(",
    "Ans", "ln(", "⏨^(", "e^(", "ˣ√(", "√(", "∛(", "^(", "⁻¹", "÷R", "min(x)",
    "max(x)", "min(y)", "max(y)", "Σx²y", "Σx²", "Σx³", "Σx⁴", "Σxy", "Σx", "Σy²", "Σy", "σ²x", "σ²y",
    "σx", "σy", "s²x", "s²y", "sx", "sy", "x̂₁", "x̂₂", "x̂", "ŷ", "x̄", "ȳ", "Med", "Q₁", "Q₃", "P(",
    "Q(", "R(", "▸t",
];

/// Splits a finished line (history, `STO`) back into elements.
fn split_elements(text: &str, syntax: LineSyntax) -> Vec<Element> {
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        if syntax == LineSyntax::Math
            && let Some((template, after)) =
                split_template(rest.strip_prefix(INVISIBLE_TIMES).unwrap_or(rest))
        {
            out.extend(template);
            rest = after;
            continue;
        }
        // `separate_group` writes this mark again
        if let Some(after) = rest.strip_prefix(INVISIBLE_TIMES)
            && (after.starts_with('(') || starts_trigonometric(after))
        {
            rest = after;
            continue;
        }
        let len = word_len(rest);
        let word = &rest[..len];
        let after_digit = text[..text.len() - rest.len()]
            .ends_with(|c: char| c.is_ascii_digit() || c == '.');
        out.push(Element::Text(match word {
            "E" if syntax == LineSyntax::BaseN => word.to_string(),
            "E" if after_digit => EXPONENT_MARK.to_string(),
            "E" | "e" => format!("{INVISIBLE_TIMES}{word}"),
            _ => word.to_string(),
        }));
        rest = &rest[len..];
    }
    out
}

fn word_len(rest: &str) -> usize {
    for name in ["CONST(", "CONV("] {
        if let Some((_, after)) = rest.strip_prefix(name).and_then(group) {
            return rest.len() - after.len();
        }
    }
    let marker = if rest.starts_with(INVISIBLE_TIMES) { INVISIBLE_TIMES.len_utf8() } else { 0 };
    WORDS.iter().find(|w| rest.starts_with(**w)).map_or_else(
        || marker + rest[marker..].chars().next().map_or(0, char::len_utf8),
        |w| w.len(),
    )
}

/// Reads one template at the start of `rest`.
fn split_template(rest: &str) -> Option<(Vec<Element>, &str)> {
    if let Some((digits, after)) = rest.strip_prefix('₍').and_then(|r| r.split_once('₎')) {
        let mut out = vec![Element::Open(TemplateKind::Recurring)];
        out.extend(split_elements(digits, LineSyntax::Math));
        out.push(Element::Close);
        return Some((out, after));
    }
    let (kind, slots, after) = CALL_TEMPLATES
        .iter()
        .find_map(|&kind| {
            let (inner, after) = group(rest.strip_prefix(template_head(kind))?)?;
            let slots = split_slots(inner);
            (slots.len() == slot_count(kind)).then_some((kind, slots, after))
        })
        .or_else(|| {
            [TemplateKind::MixedFrac, TemplateKind::Frac].into_iter().find_map(|kind| {
                let mut slots = Vec::new();
                let (first, mut after) = group(rest.strip_prefix('(')?)?;
                slots.push(first);
                while slots.len() < slot_count(kind) {
                    let (slot, tail) = group(after.strip_prefix(&slot_separator(kind)[1..])?)?;
                    slots.push(slot);
                    after = tail;
                }
                Some((kind, slots, after))
            })
        })?;
    let mut out = vec![Element::Open(kind)];
    for (i, slot) in slots.iter().enumerate() {
        if i > 0 {
            out.push(Element::NextSlot);
        }
        out.extend(split_elements(slot, LineSyntax::Math));
    }
    out.push(Element::Close);
    Some((out, after))
}

fn split_slots(inner: &str) -> Vec<&str> {
    let mut depth = 0usize;
    let mut start = 0;
    let mut slots = Vec::new();
    for (i, c) in inner.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                slots.push(&inner[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    slots.push(&inner[start..]);
    slots
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(keys: &[&str]) -> ExprEditor {
        let mut ed = ExprEditor::new();
        for key in keys {
            match *key {
                "<" => ed.move_left(),
                ">" => ed.move_right(),
                "DEL" => ed.delete_back(),
                "√" => ed.insert_template(TemplateKind::Sqrt, true),
                "^" => ed.insert_template(TemplateKind::Pow, true),
                "frac" => ed.insert_template(TemplateKind::Frac, true),
                "∫" => ed.insert_template(TemplateKind::Integrate, true),
                "0.□" => ed.insert_template(TemplateKind::Recurring, true),
                "10^" => ed.insert_template(TemplateKind::Exp10, true),
                "E" => ed.insert_var(VarSlot::E),
                "×10" => ed.insert_text(EXPONENT_MARK),
                text => ed.insert_text(text),
            }
        }
        ed
    }

    #[test]
    fn templates_are_filled_slot_by_slot() {
        let ed = typed(&["∫", "sin(", "x", ")", ">", "0", ">", "π"]);
        assert_eq!(ed.to_expression_string(), "integrate(sin(x),0,π)");
        let ed = typed(&["√", "2", ">", "+", "√", "8"]);
        assert_eq!(ed.to_expression_string(), "√(2)+√(8)");
    }

    #[test]
    fn caret_goes_back_into_a_closed_template() {
        let ed = typed(&["√", "2", ">", "<", "3"]);
        assert_eq!(ed.flatten_with_cursor(), ("√(23)".to_string(), "√(23".len()));
        // ◀ steps over `^(` as one element, never between its characters
        let ed = typed(&["2", "^", "3", ">", "<", "<", "<", "1"]);
        assert_eq!(ed.to_expression_string(), "21^(3)");
    }

    #[test]
    fn del_removes_whole_words_and_keeps_slot_contents() {
        assert_eq!(typed(&["sin(", "DEL"]).to_expression_string(), "");
        assert_eq!(typed(&["√", "2", ">", "DEL"]).to_expression_string(), "√()");
        assert_eq!(typed(&["√", "2", "<", "DEL"]).to_expression_string(), "2");
    }

    #[test]
    fn parentheses_left_open_in_a_slot_end_with_it() {
        let ed = typed(&["√", "sin(", "3", "0", ">", "+", "5"]);
        assert_eq!(ed.to_expression_string(), "√(sin(30))+5");
    }

    #[test]
    fn exponent_mark_differs_from_the_letters_e() {
        assert_eq!(typed(&["2", "×10", "3"]).to_expression_string(), "2E3");
        assert_eq!(typed(&["2", "E", "-", "3"]).to_expression_string(), "2\u{2062}E-3");
        assert_eq!(typed(&["2", "e", "-", "3"]).to_expression_string(), "2\u{2062}e-3");
        assert_eq!(typed(&["E", "+", "1"]).to_expression_string(), "E+1");
        assert_eq!(typed(&["2", "10^", "3"]).to_expression_string(), "2⏨^(3)");
    }

    #[test]
    fn recurring_digits_differ_from_a_factor_in_parentheses() {
        let recurring = typed(&["1", ".", "5", "0.□", "3", ">"]);
        assert_eq!(recurring.to_expression_string(), "1.5₍3₎");
        let product = typed(&["1", ".", "5", "(", "3", ")"]);
        assert_eq!(product.to_expression_string(), "1.5\u{2062}(3)");
        let mut line = ExprEditor::new();
        line.insert_template(TemplateKind::Recurring, false);
        assert!(line.is_empty());
    }

    #[test]
    fn a_finished_line_reads_back_into_the_same_elements() {
        for keys in [
            &["∫", "x", "²", ">", "0", ">", "1"][..],
            &["frac", "1", ">", "2", ">", "+", "√", "^", "3"][..],
            &["2", "E", "-", "Ans", "sin(", "3", ")"][..],
            &["1", ".", "0", "2", "0.□", "3", "1", "2", ">", "+", "5"][..],
            &["1", ".", "5", "(", "3", ")"][..],
        ] {
            let mut ed = typed(keys);
            let text = ed.to_expression_string();
            ed.move_to_end();
            let mut read = ExprEditor::new();
            read.set_text(&text, LineSyntax::Math);
            assert_eq!(read.line, ed.line, "{text}");
        }
    }
}
