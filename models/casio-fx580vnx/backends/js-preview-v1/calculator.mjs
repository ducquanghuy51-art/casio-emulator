/** Reads a line of the fallback engine and calculates it, as parser.rs and m01_calculate.rs do. */

import { CalcError, inRange, roundDigits, roundPlaces, stored, toInteger, truncate, less, whole, sub } from "./decimal.mjs";
import * as v from "./values.mjs";

/** The calculation is beyond what this engine can do the same as the calculator. */
export class NotSupported extends Error {}

/** Values and commands that can wait for the rest of the line (manual, p. 185). */
const STACK = { values: 10, commands: 24 };
/** How deep the Rust engine reads a line. */
const DEPTH_LIMIT = 128;

const syntax = (at) => new CalcError("Syntax ERROR", at);
const argumentError = () => new CalcError("Argument ERROR");

const VARIABLES = new Set([..."ABCDEFxyzM", "Ans", "PreAns"]);
const CONSTANTS = { π: v.PI, e: v.E };

const wholeValue = (dec) => {
  const n = toInteger(dec);
  return n === null ? v.plain(dec) : v.fraction(n);
};
function floor(x) {
  const n = truncate(x);
  return less(x, n) ? sub(n, whole(1)) : n;
}

/** Functions by what their key types, with how many arguments they take. */
const FUNCTIONS = {
  "√(": [1, v.sqrt],
  "∛(": [1, v.cbrt],
  "sin(": [1, (x, setup) => v.sin(x, setup.unit)],
  "cos(": [1, (x, setup) => v.cos(x, setup.unit)],
  "tan(": [1, (x, setup) => v.tan(x, setup.unit)],
  "asin(": [1, (x, setup) => v.asin(x, setup.unit)],
  "acos(": [1, (x, setup) => v.acos(x, setup.unit)],
  "atan(": [1, (x, setup) => v.atan(x, setup.unit)],
  "ln(": [1, v.ln],
  "Abs(": [1, v.abs],
  "Int(": [1, (x) => wholeValue(truncate(x.dec))],
  "Intg(": [1, (x) => wholeValue(floor(x.dec))],
  "Rnd(": [1, (x, setup) => v.plain(roundedFor(x.dec, setup.number))],
  "GCD(": [2, v.greatestDivisor],
  "LCM(": [2, v.leastMultiple],
};

/** `Rnd(`: the digits that Number Format shows. */
function roundedFor(x, { kind, digits }) {
  if (kind === "Fix") return roundPlaces(stored(x), digits);
  return roundDigits(stored(x), kind === "Sci" && digits > 0 ? digits : 10);
}

/** Operators after a value. */
const POSTFIX = {
  "²": (x) => v.pow(x, v.fraction(2)),
  "³": (x) => v.pow(x, v.fraction(3)),
  "⁻¹": (x) => v.div(v.ONE, x),
  "!": v.factorial,
  "%": v.percent,
};

/** Operators between two values: how tightly they bind, and what they do. */
const INFIX = {
  "+": [10, v.add],
  "-": [10, v.sub],
  "−": [10, v.sub],
  "×": [20, v.mul],
  "÷": [20, v.div],
  "𝑷": [30, v.permutations],
  "𝑪": [30, v.combinations],
};
const IMPLICIT_PRODUCT = 40;
const SIGN = 60;
const FRACTION = 70;

const isDigit = (key) => /^[0-9.]$/.test(key ?? "");

/** Lines the Rust engine reads as something else: `6÷Rnd(4)` as `÷R`, the variable in `3C(2)` as 𝑪. */
function misread(line) {
  return line.some((key, at) => {
    const [previous, following] = [line[at - 1], line[at + 1]];
    if (key === "Rnd(") return previous === "÷";
    if (key !== "C" || !(/^\d$/.test(following) || following === "(")) return false;
    return isDigit(previous) || previous === ")" || previous in POSTFIX || previous in CONSTANTS || VARIABLES.has(previous);
  });
}

