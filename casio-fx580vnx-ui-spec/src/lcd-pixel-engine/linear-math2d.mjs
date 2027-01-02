/**
 * Linear expression -> Math2D AST for the pixel-exact LCD engine.
 *
 * Backends send MathI/MathO content as linear text ("1/2+√(3)", "(1+2√2)/2"); the 2D box
 * engine (math2d-layout.mjs) needs a tree. Operand binding follows casio-core's parser:
 * "/" binds tighter than implicit multiplication and looser than powers, so in an input
 * line "2π/3" is 2·(π/3). In results the formatter means the whole surd: "3√2/2" is (3√2)/2.
 *
 * Cursor positions are code-point indices into the input line.
 */

import { textCells } from "./framebuffer.mjs";

export const ITALIC_VARIABLES = { x: "𝑥", y: "𝑦", z: "𝑧", e: "𝑒" };
/** Words of the input line, longest first where one starts like another, and how the LCD writes them. */
const WORDS = [
  "sinh⁻¹", "cosh⁻¹", "tanh⁻¹", "sin⁻¹", "cos⁻¹", "tan⁻¹",
  "integrate", "Identity", "log_base", "RanInt#", "PreAns", "MatAns", "VctAns", "Conjg", "Angle",
  "UnitV", "asinh", "acosh", "atanh", "asin", "acos", "atan", "sinh", "cosh", "tanh", "diff", "prod",
  "root", "Intg", "Ran#", "Rref", "MatA", "MatB", "MatC", "MatD", "VctA", "VctB", "VctC", "VctD",
  "sin", "cos", "tan", "log", "sum", "Abs", "Pol", "Rec", "Rnd", "GCD", "LCM", "Arg", "ReP", "ImP",
  "Int", "Det", "det", "Trn", "Ref", "Ans", "xnor", "xor", "and", "or", "ln",
];
const WORD_LABELS = {
  asin: "sin⁻¹", acos: "cos⁻¹", atan: "tan⁻¹", asinh: "sinh⁻¹", acosh: "cosh⁻¹", atanh: "tanh⁻¹",
  // Names of the templates in LineI: manual, pp. 63–67
  integrate: "∫", diff: "d/d𝑥", sum: "Σ", prod: "∏", log_base: "log",
};
const POSTFIX_MARKS = new Set(["!", "%", "°", "◦", "′", "″"]);

const INVISIBLE_TIMES = "\u2062";
/** In front of a parenthesis that was not typed: the parser needs it, the LCD does not show it. */
const IMPLIED_PARENTHESIS = "\u2063";
/** Such a parenthesis, as one character. */
const HIDDEN_OPEN = "⦅";
const HIDDEN_CLOSE = "⦆";
/** What key ×10ˣ types, drawn as a small ×10 two cells wide. */
const EXPONENT_MARK = "ᴇ";
/** The coefficient `a` in front of `cos(`, which is not `acos(`. */
const COEFFICIENT_A = "ᴀ";

/**
 * Engine text with the symbols of the LCD: the imaginary unit in Complex, and the small triangle of
 * ▸r∠θ and ▸a+b𝑖 (the large one is the overflow arrow).
 */
export function modeSymbols(text, mode) {
  const line = String(text).replaceAll("▶", "▸");
  if (mode !== "Complex") return line;
  // `in` is part of a function name; CONV(mi▸km) is a unit
  return line.replace(/CON(?:V|ST)\((?:[^()]|\([^()]*\))*\)|i(?!n)/g, (found) => (found === "i" ? "𝑖" : found));
}

const isDigit = (ch) => ch !== undefined && ch >= "0" && ch <= "9";
const isNumberChar = (ch) => isDigit(ch) || ch === ".";
const closesGroup = (ch) => ch === ")" || ch === HIDDEN_CLOSE;
const isLetter = (ch) => ch !== undefined && /^[A-Za-z]$/.test(ch);

/** Word starting at `pos`, a letter on its own included; null for anything else. */
function readWord(chars, pos) {
  if (!isLetter(chars[pos])) return null;
  const rest = chars.slice(pos, pos + 9).join("");
  return WORDS.find((word) => rest.startsWith(word)) ?? chars[pos];
}

