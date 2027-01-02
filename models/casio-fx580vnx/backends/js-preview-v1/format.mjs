/** How a result is written in `LineO` and `DecimalO`, as crates/casio-core/src/formatter/output.rs does. */

import { plainText, roundDigits, roundPlaces, size, stored, topPower } from "./decimal.mjs";
import { isFraction, isRatio } from "./values.mjs";

const SHOWN_DIGITS = 10;
/** `Norm 1` and `Norm 2` write smaller numbers as `×10ⁿ`. */
const SMALLEST_PLAIN = { 1: -2, 2: -9 };
const LARGEST_DENOMINATOR = 10000n;
const LONGEST_PERIOD_SEARCH = 64;

const mark = (setup) => (setup.comma ? "," : ".");

function grouped(digits, setup) {
  return setup.separator ? digits.replace(/\B(?=(\d{3})+$)/g, setup.comma ? "." : ",") : digits;
}

/** A plain number with the decimal mark and the digit separator of SETUP. */
function punctuated(text, setup) {
  const [, sign, units, , fraction] = text.match(/^(-?)(\d+)(\.(\d+))?$/);
  return sign + grouped(units, setup) + (fraction ? mark(setup) + fraction : "");
}

function scientific(x, digits, setup, { trim }) {
  if (x.m === 0n) return `${digits > 1 ? `0${mark(setup)}${"0".repeat(digits - 1)}` : "0"}×10^0`;
  const rounded = roundDigits(x, digits);
  let text = size(rounded.m).toString().slice(0, digits);
  if (trim) text = text.replace(/0+$/, "");
  const fraction = text.slice(1);
  return `${x.m < 0n ? "-" : ""}${text[0]}${fraction ? mark(setup) + fraction : ""}×10^${topPower(rounded)}`;
}

function fixed(x, places, setup) {
  const rounded = roundPlaces(x, places);
  if (rounded.m !== 0n && topPower(rounded) >= SHOWN_DIGITS) {
    return scientific(rounded, SHOWN_DIGITS, setup, { trim: false });
  }
  const [units, fraction = ""] = plainText(rounded, SHOWN_DIGITS).split(".");
  const text = places ? `${units}.${fraction.slice(0, places).padEnd(places, "0")}` : units;
  return punctuated(text, setup);
}

/** The result as a decimal in the chosen Number Format. */
export function decimalText(dec, setup) {
  const x = stored(dec);
  const { kind, digits } = setup.number;
  if (kind === "Fix") return fixed(x, digits, setup);
  if (kind === "Sci") return scientific(x, digits || SHOWN_DIGITS, setup, { trim: false });
  const rounded = roundDigits(x, SHOWN_DIGITS);
  const power = topPower(rounded);
  if (x.m !== 0n && (power < SMALLEST_PLAIN[digits] || power >= SHOWN_DIGITS)) {
    return scientific(rounded, SHOWN_DIGITS, setup, { trim: true });
  }
  return punctuated(plainText(rounded, SHOWN_DIGITS), setup);
}

/** A fraction of at most 10 characters, as `a b/c` or `d/c`; null when it is longer. */
function fractionText({ n, d }, mixed) {
  const top = size(n);
  let text = `${top}`;
  if (d !== 1n) text = mixed && top >= d ? `${top / d} ${top % d}/${d}` : `${top}/${d}`;
  return text.length <= SHOWN_DIGITS ? (n < 0n ? "-" : "") + text : null;
}

/** `0.1(6)`, or null for a decimal that ends or whose period is too long. */
function recurringText({ n, d }, setup) {
  let rest = d;
  for (const p of [2n, 5n]) while (rest % p === 0n) rest /= p;
  if (rest === 1n || d > LARGEST_DENOMINATOR) return null;
  const seen = new Map();
  let digits = "";
  for (let left = size(n) % d; digits.length < LONGEST_PERIOD_SEARCH; left = (left * 10n) % d) {
    if (seen.has(left)) {
      const start = seen.get(left);
      return `${n < 0n ? "-" : ""}${size(n) / d}${mark(setup)}${digits.slice(0, start)}(${digits.slice(start)})`;
    }
    seen.set(left, digits.length);
    digits += (left * 10n) / d;
  }
  return null;
}

