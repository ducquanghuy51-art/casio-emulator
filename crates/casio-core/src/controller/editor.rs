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
    /// Expression prefix accumulated before this template was opened.
    prefix: String,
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

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty() && self.templates.is_empty()
    }

    pub fn cursor_index(&self) -> usize {
        self.cursor
    }

    pub fn toggle_overwrite(&mut self) {
        self.overwrite_mode = !self.overwrite_mode;
    }

    pub fn is_overwrite(&self) -> bool {
        self.overwrite_mode
    }

    pub fn set_cursor_clamped(&mut self, byte_pos: usize) {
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
                TemplateKind::Frac => "/",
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

        // In MathI, `KEY_FRAC` after a token acts as exact fraction bar `/` directly
        if kind == TemplateKind::Frac {
            self.insert_text("/");
            return;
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
            TemplateKind::Integrate | TemplateKind::Sum | TemplateKind::Prod => 3,
        };

        let prefix = std::mem::take(&mut self.buf);
        self.cursor = 0;
        self.templates.push(ActiveTemplate {
            kind,
            slots: vec![String::new(); slot_count],
            current_slot: 0,
            prefix,
        });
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
                self.buf = format!("{}{rendered}", done.prefix);
                self.cursor = self.buf.len();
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
            self.buf = top.prefix;
            self.cursor = self.buf.len();
        }
    }

    /// Flattens the entire editor state (including any still-open 2D templates) into a
    /// canonical Casio expression string ready for `casio-core`'s parser & mode evaluators.
    pub fn to_expression_string(&self) -> String {
        let mut current = self.buf.clone();
        for tmpl in self.templates.iter().rev() {
            let mut slots = tmpl.slots.clone();
            slots[tmpl.current_slot] = current;
            let rendered = render_template(tmpl.kind, &slots);
            current = format!("{}{rendered}", tmpl.prefix);
        }
        current
    }
}

fn render_template(kind: TemplateKind, slots: &[String]) -> String {
    let s0 = slots.first().map_or("", String::as_str);
    let s1 = slots.get(1).map_or("", String::as_str);
    let s2 = slots.get(2).map_or("", String::as_str);
    match kind {
        TemplateKind::Sqrt => format!("√({s0})"),
        TemplateKind::Cbrt => format!("∛({s0})"),
        TemplateKind::Pow => format!("^({s0})"),
        TemplateKind::ExpE => format!("e^({s0})"),
        TemplateKind::Exp10 => format!("10^({s0})"),
        TemplateKind::Frac => format!("({s0})/({s1})"),
        TemplateKind::LogBase => format!("log_base({s0},{s1})"),
        TemplateKind::NthRoot => format!("({s1})^(1/({s0}))"),
        TemplateKind::Integrate => format!("integrate({s0},{s1},{s2})"),
        TemplateKind::Diff => format!("diff({s0},{s1})"),
        TemplateKind::Sum => format!("sum({s0},{s1},{s2})"),
        TemplateKind::Prod => format!("prod({s0},{s1},{s2})"),
        TemplateKind::Abs => format!("Abs({s0})"),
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
