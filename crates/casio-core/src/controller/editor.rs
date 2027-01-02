//! Expression editor of the Casio fx-580VN X: 2D templates in `MathI`, one line of text in `LineI`.
//!
//! The line is a list of elements. A key adds one element, and `◀`, `▶` and `DEL` work on whole
//! elements (`sin(`, `Ans`, a slot border), as on the calculator. Modes read the line through
//! [`ExprEditor::flatten_with_cursor`].

use std::ops::Range;

use crate::controller::keymap::{KeyAction, TemplateKind};
use crate::parser::lexer::group;
use crate::parser::starts_with_remainder_sign;
use crate::types::{EXPONENT_MARK, IMPLIED_PARENTHESIS, INVISIBLE_TIMES, LineSyntax, VarSlot};

/// Room in the line. The manual gives no number: this is the known one of the ClassWiz series.
const LINE_BYTES: usize = 199;
/// The cursor becomes a block when this much room or less is left: manual, p. 18.
const LOW_BYTES: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Element {
    Text(String),
    /// Start of a template. Its slots are separated by `NextSlot` and end at `Close`.
    Open(TemplateKind),
    NextSlot,
    Close,
}

impl Element {
    /// Each digit, symbol and function takes one byte. The manual has no sizes: two more for each box
    /// of a template is a guess.
    fn bytes(&self) -> usize {
        match self {
            Self::Text(_) => 1,
            Self::Open(kind) => 1 + 2 * slot_count(*kind),
            Self::NextSlot | Self::Close => 0,
        }
    }

    /// `²`, `³`, `⁻¹`, `!`, `%`: they belong to the value in front of them.
    fn is_postfix(&self) -> bool {
        matches!(self, Self::Text(t) if matches!(t.as_str(), "²" | "³" | "⁻¹" | "!" | "%"))
    }

    fn is_number_part(&self) -> bool {
        matches!(self, Self::Text(t) if t.chars().all(|c| c.is_ascii_digit() || c == '.'))
    }

    /// `Ans`, `π`, `𝑥`, `CONST(c₀)`…: a value in one key.
    fn is_symbol_value(&self) -> bool {
        matches!(self, Self::Text(t) if !matches!(t.as_str(), ")" | "÷R")
            && !self.is_number_part()
            && t.ends_with(|c: char| c.is_ascii_alphanumeric() || matches!(c, ')' | 'π')))
    }

    fn opens_parenthesis(&self) -> bool {
        matches!(self, Self::Text(t) if t.ends_with('('))
    }

    fn closes_parenthesis(&self) -> bool {
        matches!(self, Self::Text(t) if t == ")")
    }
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
    /// `INS` in `MathI`: the next template takes the value after the caret (manual, p. 23).
    wraps_next: bool,
    /// The line before the last key that changed it, or after it once that key is undone.
    other_line: Option<Snapshot>,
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
        self.wraps_next = false;
        self.other_line = None;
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

    /// Ends what `INS` started when `action` is not for it. Call it with every key.
    pub fn begin_key(&mut self, action: &KeyAction, math_input: bool) {
        self.overwrite_mode &= !math_input;
        self.wraps_next &=
            math_input && matches!(action, KeyAction::InsertTemplate(_) | KeyAction::ToggleIns);
    }

    /// `INS`: insert or overwrite in `LineI`. In `MathI` the next template takes the value after the
    /// caret; without one the key has no effect.
    pub fn toggle_ins(&mut self, math_input: bool) {
        if math_input {
            self.wraps_next = !self.wraps_next && self.value_end().is_some();
        } else {
            self.overwrite_mode = !self.overwrite_mode;
        }
    }

    /// The cursor of `INS`: `_` in `LineI`, `▸` in `MathI`.
    pub fn is_overwrite(&self, math_input: bool) -> bool {
        if math_input { self.wraps_next } else { self.overwrite_mode }
    }

