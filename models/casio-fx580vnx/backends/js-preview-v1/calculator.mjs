/**
 * Arithmetic of the fallback engine. It either returns digits that are right or refuses:
 * rational numbers stay exact, everything else is a double with a bound on its error, and a result
 * whose ten digits that error could change throws `NotSupported`.
 */

export class CalcError extends Error {}
const math = () => new CalcError("Math ERROR");
const syntax = () => new CalcError("Syntax ERROR");

/** The calculation is beyond what this engine can do correctly. */
export class NotSupported extends Error {}

const EPS = 2 ** -52;
const LIMIT = 10n ** 100n;
/** Longest exact numerator or denominator, in bits. */
const EXACT_BITS = 2000;

const abs = (n) => (n < 0n ? -n : n);
const bits = (n) => abs(n).toString(16).length * 4;

function gcd(a, b) {
  while (b) [a, b] = [b, a % b];
  return a;
}

/** The Rust engine rounds every number that has no exact form to 15 digits. */
const STORED_ERROR = 5e-15;

/** Value n/d: exact as long as the Rust engine keeps it so. */
function exact(n, d = 1n) {
  const x = ratio(n, d);
  if ((abs(x.n) < 10n ** 15n && x.d < 10n ** 15n) || hasStoredDigits(x)) return x;
  const { v } = toApprox(x);
  return approx(v, Math.abs(v) * EPS);
}

/** Whether 15 digits are enough to write an exact value. */
function hasStoredDigits({ n, d }) {
  const scaled = abs(n) * 10n ** 120n;
  return scaled % d === 0n && (scaled / d).toString().replace(/0+$/, "").length <= 15;
}

function ratio(n, d) {
  if (d === 0n) throw math();
  if (abs(n) >= LIMIT * abs(d)) throw math();
  if (bits(n) > EXACT_BITS || bits(d) > EXACT_BITS) throw new NotSupported();
  // Smaller than the calculator can hold
  if (n !== 0n && abs(n) * LIMIT < abs(d) * 10n) throw new NotSupported();
  const g = gcd(abs(n), abs(d)) * (d < 0n ? -1n : 1n);
  return { n: n / g, d: d / g };
}

/** Value v, off by at most `err` before it is stored. */
function approx(v, err) {
  err += Math.abs(v) * STORED_ERROR;
  if (Number.isNaN(v) || Math.abs(v) >= 1e100) throw math();
  // The sign, or whether it is zero, would be a guess
  if (!(err < Math.abs(v) * 1e-6) || Math.abs(v) < 1e-98) throw new NotSupported();
  return { v, err };
}

const isExact = (x) => x.d !== undefined;
const isInteger = (x) => isExact(x) && x.d === 1n;
const isZero = (x) => isExact(x) && x.n === 0n;
const isNegative = (x) => (isExact(x) ? x.n < 0n : x.v < 0);

function ratioToNumber(n, d) {
  // Keep 64 bits of quotient, whatever the size of the operands
  const shift = Math.max(0, 64 - bits(n) + bits(d));
  return Number((n << BigInt(shift)) / d) / 2 ** shift;
}

function toApprox(x) {
  if (!isExact(x)) return x;
  if (x.n === 0n) return { v: 0, err: 0 };
  const shift = Math.max(0, 64 - bits(x.n) + bits(x.d));
  if (shift > 1000) throw new NotSupported();
  const v = ratioToNumber(x.n, x.d);
  return { v, err: Math.abs(v) * (hasStoredDigits(x) ? EPS : STORED_ERROR + EPS) };
}

/** Result of a function of doubles with slope `slope` at x. */
const applied = (x, v, slope) => approx(v, x.err * Math.abs(slope) + Math.abs(v) * EPS * 4);

const neg = (x) => (isExact(x) ? { n: -x.n, d: x.d } : { v: -x.v, err: x.err });

function add(a, b) {
  if (isExact(a) && isExact(b)) return exact(a.n * b.d + b.n * a.d, a.d * b.d);
  const [x, y] = [toApprox(a), toApprox(b)];
  const v = x.v + y.v;
  return approx(v, x.err + y.err + Math.abs(v) * EPS);
}

function mul(a, b) {
  if (isExact(a) && isExact(b)) return exact(a.n * b.n, a.d * b.d);
  if (isZero(a) || isZero(b)) return exact(0n);
  const [x, y] = [toApprox(a), toApprox(b)];
  const v = x.v * y.v;
  return approx(v, Math.abs(x.v) * y.err + Math.abs(y.v) * x.err + Math.abs(v) * EPS);
}

