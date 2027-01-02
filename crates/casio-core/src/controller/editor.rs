//! 2D (`MathI`) and 1D (`LineI`) expression editor for Casio fx-580VN X.
//!
//! Supports nested 2D math templates (`√(■)`, `∛(■)`, `x^■`, `e^■`, `10^■`, `∫_a^b(f)dx`,
//! `d/dx(f)|_a`, `Σ`, `∏`, `log_a(b)`, `|■|`), slot navigation via `KEY_LEFT`/`KEY_RIGHT`,
//! `DEL`, `INS` overwrite toggle, `UNDO`, and cursor jump to error byte offsets.

use crate::controller::keymap::TemplateKind;

#[derive(Debug, Clone, PartialEq, Eq)]
struct ActiveTemplate {
    kind: TemplateKind,
    slots: Vec<String>,
    current_slot: usize,
    /// Expression prefix before this template was opened.
    prefix: String,
    /// Expression suffix after the cursor when this template was opened mid-expression.
    suffix: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EditorSnapshot {
    buf: String,
    cursor: usize,
    templates: Vec<ActiveTemplate>,
}

/// Interactive expression editor supporting both `MathI` 2D template navigation and `LineI` linear editing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprEditor {
    buf: String,
    cursor: usize,
    overwrite_mode: bool,
    templates: Vec<ActiveTemplate>,
    undo_stack: Vec<EditorSnapshot>,
}

impl Default for ExprEditor {
    fn default() -> Self {
        Self::new()
    }
}

impl ExprEditor {
    pub fn new() -> Self {
        Self {
            buf: String::new(),
            cursor: 0,
            overwrite_mode: false,
            templates: Vec::new(),
            undo_stack: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        self.buf.clear();
        self.cursor = 0;
        self.templates.clear();
        self.undo_stack.clear();
    }

    pub fn set_text(&mut self, text: &str) {
        self.buf = text.to_string();
        self.cursor = self.buf.len();
        self.templates.clear();
        self.undo_stack.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty() && self.templates.is_empty()
    }

    /// Exact UTF-8 byte offset of the cursor inside `to_expression_string()` (even when inside
    /// nested 2D `MathI` templates). Guaranteed `<= input.len()` and on a UTF-8 char boundary.
    pub fn cursor_index(&self) -> usize {
        self.flatten_with_cursor().1
    }

    pub fn has_open_template(&self) -> bool {
        !self.templates.is_empty()
    }

    pub fn toggle_overwrite(&mut self) {
        self.overwrite_mode = !self.overwrite_mode;
    }

    pub fn is_overwrite(&self) -> bool {
        self.overwrite_mode
    }

    pub fn set_cursor_clamped(&mut self, byte_pos: usize) {
        if !self.templates.is_empty() {
            // Flatten templates before jumping to a flattened parser error offset
            let flat = self.to_expression_string();
            self.templates.clear();
            self.buf = flat;
        }
        let mut pos = byte_pos.min(self.buf.len());
        while pos > 0 && !self.buf.is_char_boundary(pos) {
            pos -= 1;
        }
        self.cursor = pos;
    }

    fn save_undo(&mut self) {
        if self.undo_stack.len() >= 32 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(EditorSnapshot {
            buf: self.buf.clone(),
            cursor: self.cursor,
            templates: self.templates.clone(),
        });
    }

    pub fn undo(&mut self) {
        if let Some(snap) = self.undo_stack.pop() {
            self.buf = snap.buf;
            self.cursor = snap.cursor;
            self.templates = snap.templates;
        }
    }

    /// Inserts text at the current cursor position (or inside the active template slot).
    pub fn insert_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.save_undo();
        if self.overwrite_mode
            && self.cursor < self.buf.len()
            && let Some(ch) = self.buf[self.cursor..].chars().next()
        {
            self.buf.drain(self.cursor..(self.cursor + ch.len_utf8()));
        }
        self.buf.insert_str(self.cursor, text);
        self.cursor += text.len();
    }

