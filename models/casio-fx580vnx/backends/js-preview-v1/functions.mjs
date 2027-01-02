/**
 * Roots, logarithms and trigonometry on 24-digit decimals: the methods of
 * crates/casio-core/src/kernel/transcendental.rs step by step, so the last digits agree too.
 */

import {
  ZERO, abs, add, decimal, div, less, mathError, mul, neg, powInteger, roundPlaces, same, size, sub,
  toInteger, topPower, whole,
} from "./decimal.mjs";

const constant = (digits, e) => decimal(BigInt(digits.replaceAll("_", "")), e);

export const ONE = whole(1);
const TWO = whole(2);
export const HALF = decimal(5n, -1);
export const PI = constant("314_159_265_358_979_323_846_264", -23);
/** π as the calculator has it in its memory (manual, p. 53). */
export const STORED_PI = constant("314_159_265_358_980_000_000_000", -23);
const HALF_PI = constant("157_079_632_679_489_661_923_132", -23);
/** π/2 in two parts, to take many turns off an angle without losing digits. */
const HALF_PI_HIGH = constant("157_079_632_679", -11);
const HALF_PI_LOW = constant("489_661_923_132_169_163_975_144", -35);
export const E = constant("271_828_182_845_904_523_536_029", -23);
export const STORED_E = constant("271_828_182_845_904_000_000_000", -23);
const LN2 = constant("693_147_180_559_945_309_417_232", -24);
const LN10 = constant("230_258_509_299_404_568_401_799", -23);
const SQRT2 = constant("141_421_356_237_309_504_880_169", -23);
const SQRT3 = constant("173_205_080_756_887_729_352_745", -23);
/** ln(10^100) */
const EXP_LIMIT = { m: LN10.m, e: LN10.e + 2 };

/** Adds terms until they no longer change the sum. */
function series(first, next) {
  let sum = first;
  for (let n = 1; n <= 40; n += 1) {
    const longer = add(sum, next(n));
    if (same(longer, sum)) break;
    sum = longer;
  }
  return sum;
}

/** k-th root of a positive x: x = scaled × 10^(k·power), a 64-bit guess, then Newton steps. */
function root(x, k, guess, step) {
  const power = Math.floor(topPower(x) / k);
  const scaled = { m: x.m, e: x.e - k * power };
  const start = guess(Number(x.m / 10n ** 8n) * [1e-15, 1e-14, 1e-13][topPower(scaled)]);
  let y = decimal(BigInt(Math.round(start * 1e15)), -15);
  for (let n = 0; n < 3; n += 1) y = step(scaled, y);
  return decimal(y.m, y.e + power);
}

export function sqrt(x) {
  if (x.m < 0n) throw mathError();
  if (x.m === 0n) return x;
  return root(x, 2, Math.sqrt, (a, y) => mul(add(y, div(a, y)), HALF));
}

export function cbrt(x) {
  if (x.m === 0n) return x;
  const step = (a, y) => div(add(mul(y, TWO), div(a, mul(y, y))), whole(3));
  const y = root(abs(x), 3, Math.cbrt, step);
  return x.m < 0n ? neg(y) : y;
}

export function exp(x) {
  if (x.m === 0n) return ONE;
  if (less(EXP_LIMIT, x)) throw mathError();
  if (less(x, neg(EXP_LIMIT))) return ZERO;
  // x = k·ln 2 + 16u
  const k = roundPlaces(div(x, LN2), 0);
  const u = div(sub(x, mul(k, LN2)), whole(16));
  let term = ONE;
  let y = series(ONE, (n) => (term = div(mul(term, u), whole(n))));
  for (let n = 0; n < 4; n += 1) y = mul(y, y);
  return mul(y, powInteger(TWO, toInteger(k)));
}

export function ln(x) {
  if (x.m <= 0n) throw mathError();
  if (same(x, ONE)) return ZERO;
  if (same(x, STORED_E)) return ONE;
  // x = m × 2^twos × 10^power, with m near 1
  let m = { m: x.m, e: ONE.e };
  let twos = 0;
  for (; less(SQRT2, m); twos += 1) m = mul(m, HALF);
  const u = sqrt(m);
  const t = div(sub(u, ONE), add(u, ONE));
  const square = mul(t, t);
  let power = t;
  const sum = series(t, (n) => div((power = mul(power, square)), whole(2 * n + 1)));
  return add(add(mul(sum, whole(4)), mul(LN2, whole(twos))), mul(LN10, whole(topPower(x))));
}

export function log10(x) {
  if (x.m <= 0n) throw mathError();
  return x.m === ONE.m ? whole(topPower(x)) : div(ln(x), LN10);
}

export function logBase(base, x) {
  if (base.m <= 0n || same(base, ONE) || x.m <= 0n) throw mathError();
  const top = ln(x);
  return div(top, ln(base));
}

const HALF_TURN = { DEG: whole(180), GRA: whole(200) };
const fromRadians = (x, unit) => (unit === "RAD" ? x : div(mul(x, HALF_TURN[unit]), PI));

/** Quarter turns in an angle, and what is left in radians, at most π/4. */
function quarters(x, unit) {
  if (unit === "RAD") {
    const q = roundPlaces(div(x, HALF_PI), 0);
    return [q, sub(sub(x, mul(q, HALF_PI_HIGH)), mul(q, HALF_PI_LOW))];
  }
  const quarter = unit === "DEG" ? whole(90) : whole(100);
  const q = roundPlaces(div(x, quarter), 0);
  return [q, div(mul(sub(x, mul(q, quarter)), PI), HALF_TURN[unit])];
}

function sinCos(x, unit) {
  const [q, r] = quarters(x, unit);
  const square = mul(r, r);
  const terms = (first, shift) => {
    let term = first;
    return series(first, (n) => (term = neg(div(mul(term, square), whole((2 * n + shift - 1) * (2 * n + shift))))));
  };
  const [s, c] = r.m === 0n ? [ZERO, ONE] : [terms(r, 1), terms(ONE, 0)];
  const turn = Number(((toInteger(q) % 4n) + 4n) % 4n);
  return [[s, c], [c, neg(s)], [neg(s), neg(c)], [neg(c), s]][turn];
}

export const sin = (x, unit) => sinCos(x, unit)[0];
export const cos = (x, unit) => sinCos(x, unit)[1];

export function tan(x, unit) {
  const [s, c] = sinCos(x, unit);
  return div(s, c);
}

function atanRadians(x) {
  if (x.m === 0n) return ZERO;
  let t = abs(x);
  const inverted = less(ONE, t);
  if (inverted) t = div(ONE, t);
  const shifted = less(sub(TWO, SQRT3), t);
  if (shifted) t = div(sub(mul(t, SQRT3), ONE), add(SQRT3, t));
  const square = mul(t, t);
  let power = t;
  let y = series(t, (n) => div((power = neg(mul(power, square))), whole(2 * n + 1)));
  if (shifted) y = add(div(PI, whole(6)), y);
  if (inverted) y = sub(HALF_PI, y);
  return x.m < 0n ? neg(y) : y;
}

function asinRadians(x) {
  if (less(ONE, abs(x))) throw mathError();
  if (size(x.m) === ONE.m && x.e === ONE.e) return x.m < 0n ? neg(HALF_PI) : HALF_PI;
  return atanRadians(div(x, sqrt(sub(ONE, mul(x, x)))));
}

export const atan = (x, unit) => fromRadians(atanRadians(x), unit);
export const asin = (x, unit) => fromRadians(asinRadians(x), unit);
export const acos = (x, unit) => fromRadians(sub(HALF_PI, asinRadians(x)), unit);
