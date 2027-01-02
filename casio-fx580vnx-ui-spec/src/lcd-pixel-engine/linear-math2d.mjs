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

const FUNCTION_NAMES = [
  "RanInt#", "Conjg", "log_base", "integrate", "diff", "prod", "sinh", "cosh", "tanh", "Intg",
  "sin", "cos", "tan", "log", "sum", "Abs", "Pol", "Rec", "Rnd", "GCD", "LCM", "Arg", "ReP", "ImP",
  "Int", "Det", "det", "Trn", "Ref", "Rref", "Identity", "UnitV", "Angle", "ln",
];
export const ITALIC_VARIABLES = { x: "𝑥", y: "𝑦", z: "𝑧" };
const POSTFIX_MARKS = new Set(["!", "%", "°", "′", "″"]);

const isDigit = (ch) => ch !== undefined && ch >= "0" && ch <= "9";
const isNumberChar = (ch) => isDigit(ch) || ch === ".";
const isLetter = (ch) => ch !== undefined && /^[A-Za-z_]$/.test(ch);

/** Recursive-descent parser producing nodes that remember their [start, end) source span. */
class LinearParser {
  constructor(chars, isResult) {
    this.chars = chars;
    this.isResult = isResult;
    this.pos = 0;
  }

  parseSequence(insideParens) {
    const items = [];
    while (this.pos < this.chars.length && !(insideParens && this.chars[this.pos] === ")")) {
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
    return next === undefined || next === ")" || this.isOperator(next) ? null : this.parseOperand();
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
        // sin⁻¹( ... ) is one function call, not a product
        if (node.base?.isFunctionName && this.chars[this.pos] === "(") {
          node = { kind: "call", start, name: node, group: this.parseGroup(), end: this.pos };
        }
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
    if (closed) this.pos += 1;
    return { kind: "group", start, end: this.pos, lo, hi, items, closed };
  }

  parseNumber() {
    const start = this.pos;
    while (isNumberChar(this.chars[this.pos])) this.pos += 1;
    if (this.chars[this.pos] === "E") {
      const sign = this.chars[this.pos + 1] === "-" ? 1 : 0;
      if (isDigit(this.chars[this.pos + 1 + sign])) {
        this.pos += 1 + sign;
        while (isDigit(this.chars[this.pos])) this.pos += 1;
      }
    }
    return { kind: "text", start, end: this.pos, isNumber: true };
  }

  parsePrimary() {
    const start = this.pos;
    const ch = this.chars[start];

    if (isNumberChar(ch)) {
      const number = this.parseNumber();
      if (!this.isResult) return number;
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
    if (ch === "(") return this.parseGroup();
    if (ch === "√") return this.parseRoot();
    if (isLetter(ch)) return this.parseLetters();

    this.pos += 1;
    return { kind: "text", start, end: this.pos, operator: this.isOperator(ch) };
  }

  parseRoot() {
    const start = this.pos;
    this.pos += 1;
    if (this.chars[this.pos] === "(") {
      const group = this.parseGroup();
      return { kind: "root", start, end: this.pos, group };
    }
    const lo = this.pos;
    let items = [];
    if (isNumberChar(this.chars[this.pos])) items = [this.parseNumber()];
    return { kind: "root", start, end: this.pos, group: { lo, hi: this.pos, items } };
  }

  parseLetters() {
    const start = this.pos;
    let end = start;
    while (isLetter(this.chars[end])) end += 1;
    const callsFunction =
      this.chars[end] === "(" ||
      (this.chars[end] === "⁻" && this.chars[end + 1] === "¹" && this.chars[end + 2] === "(");
    const run = this.chars.slice(start, end).join("");

    if (callsFunction) {
      const fn = FUNCTION_NAMES.find((name) => run.endsWith(name));
      if (fn) {
        if (fn.length < run.length) {
          // Variables written directly before a function: "Asin(" is A·sin(
          this.pos = end - fn.length;
          return { kind: "text", start, end: this.pos };
        }
        this.pos = end;
        const name = { kind: "text", start, end, isFunctionName: true };
        if (this.chars[end] !== "(") return name;
        return { kind: "call", start, name, group: this.parseGroup(), end: this.pos };
      }
    }
    this.pos = end;
    return { kind: "text", start, end, isVariable: run.length === 1 };
  }
}

/** Turns parsed nodes into the box engine's AST, placing the cursor exactly once. */
class Math2dEmitter {
  constructor(chars, { isResult = false, cursor = null, overwrite = false } = {}) {
    this.chars = chars;
    this.isResult = isResult;
    this.cursor = cursor;
    this.overwrite = overwrite;
  }

  takeCursor(lo, hi) {
    if (this.cursor === null || this.cursor < lo || this.cursor > hi) return false;
    this.cursor = null;
    return true;
  }

  row(items, lo, hi, compact = false) {
    const out = [];
    for (const item of items) {
      const overwritesText = this.overwrite && item.kind === "text";
      if (!overwritesText && this.takeCursor(item.start, item.start)) out.push(this.cursorNode(compact));
      out.push(...this.node(item, compact));
    }
    if (this.takeCursor(lo, hi)) out.push(this.cursorNode(compact));
    return { type: "row", items: out };
  }

  cursorNode(compact) {
    return { type: "cursor", style: "insert", compact };
  }

  /** Template slot: shows the □ placeholder when empty. */
  slot(items, lo, hi, compact = false) {
    if (items.length === 0) return { type: "placeholder", active: this.takeCursor(lo, hi), compact };
    return this.row(items, lo, hi, compact);
  }

  text(start, end, compact, item = {}) {
    const raw = this.chars.slice(start, end).join("");
    // Results write the sign of a number shorter than the minus between two terms
    if (this.isResult && raw === "-" && !/[\d)π𝑖₎xe]/u.test(this.chars[start - 1] ?? "")) {
      return { type: "text", value: "−", compact };
    }
    // Solution sets ("x<1,5<x") are in upright letters
    const value = item.isVariable && !this.isResult ? ITALIC_VARIABLES[raw] ?? raw : raw;
    return { type: "text", value, compact };
  }

  textNodes(item, compact) {
    const { start, end } = item;
    const c = this.cursor;
    const from = this.overwrite ? start : start + 1;
    if (c === null || c < from || c >= end) return [this.text(start, end, compact, item)];
    this.cursor = null;
    const before = c > start ? [this.text(start, c, compact)] : [];
    if (!this.overwrite) return [...before, this.cursorNode(compact), this.text(c, end, compact)];
    const after = c + 1 < end ? [this.text(c + 1, end, compact)] : [];
    return [...before, { type: "cursor", style: "overwrite", char: this.chars[c] }, ...after];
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
    if (!item) return { type: "placeholder", active: this.takeCursor(at, at), compact };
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
        const exp = item.literal ?? this.slot(item.group.items, item.group.lo, item.group.hi, true);
        return [{ type: "sup", base, exp }];
      }
      case "root":
        return [{ type: "sqrt", inner: this.slot(item.group.items, item.group.lo, item.group.hi, compact) }];
      case "call": {
        const isAbs = item.name.kind === "text" && this.text(item.name.start, item.name.end).value === "Abs";
        if (isAbs) {
          return [{ type: "abs", inner: this.slot(item.group.items, item.group.lo, item.group.hi, compact) }];
        }
        return [...this.node(item.name, compact), this.group(item.group, compact)];
      }
      case "group":
        if (this.isResult && item.items.length === 1 && item.items[0].kind === "frac") {
          return this.node(item.items[0], compact); // "(1/2)π" displays as ½π
        }
        return [this.group(item, compact)];
      case "product":
        return item.items.flatMap((child) => this.node(child, compact));
      case "postfix":
        return [
          ...(item.base ? this.node(item.base, compact) : []),
          this.text(item.end - 1, item.end, compact),
        ];
      default:
        return this.textNodes(item, compact);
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

/** Input line -> AST. Pass `cursorIndex: null` when no cursor is shown. */
export function inputLineToMath2d(line, { cursorIndex = null, overwrite = false } = {}) {
  const chars = Array.from(String(line ?? ""));
  const cursor = cursorIndex === null ? null : Math.max(0, Math.min(cursorIndex, chars.length));
  const emitter = new Math2dEmitter(chars, { cursor, overwrite });
  return emitter.row(new LinearParser(chars, false).parseSequence(false), 0, chars.length);
}

/** Result string -> AST (fractions, surds, mixed numbers, ×10ⁿ, recurring decimals). */
export function resultToMath2d(display) {
  const scientific = String(display).match(/^(-?[\d.,]+)×10\^(-?\d+)$/);
  if (scientific) {
    return { type: "sci_exp", mantissa: scientific[1].replace("-", "−"), exponent: scientific[2] };
  }
  const chars = Array.from(String(display).replace(/([.,]\d*)\((\d+)\)/g, "$1₍$2₎"));
  return new Math2dEmitter(chars, { isResult: true }).row(
    new LinearParser(chars, true).parseSequence(false), 0, chars.length
  );
}