/** Puts the digits of each number together. A badly written number is the first error of a line. */
function scan(line) {
  const parts = [];
  for (let at = 0; at < line.length;) {
    const start = at;
    if (line[at] === "ᴇ" || line[at] === "→" || (line[at] === "." && !/^\d$/.test(line[at + 1] ?? ""))) throw syntax(at);
    if (!isDigit(line[at])) {
      parts.push({ key: line[at], at });
      at += 1;
      continue;
    }
    let digits = "";
    while (isDigit(line[at]) && !(line[at] === "." && digits.includes("."))) digits += line[at++];
    let exponent;
    if (line[at] === "ᴇ") {
      const mark = at;
      at += 1;
      let text = ["+", "-", "−"].includes(line[at]) ? line[at++].replace("−", "-") : "";
      const sign = text.length;
      while (/^\d$/.test(line[at] ?? "")) text += line[at++];
      if (text.length === sign) throw syntax(mark);
      if (line[at] === "ᴇ") throw syntax(at);
      if (text.length > 9) throw new NotSupported();
      exponent = Number(text);
    }
    parts.push({ key: "number", at: start, digits, exponent });
  }
  return parts;
}

/**
 * Value of a line given as what each key typed. `memory` has the decimals of the variables, null for
 * one this engine cannot be sure of. The whole line is read before anything is calculated: a Syntax
 * ERROR comes before a Math ERROR. The line becomes nodes `{ at, run, brackets }`: the part that ◀ and ▶
 * go to after an error, the calculation, and how many brackets were typed around it.
 */
