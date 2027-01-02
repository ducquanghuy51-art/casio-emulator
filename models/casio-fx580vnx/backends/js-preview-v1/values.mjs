/**
 * A value is a decimal with, as long as it is known, the exact number it stands for:
 * `{ n, d }` a fraction, `{ terms, d }` a sum of one or two roots over d, `{ n, d, pi: true }` a part of π.
 * LineO only ever shows fractions, but √2×√2 and sin(45)² have to come out as 2 and 1⌟2.
 * Follows exact_rational.rs, exact_surd.rs, exact_trig.rs and power_root.rs in crates/casio-core,
 * with their limits: where the Rust engine gives the exact number up, this one does too.
 */

import {
  ZERO as NOTHING, abs as absolute, add as plus, decimal, div as over, inRange, less, mathError, mul as times,
  neg as minus, parseDecimal, plainText, powInteger, roundDigits, same,
  size, stored, toInteger, topPower, truncate, whole,
} from "./decimal.mjs";
import * as f from "./functions.mjs";

/** The exact number is beyond what the calculator keeps; the decimal goes on alone. */
class TooBig extends Error {}

const LARGEST = 2n ** 127n - 1n;
const big = (n) => {
  if (size(n) > LARGEST) throw new TooBig();
  return n;
};
function exactly(make) {
  try {
    return make();
  } catch (error) {
    if (error instanceof TooBig) return null;
    throw error;
  }
}

function gcd(a, b) {
  while (b) [a, b] = [b, a % b];
  return a;
}

/** n/d in lowest terms. */
function ratio(n, d = 1n) {
  const g = gcd(size(n), size(d)) * (d < 0n ? -1n : 1n);
  return { n: big(n / g), d: big(d / g) };
}

export const isRatio = (exact) => Boolean(exact) && !exact.pi && !exact.terms;
/** 1/3, and not 2 */
export const isFraction = (exact) => isRatio(exact) && exact.d !== 1n;
const isNothing = (exact) => isRatio(exact) && exact.n === 0n;
const addRatios = (a, b) => {
  const g = gcd(a.d, b.d);
  return ratio(big(big(a.n * (b.d / g)) + big(b.n * (a.d / g))), big(a.d * (b.d / g)));
};
const mulRatios = (a, b) => {
  const [g, h] = [gcd(size(a.n), b.d), gcd(size(b.n), a.d)];
  return ratio(big((a.n / g) * (b.n / h)), big((a.d / h) * (b.d / g)));
};
const ratioDecimal = ({ n, d }) => (d === 1n ? decimal(n) : over(decimal(n), decimal(d)));

function squareRoot(n) {
  if (n < 2n) return n;
  let x = BigInt(Math.floor(Math.sqrt(Number(n)))) + 1n;
  for (let y = (x + n / x) / 2n; y < x; y = (x + n / x) / 2n) x = y;
  return x * x === n ? x : null;
}

const SMALL_FACTOR = 1000n;
const MAX_RADICAND = 100000n;

/** [s, r] with n = s²·r, where r has no square factor or is beyond MAX_RADICAND. */
function takeSquares(n) {
  let s = 1n;
  let r = 1n;
  for (let p = 2n; p < SMALL_FACTOR && p <= n; p += p === 2n ? 1n : 2n) {
    for (; n % (p * p) === 0n; n /= p * p) s *= p;
    if (n % p === 0n) {
      n /= p;
      r *= p;
    }
  }
  // What is left has factors above 1000 only: t², or t² times one factor small enough to be shown
  for (let p = 1n; p * r <= MAX_RADICAND && p <= n; p = p === 1n ? SMALL_FACTOR + 1n : p + 2n) {
    const t = n % p === 0n ? squareRoot(n / p) : null;
    // The Rust engine looks for factors up to 10⁶
    if (t !== null && t <= 1000000n) return [s * t, r * p];
  }
  return [s, r * n];
}