/** Names of statistical results, in upright letters: manual, pp. 127–136. */
const STATISTIC = /^(?:[xy][\u0302\u0304][₁₂]?|[\u0177\u0233]|Σx²y|Σx[y²³⁴]?|Σy²?|[σs]²?[xy]|(?:min|max)\([xy]\)|Q[₁₃]|Med|▸t)/u;

/** One symbol at `pos`: `CONST(c₀)` or `CONV(in▸cm)`, named by its parentheses, or a statistic. */
function readNamedSymbol(chars, pos) {
  if (chars[pos] === COEFFICIENT_A) return { label: "a", end: pos + 1 };
  const statistic = chars.slice(pos, pos + 7).join("").match(STATISTIC);
  if (statistic) return { label: statistic[0], end: pos + Array.from(statistic[0]).length };
  const name = chars.slice(pos).join("").match(/^(?:CONST|CONV)\(((?:[^()]|\([^()]*\))*)\)/);
  return name && { label: name[1], end: pos + Array.from(name[0]).length };
}

/**
 * Engine text -> characters with one meaning each: `E` after a number is the exponent mark, the
 * same letter after the invisible times sign a variable, `a` before that sign a coefficient, and a
 * parenthesis that was not typed is hidden. Returns the cursor moved along.
 */
function readLine(line, cursorIndex) {
  const raw = Array.from(String(line ?? ""));
  const chars = [];
  let cursor = cursorIndex === null ? null : Math.max(0, Math.min(cursorIndex, raw.length));
  raw.forEach((ch, i) => {
    if (ch === INVISIBLE_TIMES) {
      if (cursorIndex !== null && i < cursorIndex) cursor -= 1;
      if (raw[i - 1] === "a") chars[chars.length - 1] = COEFFICIENT_A;
    } else if (raw[i - 1] === IMPLIED_PARENTHESIS) {
      if (cursorIndex !== null && i < cursorIndex) cursor -= 1;
    } else if (ch === IMPLIED_PARENTHESIS) {
      chars.push(raw[i + 1] === "(" ? HIDDEN_OPEN : HIDDEN_CLOSE);
    } else {
      chars.push(ch === "E" && isNumberChar(raw[i - 1]) ? EXPONENT_MARK : ch);
    }
  });
  return { chars, cursor };
}

/** Recursive-descent parser producing nodes that remember their [start, end) source span. */
class LinearParser {
  constructor(chars, isResult) {
    this.chars = chars;
    this.isResult = isResult;
    this.pos = 0;
  }

  parseSequence(insideParens) {
    const items = [];
    while (this.pos < this.chars.length && !(insideParens && closesGroup(this.chars[this.pos]))) {
      items.push(this.parseFraction());
    }
    return items;
  }

  parseFraction() {
    const start = this.pos;
    const first = this.chars[start];
    let node = first === "/" || first === "⌟" ? null : this.parseOperand();
    for (;;) {
      const slash = this.pos;
      const mark = this.chars[slash];
      if (mark !== "/" && mark !== "⌟") return node;
      const second = this.parseFractionOperand();
      if (mark === "⌟" && this.chars[this.pos] === "⌟") {
        const slash2 = this.pos;
        const den = this.parseFractionOperand();
        node = { kind: "mixedInput", start, end: this.pos, slash, slash2, whole: node, num: second, den };
      } else {
        node = { kind: "frac", start, end: this.pos, slash, num: node, den: second };
      }
    }
  }

  /** Operand after a "/" or "⌟" mark, or null when nothing was typed there yet. */
  parseFractionOperand() {
    this.pos += 1;
    const next = this.chars[this.pos];
    return next === undefined || closesGroup(next) || this.isOperator(next) ? null : this.parseOperand();
  }

  isOperator(ch) {
    return "+-−×÷=≠<>≤≥,:; /⌟→".includes(ch);
  }