    /// Opens a 2D `MathI` template (or inserts 1D syntax if `math_input == false`).
    pub fn insert_template(&mut self, kind: TemplateKind, math_input: bool) {
        if !math_input {
            let linear = match kind {
                TemplateKind::Sqrt => "√(",
                TemplateKind::Cbrt => "∛(",
                TemplateKind::Pow => "^(",
                TemplateKind::ExpE => "e^(",
                TemplateKind::Exp10 => "10^(",
                TemplateKind::Frac | TemplateKind::MixedFrac => "⌟",
                TemplateKind::LogBase => "log_base(",
                TemplateKind::NthRoot => "^(1/",
                TemplateKind::Integrate => "integrate(",
                TemplateKind::Diff => "diff(",
                TemplateKind::Sum => "sum(",
                TemplateKind::Prod => "prod(",
                TemplateKind::Abs => "Abs(",
            };
            self.insert_text(linear);
            return;
        }

        // In MathI, `KEY_FRAC` after a value token acts as infix `/` (`1 [a/b] 2` -> `1/2`),
        // whereas at start or after an operator/open-paren it opens a 2-slot fraction box `■/□`.
        if kind == TemplateKind::Frac {
            let prev_ch = self.buf[..self.cursor].chars().next_back();
            let after_value = prev_ch.is_some_and(|c| {
                c.is_ascii_alphanumeric() || matches!(c, ')' | '²' | '³' | '¹' | 'π' | '!' | '%')
            });
            if after_value {
                self.insert_text("/");
                return;
            }
        }

        self.save_undo();
        let slot_count = match kind {
            TemplateKind::Sqrt
            | TemplateKind::Cbrt
            | TemplateKind::Pow
            | TemplateKind::ExpE
            | TemplateKind::Exp10
            | TemplateKind::Abs => 1,
            TemplateKind::Diff | TemplateKind::LogBase | TemplateKind::NthRoot | TemplateKind::Frac => 2,
            TemplateKind::MixedFrac
            | TemplateKind::Integrate
            | TemplateKind::Sum
            | TemplateKind::Prod => 3,
        };

        let suffix = self.buf.split_off(self.cursor);
        let prefix = std::mem::take(&mut self.buf);
        self.cursor = 0;
        self.templates.push(ActiveTemplate {
            kind,
            slots: vec![String::new(); slot_count],
            current_slot: 0,
            prefix,
            suffix,
        });
    }

    /// Moves from numerator to denominator inside a 2D fraction (returns `true` if handled).
    pub fn move_down_slot(&mut self) -> bool {
        self.move_between_fraction_slots(0, 1)
    }

    /// Moves from denominator to numerator inside a 2D fraction (returns `true` if handled).
    pub fn move_up_slot(&mut self) -> bool {
        self.move_between_fraction_slots(1, 0)
    }

    /// `from` and `to`: 0 = numerator, 1 = denominator.
    fn move_between_fraction_slots(&mut self, from: usize, to: usize) -> bool {
        let Some(top) = self.templates.last_mut() else {
            return false;
        };
        let numerator = match top.kind {
            TemplateKind::Frac => 0,
            TemplateKind::MixedFrac => 1, // slot 0 is the whole part
            _ => return false,
        };
        if top.current_slot != numerator + from {
            return false;
        }
        top.slots[numerator + from] = std::mem::take(&mut self.buf);
        top.current_slot = numerator + to;
        self.buf = std::mem::take(&mut top.slots[numerator + to]);
        self.cursor = self.buf.len();
        true
    }