/** (c₁√r₁ + c₂√r₂)/d from terms [c, r], with equal roots put together. */
function roots(terms, d) {
  const sum = new Map();
  for (const [c, r] of terms) {
    const [s, rest] = takeSquares(r);
    sum.set(rest, big((sum.get(rest) ?? 0n) + big(c * s) * (d < 0n ? -1n : 1n)));
  }
  const left = [...sum].filter(([, c]) => c !== 0n).sort(([a], [b]) => (a < b ? -1 : 1));
  const g = left.reduce((all, [, c]) => gcd(all, size(c)), size(big(d)));
  const bottom = size(d) / g;
  if (left.length === 0 || left.length > 2 || bottom > 10000n) throw new TooBig();
  if (left.some(([r]) => r > MAX_RADICAND)) throw new TooBig();
  return { terms: left.map(([r, c]) => [c / g, r]), d: bottom };
}

/** Fractions and sums of roots calculate together as sums of roots; parts of π do not. */
function asRoots(exact) {
  if (exact.pi || isNothing(exact)) throw new TooBig();
  return exact.terms ? exact : roots([[exact.n, 1n]], exact.d);
}
const simplest = (sum) => (sum.terms.length === 1 && sum.terms[0][1] === 1n ? ratio(sum.terms[0][0], sum.d) : sum);

function addRoots(a, b) {
  const g = gcd(a.d, b.d);
  const scaled = (x, by) => x.terms.map(([c, r]) => [big(c * by), r]);
  return roots([...scaled(a, b.d / g), ...scaled(b, a.d / g)], big(a.d * (b.d / g)));
}

const mulRoots = (a, b) =>
  roots(a.terms.flatMap(([c, r]) => b.terms.map(([k, q]) => [big(c * k), r * q])), big(a.d * b.d));

function divRoots(a, b) {
  const [[c, r], second] = b.terms;
  const top = mulRoots(a, roots(second ? [[big(c * b.d), r], [big(-second[0] * b.d), second[1]]] : [[b.d, r]], 1n));
  const bottom = second ? big(c * c * r) - big(second[0] * second[0] * second[1]) : big(c * r);
  return roots(top.terms, big(top.d * bottom));
}

function rootsDecimal({ terms, d }) {
  let sum = NOTHING;
  for (const [c, r] of terms) sum = plus(sum, r === 1n ? decimal(c) : times(decimal(c), f.sqrt(decimal(r))));
  return d === 1n ? sum : over(sum, decimal(d));
}

export const plain = (dec) => ({ dec, exact: null });
export const fraction = (n, d = 1n) => {
  const exact = ratio(BigInt(n), BigInt(d));
  return { dec: ratioDecimal(exact), exact };
};
export const ZERO = fraction(0);
export const ONE = fraction(1);
const HUNDRED = fraction(100);

const rootsValue = (terms, d) => {
  const sum = roots(terms, d);
  return { dec: rootsDecimal(sum), exact: simplest(sum) };
};
function partOfPi(n, d) {
  const part = ratio(BigInt(n), BigInt(d));
  const dec = times(ratioDecimal(part), f.PI);
  if (part.n === 0n) return ZERO;
  return { dec, exact: less(absolute(dec), whole(1000000)) ? { ...part, pi: true } : null };
}
export const PI = partOfPi(1, 1);
export const E = plain(f.E);

/** A decimal written out, as a fraction. Up to 18 decimals. */
function exactDecimal(digits) {
  const [units, decimals = ""] = digits.split(".");
  if (decimals.length > 18) return null;
  return exactly(() => ratio(big(BigInt(units + decimals)), 10n ** BigInt(decimals.length)));
}

/** A typed number. With `×10ˣ` it is a decimal only. */
export const typedNumber = (digits, exponent) => ({
  dec: inRange(parseDecimal(digits, exponent ?? 0)),
  exact: exponent === undefined ? exactDecimal(digits) : null,
});