  parseOperand() {
    const start = this.pos;
    const ch = this.chars[start];
    let node = ch === "^" || ch === "²" || ch === "³" || ch === "⁻" ? null : this.parsePrimary();
    if (node?.operator) return node;
    for (;;) {
      const next = this.chars[this.pos];
      if (next === "²" || next === "³") {
        this.pos += 1;
        node = { kind: "sup", start, end: this.pos, base: node, literal: next === "²" ? "2" : "3" };
      } else if (next === "⁻" && this.chars[this.pos + 1] === "¹") {
        this.pos += 2;
        node = { kind: "sup", start, end: this.pos, base: node, literal: "-1" };
      } else if (next === "^") {
        this.pos += 1;
        const group = this.chars[this.pos] === "(" ? this.parseGroup() : this.parseBareExponent();
        node = { kind: "sup", start, end: this.pos, base: node, group };
      } else if (POSTFIX_MARKS.has(next)) {
        this.pos += 1;
        node = { kind: "postfix", start, end: this.pos, base: node };
      } else if (node === null) {
        // Lone "⁻" that is not part of "⁻¹": keep it as text so parsing always advances
        this.pos += 1;
        return { kind: "text", start, end: this.pos, operator: true };
      } else {
        return node;
      }
    }
  }

  parseBareExponent() {
    const lo = this.pos;
    if (this.chars[this.pos] === "-") this.pos += 1;
    while (isDigit(this.chars[this.pos])) this.pos += 1;
    const items = this.pos > lo ? [{ kind: "text", start: lo, end: this.pos }] : [];
    return { lo, hi: this.pos, items };
  }

  parseGroup() {
    const start = this.pos;
    this.pos += 1;
    const lo = this.pos;
    const items = this.parseSequence(true);
    const hi = this.pos;
    const closed = this.chars[this.pos] === ")";
    if (closesGroup(this.chars[this.pos])) this.pos += 1;
    const hidden = this.chars[start] === HIDDEN_OPEN;
    return { kind: "group", start, end: this.pos, lo, hi, items, closed, hidden };
  }

  parseNumber() {
    const start = this.pos;
    while (isNumberChar(this.chars[this.pos])) this.pos += 1;
    if (this.chars[this.pos] === EXPONENT_MARK) {
      const sign = "-−".includes(this.chars[this.pos + 1] ?? " ") ? 1 : 0;
      if (isDigit(this.chars[this.pos + 1 + sign])) {
        this.pos += 1 + sign;
        while (isDigit(this.chars[this.pos])) this.pos += 1;
      }
    }
    return { kind: "text", start, end: this.pos, isNumber: true };
  }

  /** `₍3₎`: digits that repeat, after a decimal point. */
  parseRecurring() {
    const start = this.pos;
    const close = this.chars.indexOf("₎", start);
    const hi = close < 0 ? this.chars.length : close;
    const items = hi > start + 1 ? [{ kind: "text", start: start + 1, end: hi }] : [];
    this.pos = close < 0 ? hi : close + 1;
    return { kind: "recurring", start, end: this.pos, lo: start + 1, hi, items };
  }

  parsePrimary() {
    const start = this.pos;
    const ch = this.chars[start];

    if (isNumberChar(ch)) {
      const number = this.parseNumber();
      if (!this.isResult) {
        if (this.chars[this.pos] !== "₍") return number;
        return { kind: "product", start, items: [number, this.parseRecurring()], end: this.pos };
      }
      // MathO mixed number "2 1/3" and surd coefficient "3√2"
      const mixed = this.chars.slice(start).join("").match(/^\d+ (\d+)\/(\d+)/);
      if (mixed) {
        const numStart = number.end + 1;
        const denStart = numStart + mixed[1].length + 1;
        this.pos = start + mixed[0].length;
        return {
          kind: "mixed", start, end: this.pos, whole: number,
          num: { kind: "text", start: numStart, end: denStart - 1 },
          den: { kind: "text", start: denStart, end: this.pos },
        };
      }
      if (this.chars[this.pos] === "√") {
        return { kind: "product", start, items: [number, this.parseRoot()], end: this.pos };
      }
      return number;
    }
    if (ch === "(" || ch === HIDDEN_OPEN) return this.parseGroup();
    if (ch === "₍" && !this.isResult) return this.parseRecurring();
    if (ch === "√" || ch === "∛") return this.parseRoot();
    if (isLetter(ch)) return this.parseWord();

    this.pos += 1;
    return { kind: "text", start, end: this.pos, operator: this.isOperator(ch) };
  }