    /// Moves cursor right or advances to the next slot / exits the active 2D template!
    pub fn move_right(&mut self) {
        if self.cursor < self.buf.len() {
            if let Some(ch) = self.buf[self.cursor..].chars().next() {
                self.cursor += ch.len_utf8();
            }
            return;
        }
        // At end of current slot: advance to next slot or close current 2D template
        if let Some(top) = self.templates.last_mut() {
            let slot_idx = top.current_slot;
            top.slots[slot_idx] = std::mem::take(&mut self.buf);
            if slot_idx + 1 < top.slots.len() {
                top.current_slot += 1;
                self.buf = std::mem::take(&mut top.slots[top.current_slot]);
                self.cursor = self.buf.len();
            } else if let Some(done) = self.templates.pop() {
                let rendered = render_template(done.kind, &done.slots);
                let new_cursor = done.prefix.len() + rendered.len();
                self.buf = format!("{}{rendered}{}", done.prefix, done.suffix);
                self.cursor = new_cursor;
            }
        }
    }

    /// Moves cursor left or navigates back to the previous slot inside an active 2D template.
    pub fn move_left(&mut self) {
        if self.cursor > 0 {
            if let Some(ch) = self.buf[..self.cursor].chars().next_back() {
                self.cursor -= ch.len_utf8();
            }
            return;
        }
        if let Some(top) = self.templates.last_mut()
            && top.current_slot > 0
        {
            let cur = top.current_slot;
            top.slots[cur] = std::mem::take(&mut self.buf);
            top.current_slot -= 1;
            self.buf = std::mem::take(&mut top.slots[top.current_slot]);
            self.cursor = self.buf.len();
        }
    }

    pub fn jump_left(&mut self) {
        self.cursor = 0;
    }

    pub fn jump_right(&mut self) {
        self.cursor = self.buf.len();
    }

    /// Deletes one character before the cursor (or unwraps an empty template).
    pub fn delete_back(&mut self) {
        self.save_undo();
        if self.cursor > 0 {
            if let Some(ch) = self.buf[..self.cursor].chars().next_back() {
                let start = self.cursor - ch.len_utf8();
                self.buf.drain(start..self.cursor);
                self.cursor = start;
            }
        } else if let Some(top) = self.templates.pop() {
            let new_cursor = top.prefix.len();
            self.buf = format!("{}{}", top.prefix, top.suffix);
            self.cursor = new_cursor;
        }
    }

    /// Flattens the entire editor state (including any still-open 2D templates) into a
    /// canonical Casio expression string ready for `casio-core`'s parser & mode evaluators.
    pub fn to_expression_string(&self) -> String {
        self.flatten_with_cursor().0
    }

    /// Returns `(flattened_expression, exact_cursor_byte_offset)` in one pass.
    pub fn flatten_with_cursor(&self) -> (String, usize) {
        let mut current = self.buf.clone();
        let mut cur_offset = self.cursor.min(current.len());
        for tmpl in self.templates.iter().rev() {
            let mut slots = tmpl.slots.clone();
            slots[tmpl.current_slot] = current;
            let (rendered, rel_cursor) =
                render_template_with_cursor(tmpl.kind, &slots, tmpl.current_slot, cur_offset);
            cur_offset = tmpl.prefix.len() + rel_cursor;
            current = format!("{}{rendered}{}", tmpl.prefix, tmpl.suffix);
        }
        (current, cur_offset)
    }

    /// Text typed so far with the caret position in characters, `None` before the first key.
    pub fn typed(&self) -> Option<(String, usize)> {
        let (text, offset) = self.flatten_with_cursor();
        let caret = text[..offset].chars().count();
        (!self.is_empty()).then_some((text, caret))
    }
}

fn render_template(kind: TemplateKind, slots: &[String]) -> String {
    render_template_with_cursor(kind, slots, 0, 0).0
}