/** What a memory holds: 15 digits, with the fraction or the roots. π is only a number there (manual, p. 49). */
export const memorized = ({ dec, exact }) => ({ dec: stored(dec), exact: exact?.pi ? null : exact });

/**
 * What is read back from a memory. A number that uses all 15 digits has most likely been cut off
 * there, as 0.333333333333333 is, and stands for no fraction.
 */
export const remembered = ({ dec, exact }) => ({
  dec,
  exact: exact ?? (toInteger(dec) !== null || same(roundDigits(dec, 14), dec) ? exactDecimal(plainText(dec)) : null),
});

/**
 * A value as the calculator keeps it, with 15 digits (manual, p. 185). The exact number stays as long
 * as its numerator has no more digits than that.
 */
export function kept({ dec, exact }) {
  if (!exact) return plain(same(dec, f.E) ? f.STORED_E : stored(dec));
  if (exact.pi) return { dec: stored(times(ratioDecimal(exact), f.STORED_PI)), exact };
  if (exact.terms) return { dec: stored(rootsDecimal(exact)), exact };
  const full = ratioDecimal(exact);
  const fits = size(exact.n) < 10n ** 15n || (exact.d === 1n && same(full, stored(full)));
  return { dec: stored(full), exact: fits ? exact : null };
}

const negated = (exact) => (exact.terms ? { ...exact, terms: exact.terms.map(([c, r]) => [-c, r]) } : { ...exact, n: -exact.n });
export const neg = ({ dec, exact }) => ({ dec: minus(dec), exact: exact && negated(exact) });
export const abs = (x) => (x.dec.m < 0n ? neg(x) : x);

function exactSum(a, b) {
  if (isNothing(a)) return b;
  if (isNothing(b)) return a;
  if (!a || !b) return null;
  if (isRatio(a) && isRatio(b)) return addRatios(a, b);
  if (a.pi && b.pi) {
    const sum = addRatios(a, b);
    return sum.n === 0n ? sum : { ...sum, pi: true };
  }
  return simplest(addRoots(asRoots(a), asRoots(b)));
}
/** Without an exact number, a sum of which only the 15th digit is left is 0. */
export function add(a, b) {
  const dec = plus(a.dec, b.dec);
  const lastDigits = Math.max(topPower(a.dec), topPower(b.dec)) - 13;
  const residue = a.dec.m !== 0n && b.dec.m !== 0n && topPower(dec) <= lastDigits;
  return kept({ dec: residue ? NOTHING : dec, exact: exactly(() => exactSum(a.exact, b.exact)) });
}
export const sub = (a, b) => add(a, neg(b));

function exactProduct(a, b) {
  if (!a || !b) return null;
  if (isNothing(a) || isNothing(b)) return ZERO.exact;
  if (isRatio(a) && isRatio(b)) return mulRatios(a, b);
  if ((a.pi && isRatio(b)) || (b.pi && isRatio(a))) return { ...mulRatios(a, b), pi: true };
  return simplest(mulRoots(asRoots(a), asRoots(b)));
}
export const mul = (a, b) => ({ dec: times(a.dec, b.dec), exact: exactly(() => exactProduct(a.exact, b.exact)) });

function exactQuotient(a, b) {
  if (!a || !b) return null;
  if (isNothing(b) && !a.terms) throw mathError();
  const inverse = (x) => ({ n: x.n < 0n ? -x.d : x.d, d: size(x.n) });
  if (isRatio(a) && isRatio(b)) return mulRatios(a, inverse(b));
  if (a.pi && isRatio(b)) return { ...mulRatios(a, inverse(b)), pi: true };
  if (a.pi && b.pi) return mulRatios(a, inverse(b));
  return simplest(divRoots(asRoots(a), asRoots(b)));
}
export const div = (a, b) => ({ dec: over(a.dec, b.dec), exact: exactly(() => exactQuotient(a.exact, b.exact)) });