/** The first form of a result: a fraction where there is one. */
export function resultText({ dec, exact }, setup) {
  const shown = stored(dec);
  if (setup.output === "LineO" && setup.number.kind === "Norm" && isRatio(exact)) {
    const text = fractionText(exact, setup.mixed);
    if (text) return exact.d === 1n ? punctuated(text, setup) : text;
  }
  return decimalText(shown, setup);
}

/** The forms S⇔D goes through. */
export function resultForms(value, setup) {
  const forms = [resultText(value, setup)];
  const recurring = setup.recurring && isRatio(value.exact) ? recurringText(value.exact, setup) : null;
  for (const form of [recurring, decimalText(value.dec, setup)]) {
    if (form && !forms.includes(form)) forms.push(form);
  }
  return forms;
}

const RECALL_WIDTH = 10;

/** `(√6+2√3)/2` on one line: `(√(6)+2√(3))⌟2`. The larger root comes first unless it is the only negative one. */
function rootsText({ terms, d }) {
  let [first, second] = terms;
  const swap = second && first[1] > 1n && (first[0] < 0n ? second[0] > 0n : second[1] > first[1]);
  if (swap) [first, second] = [second, first];
  const text = [first, ...(second ? [second] : [])].map(([c, r], i) => {
    const sign = c < 0n ? "-" : i > 0 ? "+" : "";
    return sign + (r > 1n ? `${size(c) === 1n ? "" : size(c)}√(${r})` : size(c));
  }).join("");
  return d === 1n ? text : `${second ? `(${text})` : text}⌟${d}`;
}

/**
 * A variable on the RECALL screen: always in Norm 1 (manual, p. 50), cut off after 10 characters. Null
 * when that cuts off a digit before the decimal mark: -1234567890 is not -123456789.
 */
export function recallText({ dec, exact }, setup) {
  const linear = exact?.terms ? rootsText(exact) : isFraction(exact) ? `${exact.n}⌟${exact.d}` : null;
  if (linear && linear.replace(/^-/, "").length <= RECALL_WIDTH) return linear;
  const text = decimalText(dec, { ...setup, number: { kind: "Norm", digits: 1 }, separator: false });
  const [number, power] = text.split("×10^");
  // `×10` takes two of the characters, the sign none
  const room = RECALL_WIDTH - (power === undefined ? 0 : power.length + 2) + (number.startsWith("-") ? 1 : 0);
  return number.slice(0, room).replace(/[.,]$/, "") + (power === undefined ? "" : `×10^${power}`);
}

/** SHIFT S⇔D: the other way to write a fraction, null when there is none or it is too long. */
export const otherFraction = ({ exact }, mixed) => (isRatio(exact) ? fractionText(exact, mixed) : null);

/** The value as a number × 10^power. */
export function shiftedText(dec, power, setup) {
  const rounded = roundDigits(dec, SHOWN_DIGITS);
  const number = plainText({ m: rounded.m, e: rounded.e - power }, SHOWN_DIGITS);
  return `${setup.comma ? number.replace(".", ",") : number}×10^${power}`;
}

/** Power of ten ENG starts from: the multiple of 3 that leaves 1 to 3 digits before the point. */
export const engineeringPower = (dec) => Math.floor(topPower(dec) / 3) * 3;

const LCD_WIDTH = 192;
const CELL_WIDTH = 11;
const POWER_OF_TEN_WIDTH = 24;
const EXPONENT_CELL_WIDTH = 9;
const SCROLL_STEP = 8;

/** Most steps ◀ and ▶ move a result that is wider than the LCD, 0 when it fits. */
export function scrollSteps(text) {
  if (text.includes("/")) return 0;
  const [number, exponent] = text.split("×10^");
  let width = number.length * CELL_WIDTH;
  if (exponent !== undefined) width += POWER_OF_TEN_WIDTH + exponent.length * EXPONENT_CELL_WIDTH;
  return Math.ceil(Math.max(0, width - LCD_WIDTH) / SCROLL_STEP);
}