fn render_template_with_cursor(
    kind: TemplateKind,
    slots: &[String],
    active_slot: usize,
    inner_cursor: usize,
) -> (String, usize) {
    let s0 = slots.first().map_or("", String::as_str);
    let s1 = slots.get(1).map_or("", String::as_str);
    let s2 = slots.get(2).map_or("", String::as_str);
    match kind {
        TemplateKind::Sqrt => (format!("√({s0})"), "√(".len() + inner_cursor),
        TemplateKind::Cbrt => (format!("∛({s0})"), "∛(".len() + inner_cursor),
        TemplateKind::Pow => (format!("^({s0})"), "^(".len() + inner_cursor),
        TemplateKind::ExpE => (format!("e^({s0})"), "e^(".len() + inner_cursor),
        TemplateKind::Exp10 => (format!("10^({s0})"), "10^(".len() + inner_cursor),
        TemplateKind::Abs => (format!("Abs({s0})"), "Abs(".len() + inner_cursor),
        TemplateKind::Frac => {
            let text = format!("({s0})/({s1})");
            let off = if active_slot == 0 {
                1 + inner_cursor
            } else {
                1 + s0.len() + ")/(".len() + inner_cursor
            };
            (text, off)
        }
        TemplateKind::MixedFrac => {
            let text = format!("({s0})⌟({s1})⌟({s2})");
            let off = match active_slot {
                0 => 1 + inner_cursor,
                1 => 1 + s0.len() + ")⌟(".len() + inner_cursor,
                _ => 1 + s0.len() + s1.len() + 2 * ")⌟(".len() + inner_cursor,
            };
            (text, off)
        }
        TemplateKind::LogBase => {
            let text = format!("log_base({s0},{s1})");
            let off = if active_slot == 0 {
                "log_base(".len() + inner_cursor
            } else {
                "log_base(".len() + s0.len() + 1 + inner_cursor
            };
            (text, off)
        }
        TemplateKind::NthRoot => {
            // Display order in parser is `({s1})^(1/({s0}))`
            let text = format!("({s1})^(1/({s0}))");
            let off = if active_slot == 1 {
                1 + inner_cursor
            } else {
                1 + s1.len() + ")^(1/(".len() + inner_cursor
            };
            (text, off)
        }
        TemplateKind::Diff => {
            let text = format!("diff({s0},{s1})");
            let off = if active_slot == 0 {
                "diff(".len() + inner_cursor
            } else {
                "diff(".len() + s0.len() + 1 + inner_cursor
            };
            (text, off)
        }
        TemplateKind::Integrate => {
            let text = format!("integrate({s0},{s1},{s2})");
            let base = "integrate(".len();
            let off = match active_slot {
                0 => base + inner_cursor,
                1 => base + s0.len() + 1 + inner_cursor,
                _ => base + s0.len() + 1 + s1.len() + 1 + inner_cursor,
            };
            (text, off)
        }
        TemplateKind::Sum => {
            let text = format!("sum({s0},{s1},{s2})");
            let base = "sum(".len();
            let off = match active_slot {
                0 => base + inner_cursor,
                1 => base + s0.len() + 1 + inner_cursor,
                _ => base + s0.len() + 1 + s1.len() + 1 + inner_cursor,
            };
            (text, off)
        }
        TemplateKind::Prod => {
            let text = format!("prod({s0},{s1},{s2})");
            let base = "prod(".len();
            let off = match active_slot {
                0 => base + inner_cursor,
                1 => base + s0.len() + 1 + inner_cursor,
                _ => base + s0.len() + 1 + s1.len() + 1 + inner_cursor,
            };
            (text, off)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_2d_integral_and_surd_navigation() {
        let mut ed = ExprEditor::new();
        ed.insert_template(TemplateKind::Integrate, true);
        ed.insert_text("sin(");
        ed.insert_text("x");
        ed.insert_text(")");
        ed.move_right();
        ed.insert_text("0");
        ed.move_right();
        ed.insert_text("π");
        assert_eq!(ed.to_expression_string(), "integrate(sin(x),0,π)");

        ed.clear();
        ed.insert_template(TemplateKind::Sqrt, true);
        ed.insert_text("2");
        ed.move_right();
        ed.insert_text("+");
        ed.insert_template(TemplateKind::Sqrt, true);
        ed.insert_text("8");
        assert_eq!(ed.to_expression_string(), "√(2)+√(8)");
    }
}
