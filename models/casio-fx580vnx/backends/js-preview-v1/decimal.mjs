/**
 * Decimal numbers of the fallback engine: `m × 10^e`, where `m` is 0 or has exactly 24 digits.
 * The same numbers, roundings and limits as `Dec24` in crates/casio-core, so both engines agree on
 * every digit. No result goes through a 64-bit float.
 */

export class CalcError extends Error {
  /** `at`: the part of the line the error is about, when there is one. */
  constructor(code, at) {
    super(code);
    this.at = at;
  }
}
export const mathError = () => new CalcError("Math ERROR");

const DIGITS = 24;
/** Largest power of ten a number on the way may have, and one the calculator can show. */
const LARGEST = 4000;
const LARGEST_SHOWN = 99;

export const P10 = Array.from({ length: 64 }, (_, k) => 10n ** BigInt(k));
const FULL = P10[DIGITS - 1];
const TOO_LONG = P10[DIGITS];

export const ZERO = { m: 0n, e: 0 };

export const size = (n) => (n < 0n ? -n : n);
const half = (n, d) => n / d + ((n % d) * 2n >= d ? 1n : 0n);

/** m × 10^e, rounded half up to 24 digits. */
export function decimal(m, e = 0) {
  if (m === 0n) return ZERO;
  let digits = size(m);
  if (digits >= TOO_LONG) {
    const drop = digits.toString().length - DIGITS;
    digits = half(digits, 10n ** BigInt(drop));
    e += drop;
    if (digits === TOO_LONG) {
      digits = FULL;
      e += 1;
    }
  } else if (digits < FULL) {
    const add = DIGITS - digits.toString().length;
    digits *= P10[add];
    e -= add;
  }
  if (e + DIGITS - 1 < -LARGEST) return ZERO;
  if (e + DIGITS - 1 > LARGEST) throw mathError();
  return { m: m < 0n ? -digits : digits, e };
}

export const whole = (n) => decimal(BigInt(n));
/** Power of ten of the first digit. */
export const topPower = (x) => (x.m === 0n ? 0 : x.e + DIGITS - 1);
export const same = (a, b) => a.m === b.m && a.e === b.e;
export const neg = (x) => ({ m: -x.m, e: x.e });
export const abs = (x) => (x.m < 0n ? neg(x) : x);

/** A number of `digits` (with at most one point) × 10^exponent. */
export function parseDecimal(digits, exponent = 0) {
  const [units, fraction = ""] = digits.split(".");
  return decimal(BigInt(units + fraction), exponent - fraction.length);
}

export function add(a, b) {
  if (a.m === 0n) return b;
  if (b.m === 0n) return a;
  const [big, small] = a.e >= b.e ? [a, b] : [b, a];
  const apart = big.e - small.e;
  if (apart > DIGITS + 2) return big;
  const shift = Math.min(apart, 12);
  let low = small.m;
  if (apart > shift) {
    // Digits far below the last one kept: to the nearest, a tie to the even one
    const d = P10[apart - shift];
    const n = size(low);
    const q = n / d;
    const rest = (n % d) * 2n;
    const rounded = rest > d || (rest === d && q % 2n === 1n) ? q + 1n : q;
    low = low < 0n ? -rounded : rounded;
  }
  return decimal(big.m * P10[shift] + low, big.e - shift);
}

export const sub = (a, b) => add(a, neg(b));
export const mul = (a, b) => decimal(a.m * b.m, a.e + b.e);

export function div(a, b) {
  if (b.m === 0n) throw mathError();
  if (a.m === 0n) return ZERO;
  const [n, d] = [size(a.m), size(b.m)];
  const shift = n < d ? DIGITS : DIGITS - 1;
  const quotient = half(n * P10[shift], d);
  return decimal(a.m < 0n === b.m < 0n ? quotient : -quotient, a.e - b.e - shift);
}

export const less = (a, b) => sub(a, b).m < 0n;

/** Towards zero. */
export function truncate(x) {
  if (x.e >= 0 || x.m === 0n) return x;
  return -x.e >= DIGITS ? ZERO : decimal(x.m / P10[-x.e]);
}

/** The value as an integer of at most 64 bits, or null. */
export function toInteger(x) {
  if (topPower(x) > 18 || !same(x, truncate(x))) return null;
  const n = x.m === 0n ? 0n : x.m / P10[-x.e];
  return BigInt.asIntN(64, n) === n ? n : null;
}

/** x^n by repeated squaring. */
export function powInteger(x, n) {
  let base = x;
  let result = whole(1);
  for (let left = size(n); left > 0n;) {
    if (left & 1n) result = mul(result, base);
    left >>= 1n;
    if (left) base = mul(base, base);
  }
  return n < 0n ? div(whole(1), result) : result;
}

export function roundDigits(x, digits) {
  const d = P10[DIGITS - digits];
  const n = half(size(x.m), d) * d;
  return decimal(x.m < 0n ? -n : n, x.e);
}

export function roundPlaces(x, places) {
  const drop = -places - x.e;
  if (x.m === 0n || drop <= 0) return x;
  if (drop > DIGITS) return ZERO;
  const n = half(size(x.m), P10[drop]);
  return decimal(x.m < 0n ? -n : n, -places);
}

/** Too large for the calculator is a Math ERROR, too small is 0. */
export function inRange(x) {
  if (topPower(x) > LARGEST_SHOWN) throw mathError();
  return topPower(x) < -LARGEST_SHOWN ? ZERO : x;
}

/** What `Ans` and the variables hold: 15 digits. */
export const stored = (x) => inRange(roundDigits(x, 15));

/** Significant digits without the zeros at the end, and the power of ten of the first one. */
export function significant(x, digits) {
  const rounded = roundDigits(x, digits);
  return [size(rounded.m).toString().replace(/0+$/, ""), topPower(rounded)];
}

/** Every digit written out: `1200`, `0.0012`. */
export function plainText(x, digits = 15) {
  if (x.m === 0n) return "0";
  const [text, power] = significant(x, digits);
  const sign = x.m < 0n ? "-" : "";
  if (power < 0) return `${sign}0.${"0".repeat(-power - 1)}${text}`;
  const fraction = text.slice(power + 1);
  return `${sign}${text.slice(0, power + 1).padEnd(power + 1, "0")}${fraction ? `.${fraction}` : ""}`;
}