/** Exact k-th root of a whole number, or null. */
function wholeRoot(n, k) {
  let low = 0n;
  let high = 1n << BigInt(Math.ceil(n.toString(2).length / k));
  while (low < high) {
    const middle = (low + high + 1n) / 2n;
    if (middle ** BigInt(k) <= n) low = middle;
    else high = middle - 1n;
  }
  return low ** BigInt(k) === n ? low : null;
}

/** x^(m/q) of a fraction with exact q-th roots: (−8)^(2⌟3) = 4. */
function exactRoot(x, m, q) {
  if (!isRatio(x) || x.n === 0n || q < 2n || q > 12n || size(m) > 20n || (x.n < 0n && q % 2n === 0n)) return null;
  const [n, d] = [wholeRoot(size(x.n), Number(q)), wholeRoot(x.d, Number(q))];
  return n === null || d === null ? null : powRatio({ n: x.n < 0n ? -n : n, d }, m);
}
function powRatio({ n, d }, k) {
  if (n === 0n && k < 0n) throw mathError();
  return k < 0n ? ratio(big(d ** -k), big(n ** -k)) : ratio(big(n ** k), big(d ** k));
}

export function sqrt(x) {
  const dec = f.sqrt(x.dec);
  const { exact } = x;
  return {
    dec,
    exact: isRatio(exact)
      ? exactly(() => (exact.n === 0n ? exact : simplest(roots([[1n, big(exact.n * exact.d)]], exact.d))))
      : null,
  };
}

export function cbrt(x) {
  if (x.dec.m === 0n) return ZERO;
  return { dec: inRange(f.cbrt(x.dec)), exact: exactly(() => exactRoot(x.exact, 1n, 3n)) };
}

/** The fraction with a denominator up to 9999 that equals x in its first `digits` digits, or null. */
function nearestRatio(x, digits) {
  const target = roundDigits(x, digits);
  let rest = absolute(target);
  let [n0, d0, n1, d1] = [0n, 1n, 1n, 0n];
  for (;;) {
    const units = toInteger(truncate(rest));
    if (units === null) return null;
    [n0, n1, d0, d1] = [n1, units * n1 + n0, d1, units * d1 + d0];
    if (d1 > 9999n) return null;
    const found = ratio(target.m < 0n ? -n1 : n1, d1);
    if (same(roundDigits(ratioDecimal(found), digits), target)) return found;
    const part = plus(rest, minus(truncate(rest)));
    if (part.m === 0n) return null;
    rest = over(whole(1), part);
  }
}

export function pow(x, y) {
  if (x.dec.m === 0n) {
    if (y.dec.m > 0n) return ZERO;
    throw mathError();
  }
  const k = toInteger(y.dec);
  if (k === 0n) return ONE;
  if (k !== null) {
    const dec = inRange(powInteger(x.dec, k));
    const exact = exactly(() => {
      if (size(k) > 20n || !x.exact || x.exact.pi) return null;
      if (!x.exact.terms) return powRatio(x.exact, k);
      return k === 2n ? simplest(mulRoots(x.exact, x.exact)) : null;
    });
    return { dec, exact };
  }
  const positive = () => f.exp(times(y.dec, f.ln(absolute(x.dec))));
  let power = isRatio(y.exact) ? y.exact : null;
  // A negative base needs the fraction that 15 stored digits stand for: (−8)^(2ᴇ−1)
  if (!power && x.dec.m < 0n) power = exactly(() => nearestRatio(y.dec, 15));
  if (!power) {
    if (x.dec.m < 0n) throw mathError();
    return plain(inRange(positive()));
  }
  const { n: m, d: q } = power;
  if (q === 2n && size(m) === 1n) return m < 0n ? div(ONE, sqrt(x)) : sqrt(x);
  // (−8)^(1⌟3) = −2: a root of a negative number needs an odd index
  if (x.dec.m < 0n && q % 2n === 0n) throw mathError();
  const dec = positive();
  return {
    dec: inRange(x.dec.m < 0n && m % 2n !== 0n ? minus(dec) : dec),
    exact: exactly(() => exactRoot(x.exact, m, q)),
  };
}