function inverse(x) {
  if (isExact(x)) return exact(x.d, x.n);
  return applied(x, 1 / x.v, 1 / (x.v * x.v));
}

const div = (a, b) => mul(a, inverse(b));

function powInteger(x, k) {
  const e = abs(k);
  if (e * BigInt(Math.max(bits(x.n), bits(x.d))) > BigInt(EXACT_BITS * 2)) return null;
  const power = k < 0n ? exact(x.d ** e, x.n ** e) : exact(x.n ** e, x.d ** e);
  if (e <= 20n || hasStoredDigits(x)) return power;
  // The Rust engine raises the rounded base here
  const { v, err } = toApprox(power);
  return approx(v, err + Math.abs(v) * Number(e) * STORED_ERROR);
}

function pow(a, b) {
  if (isZero(a)) {
    if (isZero(b) || isNegative(b)) throw math();
    return a;
  }
  if (isZero(b)) return exact(1n);
  if (isExact(a) && isInteger(b)) {
    if (a.d === 1n && abs(a.n) === 1n) return b.n % 2n ? a : exact(1n);
    const power = powInteger(a, b.n);
    if (power) return power;
  }
  let sign = 1;
  if (isNegative(a)) {
    // (−8)^(1⌟3) = −2: a root of a negative number needs an odd index
    if (!isExact(b)) throw new NotSupported();
    if (b.d % 2n === 0n) throw math();
    sign = b.n % 2n ? -1 : 1;
  }
  const [x, y] = [toApprox(a), toApprox(b)];
  const v = Math.abs(x.v) ** y.v;
  if (v === 0) throw new NotSupported();
  const relative = (Math.abs(y.v) * x.err) / Math.abs(x.v) + Math.abs(Math.log(Math.abs(x.v))) * y.err;
  return approx(sign * v, v * (relative + 4 * EPS));
}

/** Exact k-th root of a non-negative integer, or null. */
function integerRoot(n, k) {
  let low = 0n;
  let high = 1n << BigInt(Math.ceil(bits(n) / k) + 1);
  while (low < high) {
    const mid = (low + high + 1n) / 2n;
    if (mid ** BigInt(k) <= n) low = mid;
    else high = mid - 1n;
  }
  return low ** BigInt(k) === n ? low : null;
}

function root(x, k) {
  if (k === 2 && isNegative(x)) throw math();
  if (isExact(x)) {
    const [n, d] = [integerRoot(abs(x.n), k), integerRoot(x.d, k)];
    if (n !== null && d !== null) return exact(x.n < 0n ? -n : n, d);
  }
  const a = toApprox(x);
  const v = k === 2 ? Math.sqrt(a.v) : Math.cbrt(a.v);
  return applied(a, v, v / (k * a.v));
}

function log10(x) {
  if (isZero(x) || isNegative(x)) throw math();
  if (isExact(x)) {
    const power = x.d === 1n ? x.n.toString() : x.n === 1n ? x.d.toString() : "";
    if (/^10*$/.test(power)) return exact(BigInt(power.length - 1) * (x.d === 1n ? 1n : -1n));
  }
  const a = toApprox(x);
  return applied(a, Math.log10(a.v), 1 / (a.v * Math.LN10));
}

function ln(x) {
  if (isZero(x) || isNegative(x)) throw math();
  if (isExact(x) && x.n === x.d) return exact(0n);
  const a = toApprox(x);
  return applied(a, Math.log(a.v), 1 / a.v);
}

const TURN = { DEG: 360n, RAD: null, GRA: 400n };
const radians = (unit) => (unit === "RAD" ? 1 : (2 * Math.PI) / Number(TURN[unit]));

/** sin of k × 30°. */
const SINE = [exact(0n), exact(1n, 2n), null, exact(1n), null, exact(1n, 2n)];

/** Twelfths of a turn in an exact angle, or null when it is not a whole number of them. */
function twelfths(x, unit) {
  if (!isExact(x) || unit === "RAD") return isZero(x) ? 0 : null;
  const t = ratio(x.n * 12n, x.d * TURN[unit]);
  return t.d === 1n ? Number(((t.n % 12n) + 12n) % 12n) : null;
}

/** An exact angle within one turn: a double could not hold 10¹⁵ + 0.1 degrees. */
function withinTurn(x, unit) {
  const whole = toApprox(x);
  const a = isExact(x) && unit !== "RAD" ? toApprox(ratio(x.n % (TURN[unit] * x.d), x.d)) : whole;
  const err = a.err + (isExact(x) && hasStoredDigits(x) ? 0 : whole.err);
  return { v: a.v * radians(unit), err: err * radians(unit) + Math.abs(a.v * radians(unit)) * EPS * 2 };
}