  parseRoot() {
    const start = this.pos;
    const cubic = this.chars[start] === "∛";
    this.pos += 1;
    if (this.chars[this.pos] === "(") {
      const group = this.parseGroup();
      return { kind: "root", start, end: this.pos, group, cubic };
    }
    const lo = this.pos;
    let items = [];
    if (isNumberChar(this.chars[this.pos])) items = [this.parseNumber()];
    return { kind: "root", start, end: this.pos, group: { lo, hi: this.pos, items }, cubic };
  }

  parseWord() {
    const start = this.pos;
    const symbol = readNamedSymbol(this.chars, start);
    if (symbol) {
      this.pos = symbol.end;
      return { kind: "text", start, end: this.pos, label: symbol.label };
    }
    const word = readWord(this.chars, start);
    this.pos += word.length;
    const name = { kind: "text", start, end: this.pos, word };
    if (word.length === 1 || this.chars[this.pos] !== "(") return name;
    return { kind: "call", start, name, group: this.parseGroup(), end: this.pos };
  }
}

/** Turns parsed nodes into the box engine's AST, placing the cursor exactly once. */
class Math2dEmitter {
  constructor(chars, { isResult = false, cursor = null, cursorStyle = "insert", hidden = false } = {}) {
    this.chars = chars;
    this.isResult = isResult;
    this.cursor = cursor;
    this.cursorStyle = cursorStyle;
    this.hidden = hidden;
  }

  takeCursor(lo, hi) {
    if (this.cursor === null || this.cursor < lo || this.cursor > hi) return false;
    this.cursor = null;
    return true;
  }

  row(items, lo, hi, compact = false) {
    const out = [];
    for (const item of items) {
      if (this.takeCursor(item.start, item.start)) out.push(this.cursorNode(compact));
      out.push(...this.node(item, compact));
    }
    if (this.takeCursor(lo, hi)) out.push(this.cursorNode(compact));
    return { type: "row", items: out };
  }

  cursorNode(compact) {
    return { type: "cursor", style: this.cursorStyle, compact, hidden: this.hidden };
  }

  /** Template slot: shows the □ placeholder when empty. */
  slot(items, lo, hi, compact = false) {
    if (items.length === 0) return { type: "placeholder", active: this.takeCursor(lo, hi), compact, hidden: this.hidden, block: this.cursorStyle === "block" };
    return this.row(items, lo, hi, compact);
  }