/** sin of k × 15°, k = 0…6. */
const SINES = [
  ZERO, rootsValue([[1n, 6n], [-1n, 2n]], 4n), fraction(1, 2), rootsValue([[1n, 2n]], 2n), rootsValue([[1n, 3n]], 2n),
  rootsValue([[1n, 6n], [1n, 2n]], 4n), ONE,
];
/** tan of k × 15°, k = 0…5. */
const TANGENTS = [
  ZERO, rootsValue([[2n, 1n], [-1n, 3n]], 1n), rootsValue([[1n, 3n]], 3n), ONE, rootsValue([[1n, 3n]], 1n),
  rootsValue([[2n, 1n], [1n, 3n]], 1n),
];

/** The part of π that a stored number agrees with in all 15 digits, or null. */
function partOfPiNear(dec) {
  if (!same(roundDigits(dec, 15), dec)) return null;
  const part = exactly(() => nearestRatio(over(dec, f.PI), 13));
  if (!part || part.n === 0n) return null;
  const agrees = (pi) => same(stored(times(ratioDecimal(part), pi)), dec);
  return agrees(f.PI) || agrees(f.STORED_PI) ? part : null;
}

/** k mod 24 when the angle is k × 15°, else null. */
function fifteens({ dec, exact }, unit) {
  const turn = (k) => Number(((k % 24n) + 24n) % 24n);
  const multiple = (scale, d, of = exact) => {
    const k = exactly(() => mulRatios(of, { n: scale, d }));
    return k?.d === 1n ? turn(k.n) : null;
  };
  if (unit === "RAD") {
    if (dec.m === 0n) return 0;
    const part = exact?.pi ? exact : partOfPiNear(dec);
    return part ? multiple(12n, 1n, part) : null;
  }
  const k = isRatio(exact) ? multiple(unit === "DEG" ? 1n : 3n, unit === "DEG" ? 15n : 50n) : null;
  if (k !== null) return k;
  const [n, step, parts] = [toInteger(dec), ...(unit === "DEG" ? [15n, 1n] : [50n, 3n])];
  return n !== null && n % step === 0n ? turn((n / step) * parts) : null;
}

const ANGLE_LIMIT = { DEG: whole(9000000000n), RAD: decimal(1570796327n, -1), GRA: whole(10000000000n) };
function checkAngle(x, unit) {
  if (!less(absolute(x.dec), ANGLE_LIMIT[unit])) throw mathError();
}

const sine = (k) => (k > 12 ? neg(sine(k - 12)) : SINES[k > 6 ? 12 - k : k]);

export function sin(x, unit) {
  checkAngle(x, unit);
  const k = fifteens(x, unit);
  return k === null ? plain(f.sin(x.dec, unit)) : sine(k);
}

export function cos(x, unit) {
  checkAngle(x, unit);
  const k = fifteens(x, unit);
  return k === null ? plain(f.cos(x.dec, unit)) : sine((k + 6) % 24);
}

export function tan(x, unit) {
  checkAngle(x, unit);
  const k = fifteens(x, unit);
  if (k === null) return plain(f.tan(x.dec, unit));
  if (k % 12 === 6) throw mathError();
  return k % 12 < 6 ? TANGENTS[k % 12] : neg(TANGENTS[12 - (k % 12)]);
}

/** Degrees of the values that have a whole number of them. */
const ARCSINES = { "0/1": 0, "1/2": 30, "1√2/2": 45, "1√3/2": 60, "1/1": 90 };
const ARCTANGENTS = { "0/1": 0, "1√3/3": 30, "1/1": 45, "1√3/1": 60 };