export function evaluate(line, memory, setup) {
  if (misread(line)) throw new NotSupported();
  const parts = scan(line);
  if (parts.length === 0) throw syntax();
  let next = 0;
  let depth = 0;
  const waitingNow = { values: 0, commands: 0 };
  const key = () => parts[next]?.key;
  const position = () => parts[next]?.at ?? line.length;

  const root = parse(0);
  if (next < parts.length) throw syntax(position());
  return valueOf(root);

  function push(name, at) {
    if (++waitingNow[name] > STACK[name]) throw new CalcError("Stack ERROR", at);
  }

  function node(at, run) {
    return { at, run, brackets: 0 };
  }

  /** Each open bracket is a command of its own, and every value is kept with 15 digits. */
  function valueOf({ at, run, brackets }) {
    for (let n = 0; n < brackets; n += 1) push("commands", at);
    const value = v.kept(run());
    waitingNow.commands -= brackets;
    return value;
  }

  /** Value of `node` while the operation at `at` waits for it. */
  function waiting(node, at) {
    push("commands", at);
    const value = valueOf(node);
    waitingNow.commands -= 1;
    return value;
  }

  /** An operation on two values; the left one waits for the right one. */
  function binary(first, second, combine) {
    return node(first.at, () => {
      const left = valueOf(first);
      push("values", first.at);
      const right = waiting(second, first.at);
      push("values", first.at);
      waitingNow.values -= 2;
      const { dec, exact } = combine(left, right);
      return { dec: inRange(dec), exact };
    });
  }

  /** `a+b%` and `a−b%`: b% of a. */
  function share(first, { at, percentage, brackets }, sign) {
    return node(first.at, () => {
      const left = valueOf(first);
      push("values", first.at);
      const right = waiting({ at, run: () => valueOf(percentage), brackets }, first.at);
      waitingNow.values -= 1;
      return v.percentOff(left, right, sign);
    });
  }

  function constant(at, result) {
    return node(at, () => result);
  }

  /** Up to the matching `)`, which may be left out at the end of the line. */
  function bracket() {
    const inner = parse(0);
    if (key() !== undefined && key() !== ")") throw syntax(position());
    next += 1;
    inner.brackets += 1;
    return inner;
  }

  /** The power of `^(`, which is one command like `sin(`. */
  function exponent() {
    depth += 1;
    const inner = bracket();
    depth -= 1;
    inner.brackets -= 1;
    return inner;
  }

  function callArguments() {
    const list = [];
    if (key() !== undefined && key() !== ")") {
      list.push(parse(0));
      while (key() === ",") {
        next += 1;
        list.push(parse(0));
      }
      if (key() !== undefined && key() !== ")") throw syntax(position());
    }
    next += 1;
    return list;
  }

  function call(at, count, work) {
    const list = callArguments();
    return node(at, () => {
      push("commands", at);
      if (!count.includes(list.length)) throw argumentError();
      const value = work(...list.map(valueOf));
      waitingNow.commands -= 1;
      return value;
    });
  }

  function operand() {
    const at = position();
    const part = parts[next];
    next += 1;
    if (!part) throw syntax(at);
    if (part.key === "number") return node(at, () => v.typedNumber(part.digits, part.exponent));
    if (part.key === "-" || part.key === "−") {
      const inner = parse(SIGN);
      return { ...node(at, () => v.neg(waiting(inner, at))), negated: inner };
    }
    if (part.key === "+") {
      const inner = parse(SIGN);
      return node(at, () => waiting(inner, at));
    }
    if (part.key in CONSTANTS) return constant(at, CONSTANTS[part.key]);
    if (VARIABLES.has(part.key)) {
      return node(at, () => {
        if (!memory[part.key]) throw new NotSupported();
        return v.remembered(memory[part.key]);
      });
    }
    if (part.key === "(") return bracket();
    if (part.key === "e^(") return binary(constant(at, v.E), exponent(), v.pow);
    if (part.key === "⏨^(") return binary(constant(at, v.fraction(10)), exponent(), v.pow);
    if (part.key === "log(") return call(at, [1, 2], (a, b) => (b ? v.logBase(a, b) : v.log(a)));
    if (part.key in FUNCTIONS) {
      const [count, work] = FUNCTIONS[part.key];
      return call(at, [count], (...values) => work(...values, setup));
    }
    throw syntax(at);
  }

  /** `a⌟b` is a fraction, `a⌟b⌟c` a mixed fraction: (−2)⌟1⌟3 is −2⅓. */
  function fractionOf(first) {
    const second = parse(FRACTION + 1);
    if (key() !== "⌟") return binary(first, second, v.div);
    next += 1;
    const third = parse(FRACTION + 1);
    if (key() === "⌟") throw syntax(position());
    // The Rust engine takes brackets around all three for the boxes of its template
    const boxes = [first, second, third];
    if (boxes.every(({ brackets }) => brackets > 0)) for (const box of boxes) box.brackets -= 1;
    const rest = binary(second, third, v.div);
    if (!first.negated) return binary(first, rest, v.add);
    const size = binary(first.negated, rest, v.add);
    return { ...node(first.at, () => v.neg(waiting(size, first.at))), negated: size };
  }

  /** What may follow a value without a `×`. A number may not. */
  function startsFactor() {
    return VARIABLES.has(key()) || key() in CONSTANTS || key() in FUNCTIONS
      || ["(", "log(", "e^(", "⏨^("].includes(key());
  }

  function parse(minimum) {
    if (depth >= DEPTH_LIMIT) throw new CalcError("Stack ERROR", position());
    depth += 1;
    const expression = parseOperators(minimum);
    depth -= 1;
    return expression;
  }

  function parseOperators(minimum) {
    let left = operand();
    for (;;) {
      const first = left;
      const operator = key();
      if (operator in POSTFIX) {
        next += 1;
        left = node(first.at, () => POSTFIX[operator](valueOf(first)));
        if (operator === "%") left.percentage = first;
      } else if (operator === "^(") {
        next += 1;
        left = binary(first, exponent(), v.pow);
      } else if (operator === "ˣ√(") {
        next += 1;
        const radicand = bracket();
        left = binary(radicand, binary(constant(first.at, v.ONE), first, v.div), v.pow);
      } else if (operator === "⌟" && minimum <= FRACTION) {
        next += 1;
        left = fractionOf(first);
      } else if (operator in INFIX && INFIX[operator][0] >= minimum) {
        next += 1;
        const [strength, combine] = INFIX[operator];
        const second = parse(strength + 1);
        left = second.percentage && strength === INFIX["+"][0]
          ? share(first, second, operator === "+" ? 1 : -1)
          : binary(first, second, combine);
      } else if (startsFactor() && minimum <= IMPLICIT_PRODUCT) {
        left = binary(first, parse(IMPLICIT_PRODUCT + 1), v.mul);
      } else {
        return left;
      }
    }
  }
}