/** The calculator takes angles up to about nine digits only, by unit. */
function checkAngle(x, unit) {
  const limit = { DEG: 9e9, RAD: 157079632.7, GRA: 1e10 }[unit];
  if (Math.abs(toApprox(x).v) >= limit) throw new NotSupported();
}

function sin(x, unit, quarter = 0) {
  checkAngle(x, unit);
  const t = twelfths(x, unit);
  if (t !== null) {
    const at = (t + 3 * quarter) % 12;
    const value = SINE[at % 6];
    if (value) return at < 6 ? value : neg(value);
  }
  const a = withinTurn(x, unit);
  return quarter ? applied(a, Math.cos(a.v), 1) : applied(a, Math.sin(a.v), 1);
}

const cos = (x, unit) => sin(x, unit, 1);

function tan(x, unit) {
  checkAngle(x, unit);
  if (isExact(x) && unit !== "RAD") {
    const eighths = ratio(x.n * 8n, x.d * TURN[unit]);
    if (eighths.d === 1n) {
      const at = ((eighths.n % 4n) + 4n) % 4n;
      if (at === 2n) throw math();
      return exact(at === 3n ? -1n : at);
    }
  }
  if (isZero(x)) return x;
  const a = withinTurn(x, unit);
  const v = Math.tan(a.v);
  return applied(a, v, 1 + v * v);
}

function inverseTrig(f, slope, domain) {
  return (x, unit) => {
    if (isZero(x) && f !== Math.acos) return x;
    const a = toApprox(x);
    if (domain && Math.abs(a.v) > 1) {
      if (!isExact(x) && Math.abs(a.v) - a.err <= 1) throw new NotSupported();
      throw math();
    }
    if (isExact(x) && domain && abs(x.n) === x.d) {
      // Ends of the domain, where the slope is infinite
      const quarter = exact(TURN[unit] ?? 0n, 4n);
      if (unit === "RAD") return approx(f(a.v) || 0, EPS * 4);
      if (f === Math.asin) return x.n < 0n ? neg(quarter) : quarter;
      return x.n < 0n ? mul(quarter, exact(2n)) : exact(0n);
    }
    const scale = 1 / radians(unit);
    return applied(a, f(a.v) * scale, slope(a.v) * scale);
  };
}

const asin = inverseTrig(Math.asin, (v) => 1 / Math.sqrt(1 - v * v), true);
const acos = inverseTrig(Math.acos, (v) => 1 / Math.sqrt(1 - v * v), true);
const atan = inverseTrig(Math.atan, (v) => 1 / (1 + v * v), false);

const FUNCTIONS = {
  "√(": (x) => root(x, 2),
  "∛(": (x) => root(x, 3),
  "sin(": sin,
  "cos(": cos,
  "tan(": tan,
  "asin(": asin,
  "acos(": acos,
  "atan(": atan,
  "log(": log10,
  "ln(": ln,
  "Abs(": (x) => (isNegative(x) ? neg(x) : x),
  "(": null,
};

function wholeNumber(x) {
  if (!isExact(x)) throw new NotSupported();
  if (x.d !== 1n || x.n < 0n) throw math();
  return x.n;
}

function factorial(x) {
  const n = wholeNumber(x);
  if (n > 69n) throw math();
  let product = 1n;
  for (let k = 2n; k <= n; k += 1n) product *= k;
  return exact(product);
}

/** nPr, and nCr with `combine`. */
function arrangements(a, b, combine) {
  const [n, r] = [wholeNumber(a), wholeNumber(b)];
  if (r > n || n >= 10n ** 10n) throw math();
  const count = combine && r > n - r ? n - r : r;
  let product = 1n;
  let divisor = 1n;
  for (let k = 0n; k < count; k += 1n) {
    product *= n - k;
    if (combine) divisor *= k + 1n;
    if (product >= LIMIT * divisor) throw math();
  }
  return exact(product, divisor);
}

/** Operators after a value, by what their key types. */
const POSTFIX = {
  "²": (x) => mul(x, x),
  "³": (x) => mul(mul(x, x), x),
  "⁻¹": inverse,
  "!": factorial,
  "%": (x) => div(x, exact(100n)),
};

/** Operators between two values: how tightly they bind, and what they do. */
const INFIX = {
  "+": [10, add],
  "-": [10, (a, b) => add(a, neg(b))],
  "−": [10, (a, b) => add(a, neg(b))],
  "×": [20, mul],
  "÷": [20, div],
  "𝑷": [30, (a, b) => arrangements(a, b, false)],
  "𝑪": [30, (a, b) => arrangements(a, b, true)],
};
const IMPLICIT_PRODUCT = 40;
const SIGN = 60;
const FRACTION = 70;