    fn bytes_left(&self) -> usize {
        LINE_BYTES.saturating_sub(self.line.iter().map(Element::bytes).sum())
    }

    pub fn is_nearly_full(&self) -> bool {
        self.bytes_left() <= LOW_BYTES
    }

    /// Puts the caret before the element that holds byte `byte_pos` of `to_expression_string()`.
    pub fn set_cursor_clamped(&mut self, byte_pos: usize) {
        let (_, starts) = self.flatten();
        self.caret = starts.iter().rposition(|&start| start <= byte_pos).unwrap_or(0);
    }

    fn save_undo(&mut self) {
        self.other_line = Some(Snapshot { line: self.line.clone(), caret: self.caret });
    }

    /// Undoes the last key; a second time, does it again (manual, p. 23).
    pub fn undo(&mut self) {
        if let Some(Snapshot { line, caret }) = self.other_line.take() {
            self.save_undo();
            self.line = line;
            self.caret = caret;
        }
    }

    /// Inserts one key's text at the caret. A full line takes nothing more.
    pub fn insert_text(&mut self, text: &str) {
        let replaces =
            self.overwrite_mode && matches!(self.line.get(self.caret), Some(Element::Text(_)));
        if text.is_empty() || (self.bytes_left() == 0 && !replaces) {
            return;
        }
        self.wraps_next = false;
        self.save_undo();
        if replaces {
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
            math_input && ["²", "³", "⁻¹"].contains(&text) && self.value_start().is_none();
        let caret = self.caret;
        self.insert_text(text);
        if needs_base {
            self.caret = caret;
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
        if Element::Open(kind).bytes() > self.bytes_left() {
            return;
        }
        // `1 [a/b]` takes the value before the caret as the numerator; elsewhere the key opens ■/□
        let (taken, slot, next_slot) = match self.value_start() {
            _ if self.wraps_next => {
                (self.caret..self.value_end().unwrap_or(self.caret), argument_slot(kind), false)
            }
            Some(start) if kind == TemplateKind::Frac => (start..self.caret, 0, true),
            _ => (self.caret..self.caret, 0, false),
        };
        self.wraps_next = false;
        self.save_undo();
        self.caret = taken.start + 1 + if next_slot { taken.len() + 1 } else { 0 };
        let value: Vec<Element> = self.line.drain(taken.clone()).collect();
        let mut template = vec![Element::Open(kind)];
        template.extend((1..slot_count(kind)).map(|_| Element::NextSlot));
        template.push(Element::Close);
        template.splice(1 + slot..1 + slot, value);
        self.line.splice(taken.start..taken.start, template);
    }

    /// Elements of the box around the caret, or of the line.
    fn box_around_caret(&self) -> Range<usize> {
        match self.enclosing() {
            Some(at) => {
                let start = at.slot.checked_sub(1).map_or(at.open, |i| at.borders[i]) + 1;
                start..at.borders[at.slot]
            }
            None => 0..self.line.len(),
        }
    }

    /// Position of the parenthesis or template border that belongs to the one at `from`, searched
    /// forwards (from an opening one) or backwards.
    fn partner(&self, from: usize, within: &Range<usize>) -> Option<usize> {
        let first = &self.line[from];
        let forwards = matches!(first, Element::Open(_)) || first.opens_parenthesis();
        let (mut templates, mut parentheses) = (0i32, 0i32);
        let mut reached = |i: &usize| {
            match &self.line[*i] {
                Element::Open(_) => templates += 1,
                Element::Close => templates -= 1,
                // A parenthesis inside a template has no partner outside
                e if templates == 0 && e.opens_parenthesis() => parentheses += 1,
                e if templates == 0 && e.closes_parenthesis() => parentheses -= 1,
                _ => {}
            }
            templates == 0 && parentheses == 0
        };
        if forwards {
            (from..within.end).find(|i| reached(i))
        } else {
            (within.start..=from).rev().find(|i| reached(i))
        }
    }

    /// Start of the value that ends at the caret, its powers and marks included.
    fn value_start(&self) -> Option<usize> {
        let within = self.box_around_caret();
        let mut at = self.caret;
        // `²` or `^(…)` and the value in front of it
        while at > within.start {
            let last = at - 1;
            let start = match &self.line[last] {
                e if e.is_postfix() => last,
                Element::Close => self.partner(last, &within)?,
                _ => break,
            };
            at = start;
            match self.line[start] {
                Element::Open(TemplateKind::Pow) | Element::Text(_) => {}
                Element::Open(TemplateKind::Recurring) => break,
                _ => return Some(at),
            }
        }
        let typed = (at < self.caret).then_some(at);
        let Some(last) = at.checked_sub(1).filter(|&i| i >= within.start) else {
            return typed;
        };
        if self.line[last].closes_parenthesis() {
            return Some(self.partner(last, &within).unwrap_or(last));
        }
        if self.line[last].is_symbol_value() {
            return Some(last);
        }
        let number_start = |mut at: usize| {
            while at > within.start && self.line[at - 1].is_number_part() {
                at -= 1;
            }
            at
        };
        let mut start = number_start(at);
        if start == at {
            return typed;
        }
        // The digits may be an exponent: `2×10⁻³`
        let signed = start > within.start
            && matches!(&self.line[start - 1], Element::Text(t) if t == "-" || t == "−");
        if let Some(mark) = (start - usize::from(signed)).checked_sub(1)
            && mark >= within.start
            && self.line[mark] == Element::Text(EXPONENT_MARK.to_string())
        {
            start = number_start(mark);
        }
        Some(start)
    }

    /// End of the value that starts at the caret: a number, a symbol, a parenthesis, a function with
    /// its argument or a template.
    fn value_end(&self) -> Option<usize> {
        let within = self.box_around_caret();
        let first = self.line[..within.end].get(self.caret)?;
        match first {
            Element::Open(TemplateKind::Pow) => return None,
            // The repeating digits alone are no value
            Element::Open(kind) if *kind != TemplateKind::Recurring => {
                return self.partner(self.caret, &within).map(|close| close + 1);
            }
            e if e.opens_parenthesis() => {
                return Some(self.partner(self.caret, &within).map_or(within.end, |i| i + 1));
            }
            e if e.is_symbol_value() => return Some(self.caret + 1),
            _ => {}
        }
        let number_end = |mut at: usize| {
            while at < within.end && self.line[at].is_number_part() {
                at += 1;
            }
            at
        };
        let end = number_end(self.caret);
        if end == self.caret {
            return None;
        }
        match self.line[..within.end].get(end) {
            Some(Element::Open(TemplateKind::Recurring)) => {
                self.partner(end, &within).map(|close| close + 1)
            }
            Some(Element::Text(mark)) if mark == EXPONENT_MARK => {
                let sign = self.line[..within.end].get(end + 1);
                let signed = matches!(sign, Some(Element::Text(t)) if t == "-" || t == "−");
                Some(number_end(end + 1 + usize::from(signed)))
            }
            _ => Some(end),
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

    /// From the end of the line `▶` goes on at its start: manual, p. 23, `1+(2+3)+4 ▶▶▶`.
    pub fn move_right(&mut self) {
        self.caret = if self.caret < self.line.len() { self.caret + 1 } else { 0 };
    }

    pub fn move_left(&mut self) {
        self.caret = self.caret.checked_sub(1).unwrap_or(self.line.len());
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
    /// Parentheses left open inside a slot are closed at its end, and a fraction with a power gets a
    /// pair, both marked by `IMPLIED_PARENTHESIS`.
    fn flatten(&self) -> (String, Vec<usize>) {
        let mut text = String::new();
        let mut starts = Vec::with_capacity(self.line.len() + 1);
        // (template, slot, parentheses open in that slot)
        let mut open: Vec<(TemplateKind, usize, usize)> = Vec::new();
        let mut with_power = Vec::new();
        for (i, element) in self.line.iter().enumerate() {
            starts.push(text.len());
            match element {
                Element::Text(t) => {
                    let after_digit =
                        text.ends_with(|c: char| c.is_ascii_digit() || c == '.');
                    separate_group(&mut text, t);
                    let next = match self.line.get(i + 1) {
                        Some(Element::Text(next)) => next.as_str(),
                        Some(Element::Open(kind)) => template_head(*kind),
                        _ => "",
                    };
                    // `3C(2)` is a product here: the combinations of 3 and 2 are written `3𝑪2`
                    if t == "C" && !text.is_empty() && starts_number_or_group(next) {
                        text.push(INVISIBLE_TIMES);
                    }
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
                    if self.is_base_of_power(i, *kind) {
                        with_power.push(open.len());
                        text.extend([IMPLIED_PARENTHESIS, '(']);
                    }
                    text.push_str(template_head(*kind));
                    open.push((*kind, 0, 0));
                }
                Element::NextSlot => {
                    if let Some((kind, slot, depth)) = open.last_mut() {
                        close_parentheses(&mut text, *depth);
                        text.push_str(slot_separator(*kind));
                        *slot += 1;
                        *depth = 0;
                    }
                }
                Element::Close => {
                    if let Some((kind, _, depth)) = open.pop() {
                        close_parentheses(&mut text, depth);
                        text.push(template_end(kind));
                        if with_power.last() == Some(&open.len()) {
                            with_power.pop();
                            close_parentheses(&mut text, 1);
                        }
                    }
                }
            }
        }
        starts.push(text.len());
        (text, starts)
    }

    /// `²`, `^(`, `!`… right after a fraction belong to all of it.
    fn is_base_of_power(&self, open: usize, kind: TemplateKind) -> bool {
        matches!(kind, TemplateKind::Frac | TemplateKind::MixedFrac)
            && self
                .borders(open)
                .last()
                .and_then(|close| self.line.get(close + 1))
                .is_some_and(|e| e.is_postfix() || *e == Element::Open(TemplateKind::Pow))
    }

    /// Text typed so far with the caret position in characters, `None` before the first key.
    pub fn typed(&self) -> Option<(String, usize)> {
        let (text, offset) = self.flatten_with_cursor();
        let caret = text[..offset].chars().count();
        (!self.is_empty()).then_some((text, caret))
    }
}

fn close_parentheses(text: &mut String, count: usize) {
    for _ in 0..count {
        text.extend([IMPLIED_PARENTHESIS, ')']);
    }
}

/// The box that `INS` fills: the antilogarithm of `log`, the radicand of `ˣ√`, else the first one.
fn argument_slot(kind: TemplateKind) -> usize {
    usize::from(matches!(kind, TemplateKind::LogBase | TemplateKind::NthRoot))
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

fn starts_number_or_group(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '(' | IMPLIED_PARENTHESIS))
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
    "Ans", "ln(", "⏨^(", "e^(", "ˣ√(", "√(", "∛(", "^(", "⁻¹", "min(x)",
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
        // `flatten` writes this parenthesis again
        if let Some(after) = rest.strip_prefix(IMPLIED_PARENTHESIS) {
            rest = after.strip_prefix(['(', ')']).unwrap_or(after);
            continue;
        }
        // `flatten` writes this mark again
        if let Some(after) = rest.strip_prefix(INVISIBLE_TIMES)
            && (after.starts_with(['(', IMPLIED_PARENTHESIS])
                || starts_trigonometric(after)
                || after.strip_prefix('C').is_some_and(starts_number_or_group))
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
    if starts_with_remainder_sign(rest) {
        return "÷R".len();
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
        assert_eq!(ed.to_expression_string(), "√(sin(30\u{2063}))+5");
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