  text(start, end, compact, item = {}) {
    const raw = this.chars.slice(start, end).join("");
    // Results write the sign of a number shorter than the minus between two terms
    if (this.isResult && raw === "-" && !/[\d)π𝑖₎xe]/u.test(this.chars[start - 1] ?? "")) {
      return { type: "text", value: "−", compact };
    }
    // Solution sets ("x<1,5<x") are in upright letters
    const value = item.label ?? WORD_LABELS[item.word] ?? (this.isResult ? raw : ITALIC_VARIABLES[raw] ?? raw);
    return { type: "text", value: this.isResult ? value : value.replace(EXPONENT_MARK, "⨯⏨"), compact };
  }

  textNodes(item, compact) {
    const { start, end } = item;
    const c = this.cursor;
    if (c === null || c <= start || c >= end) return [this.text(start, end, compact, item)];
    this.cursor = null;
    return [this.text(start, c, compact), this.cursorNode(compact), this.text(c, end, compact)];
  }

  /** Fraction operand: the parentheses a template writes around its slots are not displayed. */
  fractionSlot(item, lo, hi, compact) {
    if (!item) return this.slot([], lo, hi, compact);
    if (item.kind === "group") return this.slot(item.items, lo, hi, compact);
    return this.row([item], lo, hi, compact);
  }

  /** Typing after "1/2" extends the denominator; after "1/(2)" or "1/π" it does not. */
  denominatorSlot(den, start, end, compact) {
    const hi = !den || den.isNumber ? end : den.kind === "group" ? den.hi : end - 1;
    return this.fractionSlot(den, start, hi, compact);
  }

  base(item, at, compact) {
    if (!item) return { type: "placeholder", active: this.takeCursor(at, at), compact, hidden: this.hidden, block: this.cursorStyle === "block" };
    return { type: "row", items: this.node(item, compact) };
  }

  node(item, compact) {
    switch (item.kind) {
      case "frac":
        return [{
          type: "frac",
          ...(this.isResult && item.start === 0 ? { marginL: 0 } : {}),
          num: this.fractionSlot(item.num, item.start, item.slash, compact),
          den: this.denominatorSlot(item.den, item.slash + 1, item.end, compact),
        }];
      case "mixedInput":
        return [{
          type: "mixed_frac",
          marginL: 2, // shift-keys/01-shift-mixed-fraction.png
          whole: this.fractionSlot(item.whole, item.start, item.slash, compact),
          num: this.fractionSlot(item.num, item.slash + 1, item.slash2, compact),
          den: this.denominatorSlot(item.den, item.slash2 + 1, item.end, compact),
        }];
      case "mixed":
        return [{
          type: "mixed_frac",
          whole: this.text(item.whole.start, item.whole.end, compact),
          num: this.text(item.num.start, item.num.end, compact),
          den: this.text(item.den.start, item.den.end, compact),
        }];
      case "sup": {
        const base = this.base(item.base, item.start, compact);
        const mark = item.base?.end;
        if (item.base && this.takeCursor(mark, mark)) base.items.push(this.cursorNode(compact));
        const exp = item.literal ?? this.slot(item.group.items, item.group.lo, item.group.hi, true);
        return [{ type: "sup", base, exp }];
      }
      case "root":
        return [{
          type: "sqrt",
          ...(item.cubic ? { index: { type: "text", value: "3", compact: true } } : {}),
          inner: this.slot(item.group.items, item.group.lo, item.group.hi, compact),
        }];
      case "call":
        return this.template(item, compact) ?? [...this.node(item.name, compact), this.group(item.group, compact)];
      case "group":
        if (item.hidden) return this.row(item.items, item.lo, item.hi, compact).items;
        if (this.isResult && item.items.length === 1 && item.items[0].kind === "frac") {
          return this.node(item.items[0], compact); // "(1/2)π" displays as ½π
        }
        return [this.group(item, compact)];
      case "product":
        return this.row(item.items, item.start, item.start, compact).items;
      case "recurring":
        return [
          { type: "text", value: "₍", compact },
          this.slot(item.items, item.lo, item.hi, compact),
          { type: "text", value: "₎", compact },
        ];
      case "postfix":
        return [
          ...(item.base ? this.node(item.base, compact) : []),
          ...(this.takeCursor(item.end - 1, item.end - 1) ? [this.cursorNode(compact)] : []),
          this.text(item.end - 1, item.end, compact),
        ];
      default:
        return this.textNodes(item, compact);
    }
  }

  /** Slots of a template written as a call, or null when it has another number of arguments. */
  slots(group, count) {
    const slots = [{ items: [], lo: group.lo, hi: group.hi }];
    for (const item of group.items) {
      if (item.kind === "text" && this.chars[item.start] === ",") {
        slots.at(-1).hi = item.start;
        slots.push({ items: [], lo: item.end, hi: group.hi });
      } else {
        slots.at(-1).items.push(item);
      }
    }
    return slots.length === count ? slots : null;
  }

  /** Two-dimensional form of `integrate(f,a,b)` and the like, null for other functions. */
  template({ name, group }, compact) {
    const fill = ({ items, lo, hi }, small = compact) => this.slot(items, lo, hi, small);
    switch (name.word) {
      case "Abs":
        return [{ type: "abs", inner: fill(group) }];
      case "integrate": {
        const slots = this.slots(group, 3);
        if (!slots) return null;
        return [{ type: "integral", body: fill(slots[0]), lower: fill(slots[1], true), upper: fill(slots[2], true) }];
      }
      case "diff": {
        const slots = this.slots(group, 2);
        return slots && [{ type: "derivative", body: fill(slots[0]), at: fill(slots[1], true) }];
      }
      case "sum":
      case "prod": {
        const slots = this.slots(group, 3);
        if (!slots) return null;
        const sign = WORD_LABELS[name.word];
        return [{ type: "bigop", sign, body: fill(slots[0]), lower: fill(slots[1], true), upper: fill(slots[2], true) }];
      }
      case "log_base": {
        const slots = this.slots(group, 2);
        return slots && [{ type: "logbase", base: fill(slots[0], true), inner: fill(slots[1]) }];
      }
      case "root": {
        const slots = this.slots(group, 2);
        return slots && [{ type: "sqrt", index: fill(slots[0], true), inner: fill(slots[1]) }];
      }
      default:
        return null;
    }
  }

  group(item, compact) {
    return {
      type: "paren",
      inner: this.row(item.items, item.lo, item.hi, compact),
      closed: item.closed,
      compact,
    };
  }
}