/** Values and operations that can wait for the rest of the line (manual, p. 184), and open brackets. */
const STACK = { values: 10, commands: 24, brackets: 32 };
/** Longest line, in keys. */
const LINE_LIMIT = 150;

const isDigit = (key) => /^[0-9.]$/.test(key ?? "");
/** What may follow a value without a `×`. A number may not. */
const startsFactor = (key) => ["π", "e", "Ans", "e^(", "⏨^("].includes(key) || key in FUNCTIONS;

/**
 * Evaluates a line given as what each key typed. The whole line is read before anything is
 * calculated, so a Syntax ERROR comes before a Math ERROR: each part is a function of no arguments.
 */
export function evaluate(line, ans, unit) {
  if (line.length > LINE_LIMIT) throw new NotSupported();
  let at = 0;
  const used = { values: 0, commands: 0, brackets: 0 };
  const whole = parse(0);
  // An empty argument at the end of the line may have moved past it
  if (at < line.length) throw syntax();
  return whole();

  function push(...names) {
    for (const name of names) if (++used[name] > STACK[name]) throw new CalcError("Stack ERROR");
  }

  /** Calculates `part` while the operation before it waits. */
  function waiting(part) {
    push("commands");
    const value = part();
    used.commands -= 1;
    return value;
  }

  /** Calculates both sides of an operator, the left one waiting for the right one. */
  function sides(first, second) {
    const left = first();
    push("values");
    const right = waiting(second);
    push("values");
    used.values -= 2;
    return [left, right];
  }

  function number() {
    let text = "";
    while (isDigit(line[at])) text += line[at++];
    if (!/^(\d+\.?\d*|\.\d+)$/.test(text)) throw syntax();
    let exponent = 0;
    if (line[at] === "ᴇ") {
      at += 1;
      let digits = ["+", "-", "−"].includes(line[at]) ? line[at++] : "";
      while (/^[0-9]$/.test(line[at] ?? "")) digits += line[at++];
      digits = digits.replace("−", "-");
      if (!/\d/.test(digits)) throw syntax();
      if (digits.length > 4) throw new NotSupported();
      exponent = Number(digits);
    }
    const [units, fraction = ""] = text.split(".");
    exponent -= fraction.length;
    const mantissa = BigInt(units + fraction);
    return () => (exponent < 0
      ? exact(mantissa, 10n ** BigInt(-exponent))
      : exact(mantissa * 10n ** BigInt(exponent)));
  }

  /** Up to the matching `)`, which may be left out at the end of the line. */
  function argument() {
    push("brackets");
    const value = parse(0);
    if (at < line.length && line[at++] !== ")") throw syntax();
    used.brackets -= 1;
    return value;
  }

  function operand() {
    const key = line[at];
    if (isDigit(key)) return number();
    at += 1;
    if (key === "-" || key === "−") {
      const value = parse(SIGN);
      return () => neg(waiting(value));
    }
    if (key === "+") {
      const value = parse(SIGN);
      return () => waiting(value);
    }
    if (key === "π") return () => approx(Math.PI, EPS * 2);
    if (key === "e") return () => approx(Math.E, EPS * 2);
    if (key === "Ans") return () => (isExact(ans) && !hasStoredDigits(ans) ? toApprox(ans) : ans);
    if (key === "e^(" || key === "⏨^(") {
      const power = argument();
      return key === "e^(" ? () => exponential(sides(() => null, power)[1]) : () => pow(...sides(() => exact(10n), power));
    }
    if (key in FUNCTIONS) {
      if (key !== "(" && (at >= line.length || line[at] === ")")) {
        at += 1;
        return () => { throw new CalcError("Argument ERROR"); };
      }
      const value = argument();
      return key === "(" ? value : () => FUNCTIONS[key](waiting(value), unit);
    }
    throw syntax();
  }

  function parse(minimum) {
    let left = operand();
    for (;;) {
      const key = line[at];
      const first = left;
      if (key in POSTFIX) {
        at += 1;
        left = () => POSTFIX[key](first());
        if (key === "%") left.share = left;
      } else if (key === "^(") {
        at += 1;
        const exponent = argument();
        left = () => pow(...sides(first, exponent));
      } else if (key === "⌟" && minimum <= FRACTION) {
        at += 1;
        const second = parse(FRACTION + 1);
        // a⌟b⌟c is a mixed fraction, with rules of its own for signs
        if (line[at] === "⌟") throw new NotSupported();
        left = () => div(...sides(first, second));
      } else if (key in INFIX && INFIX[key][0] >= minimum) {
        at += 1;
        const [strength, combine] = INFIX[key];
        const second = parse(strength + 1);
        // 100−20% is 100 less 20% of it
        left = second.share && INFIX[key][0] === INFIX["+"][0]
          ? () => {
            const [whole, share] = sides(first, second.share);
            return mul(whole, combine(exact(1n), share));
          }
          : () => combine(...sides(first, second));
      } else if (startsFactor(key) && minimum <= IMPLICIT_PRODUCT) {
        const second = parse(IMPLICIT_PRODUCT + 1);
        left = () => mul(...sides(first, second));
      } else {
        return left;
      }
    }
  }
}