function knownDegrees(x, table) {
  const { dec, exact } = abs(x);
  let key;
  if (isRatio(exact)) key = `${exact.n}/${exact.d}`;
  else if (exact?.terms?.length === 1) key = `${exact.terms[0].join("√")}/${exact.d}`;
  else key = Object.keys(table).find((k) => !k.includes("√") && same(dec, fraction(...k.split("/")).dec));
  const degrees = table[key];
  return degrees === undefined ? null : degrees * (x.dec.m < 0n ? -1 : 1);
}

function angle(degrees, unit) {
  if (unit === "DEG") return fraction(degrees);
  return unit === "RAD" ? partOfPi(degrees, 180) : fraction(degrees * 10, 9);
}

function checkSine(x) {
  if (less(whole(1), absolute(x.dec))) throw mathError();
}

export function asin(x, unit) {
  checkSine(x);
  const degrees = knownDegrees(x, ARCSINES);
  return degrees === null ? plain(f.asin(x.dec, unit)) : angle(degrees, unit);
}

export function acos(x, unit) {
  checkSine(x);
  const degrees = knownDegrees(x, ARCSINES);
  return degrees === null ? plain(f.acos(x.dec, unit)) : angle(90 - degrees, unit);
}

export function atan(x, unit) {
  const degrees = knownDegrees(x, ARCTANGENTS);
  return degrees === null ? plain(f.atan(x.dec, unit)) : angle(degrees, unit);
}

/** `100 − 20%` takes 20% of the 100 off. */
export const percentOff = (a, b, sign) => mul(a, add(ONE, sign < 0 ? neg(percent(b)) : percent(b)));
export const percent = (x) => div(x, HUNDRED);

export const ln = (x) => plain(f.ln(x.dec));
export const log = (x) => plain(f.log10(x.dec));
export const logBase = (base, x) => plain(f.logBase(base.dec, x.dec));

/** Arguments of n!, 𝑷, 𝑪, GCD( and LCM(. */
function count(x, limit = 10000000000n) {
  const n = toInteger(x.dec);
  if (n === null || size(n) >= limit) throw mathError();
  return n;
}
function natural(x, limit) {
  const n = count(x, limit);
  if (n < 0n) throw mathError();
  return n;
}

/** Whole numbers of up to 10 digits are exact results, longer ones are decimals. */
const counted = (exact, dec) => (exact < 10000000000n ? fraction(exact) : plain(dec));

export function factorial(x) {
  const n = natural(x, 70n);
  let exact = 1n;
  let dec = whole(1);
  for (let k = 2n; k <= n; k += 1n) {
    exact *= k;
    dec = times(dec, whole(k));
  }
  return n <= 20n ? fraction(exact) : plain(inRange(dec));
}

export function permutations(a, b) {
  const [n, r] = [natural(a), natural(b)];
  if (r > n) throw mathError();
  let exact = 1n;
  let dec = whole(1);
  for (let k = 0n; k < r; k += 1n) {
    dec = inRange(times(dec, whole(n - k)));
    exact *= n - k;
  }
  return counted(exact, dec);
}

export function combinations(a, b) {
  const [n, r] = [natural(a), natural(b)];
  if (r > n) throw mathError();
  const k = r < n - r ? r : n - r;
  let exact = 1n;
  let dec = whole(1);
  for (let i = 1n; i <= k; i += 1n) {
    dec = inRange(over(times(dec, whole(n - k + i)), whole(i)));
    exact = (exact * (n - k + i)) / i;
  }
  return counted(exact, stored(dec));
}

export function greatestDivisor(a, b) {
  return fraction(gcd(size(count(a)), size(count(b))));
}

export function leastMultiple(a, b) {
  const [n, m] = [natural(a), natural(b)];
  if (n === 0n || m === 0n) return ZERO;
  const multiple = (n / gcd(n, m)) * m;
  if (multiple >= 10000000000n) throw mathError();
  return fraction(multiple);
}