/** `▸` after INS, a block when the line is nearly full: manual, pp. 18 and 23. */
export const mathCursorStyle = ({ overwrite, lineNearlyFull }) =>
  lineNearlyFull ? "block" : overwrite ? "overwrite" : "insert";

/**
 * Input line -> AST. Pass `cursorIndex: null` when the line has no cursor, `hidden` while the
 * blinking cursor is off.
 */
export function inputLineToMath2d(line, {
  cursorIndex = null, overwrite = false, lineNearlyFull = false, hidden = false,
} = {}) {
  const { chars, cursor } = readLine(line, cursorIndex);
  const emitter = new Math2dEmitter(chars, {
    cursor, cursorStyle: mathCursorStyle({ overwrite, lineNearlyFull }), hidden,
  });
  return emitter.row(new LinearParser(chars, false).parseSequence(false), 0, chars.length);
}

/** Starts a new row in the text of LineI. */
export const LINE_BREAK = "\n";

/** Input line -> the text LineI writes, with the cursor as a cell index in it. */
export function inputLineToCells(line, { cursorIndex = null } = {}) {
  const { chars, cursor } = readLine(line, cursorIndex);
  const cells = [];
  let cursorCell = null;
  for (let pos = 0; pos < chars.length; ) {
    if (cursor !== null && cursorCell === null && pos >= cursor) cursorCell = cells.length;
    const symbol = readNamedSymbol(chars, pos);
    const word = symbol ? null : readWord(chars, pos);
    const ch = chars[pos];
    const label = symbol?.label ?? WORD_LABELS[word] ?? ITALIC_VARIABLES[word] ?? word
      ?? { "∛": "³√", [EXPONENT_MARK]: "⨯⏨" }[ch] ?? ch;
    cells.push(...textCells(label));
    pos = symbol?.end ?? pos + (word?.length ?? (ch === "⁻" && chars[pos + 1] === "¹" ? 2 : 1));
    if (ch === "⁻" && !word && !symbol) cells.splice(-1, 1, "⁻¹");
    if (ch === ":") cells.push(LINE_BREAK); // manual, p. 39
  }
  return { cells, cursor: cursor === null ? null : cursorCell ?? cells.length };
}

/** The engine writes minutes and seconds with plain quotes: 27-result-dms-1-30-0.png. */
const resultMarks = (display) =>
  String(display).replaceAll("'", "′").replaceAll('"', "″").replace(/([.,]\d*)\((\d+)\)/g, "$1₍$2₎");

const SCIENTIFIC = /^(-?[\d.,]+)×10\^(-?\d+)$/;

/** Result string -> one line of text, fractions as `1⌟7`: manual, pp. 28, 34. */
export function resultToLine(display) {
  if (SCIENTIFIC.test(display)) return resultToMath2d(display);
  const text = resultMarks(display).replace(/[ /]/g, "⌟");
  return { type: "text", value: text.replace(/(^|[=(×])-/g, "$1−") };
}

/** Result string -> AST (fractions, surds, mixed numbers, ×10ⁿ, recurring decimals). */
export function resultToMath2d(display) {
  const scientific = String(display).match(SCIENTIFIC);
  if (scientific) {
    return { type: "sci_exp", mantissa: scientific[1].replace("-", "−"), exponent: scientific[2] };
  }
  const chars = Array.from(resultMarks(display));
  return new Math2dEmitter(chars, { isResult: true }).row(
    new LinearParser(chars, true).parseSequence(false), 0, chars.length
  );
}