function exponential(x) {
  if (isZero(x)) return exact(1n);
  const a = toApprox(x);
  const v = Math.exp(a.v);
  if (v === 0) throw new NotSupported();
  return applied(a, v, v);
}

/** Ten significant digits, Norm 1: `1.5×10^12`, `0.03`, `3×10^-3`. */
function decimalText(x) {
  if (isZero(x)) return "0";
  const texts = [0, -1, 1].map((side) => {
    const a = toApprox(x);
    return (a.v + side * a.err).toExponential(9);
  });
  if (!isExact(x) && new Set(texts).size > 1) throw new NotSupported();
  const [mantissa, power] = (isExact(x) ? exactExponential(x) : texts[0]).split("e");
  const exponent = Number(power);
  const sign = mantissa.startsWith("-") ? "-" : "";
  const digits = mantissa.replace(/[-.]/g, "").replace(/0+$/, "");
  if (exponent < -2 || exponent >= 10) {
    return `${sign}${digits[0]}${digits.length > 1 ? `.${digits.slice(1)}` : ""}×10^${exponent}`;
  }
  if (exponent < 0) return `${sign}0.${"0".repeat(-exponent - 1)}${digits}`;
  const whole = digits.slice(0, exponent + 1).padEnd(exponent + 1, "0");
  const fraction = digits.slice(exponent + 1);
  return `${sign}${whole}${fraction ? `.${fraction}` : ""}`;
}

/** `toExponential(9)` of an exact value, rounded half up. */
function exactExponential({ n, d }) {
  const magnitude = abs(n);
  let exponent = magnitude.toString().length - d.toString().length;
  const scaled = (e) => {
    const shift = 9 - e;
    return shift >= 0 ? [magnitude * 10n ** BigInt(shift), d] : [magnitude, d * 10n ** BigInt(-shift)];
  };
  const [top, bottom] = scaled(exponent);
  if (top < bottom * 10n ** 9n) exponent -= 1;
  const [p, q] = scaled(exponent);
  let digits = (2n * p + q) / (2n * q);
  if (digits >= 10n ** 10n) {
    digits /= 10n;
    exponent += 1;
  }
  const text = digits.toString();
  return `${n < 0n ? "-" : ""}${text[0]}.${text.slice(1)}e${exponent}`;
}

/** `3.(3)`, or null when the decimals end or the period is too long to look for. */
function recurringText({ n, d }) {
  let rest = d;
  for (const p of [2n, 5n]) while (rest % p === 0n) rest /= p;
  if (rest === 1n || d > 10000n) return null;
  const seen = new Map();
  let digits = "";
  for (let r = abs(n) % d; digits.length < 64; r = (r * 10n) % d) {
    if (seen.has(r)) {
      const from = seen.get(r);
      return `${n < 0n ? "-" : ""}${abs(n) / d}.${digits.slice(0, from)}(${digits.slice(from)})`;
    }
    seen.set(r, digits.length);
    digits += (r * 10n) / d;
  }
  return null;
}

/** The forms `S⇔D` goes through, the one shown first in front. */
export function resultForms(x) {
  const forms = [];
  if (isExact(x)) {
    const size = abs(x.n).toString().length;
    const fits = x.d === 1n ? size <= 10 : size + 1 + x.d.toString().length <= 10;
    if (fits) forms.push(x.d === 1n ? x.n.toString() : `${x.n}/${x.d}`);
    if (!fits && x.d !== 1n) forms.push(decimalText(x));
    const recurring = x.d === 1n ? null : recurringText(x);
    if (recurring) forms.push(recurring);
  }
  const decimal = decimalText(x);
  if (!forms.includes(decimal)) forms.push(decimal);
  return forms;
}

export const ZERO = exact(0n);
