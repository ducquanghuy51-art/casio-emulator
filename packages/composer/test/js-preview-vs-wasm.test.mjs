/**
 * The fallback engine may refuse a calculation, never get it wrong: random keys go to it and to the
 * Rust engine in LineI/LineO, and both must show the same thing unless the fallback refuses.
 */
import test from "node:test";
import assert from "node:assert/strict";

import { createBackend as createWasmBackend } from "../../../models/casio-fx580vnx/backends/rust-wasm-v1/index.mjs";
import {
  NOT_SUPPORTED, createBackend as createJsBackend,
} from "../../../models/casio-fx580vnx/backends/js-preview-v1/index.mjs";

const ROUNDS = Number(process.env.JS_PREVIEW_ROUNDS ?? 4000);
const LINE_INPUT = "SHIFT MENU 1 3";

/** Any key may follow any other: mostly errors, and the editing keys. */
const KEYS = [
  ..."0123456789".split("").flatMap((digit) => [digit, digit]),
  "DOT", "PLUS", "PLUS", "MINUS", "MINUS", "MUL", "MUL", "DIV", "DIV", "FRAC", "FRAC", "NEG", "NEG",
  "LPAREN", "RPAREN", "RPAREN", "RPAREN", "SQRT", "SQR", "POW", "INV", "LN", "SIN", "COS", "TAN", "EXP", "ANS",
  "SHIFT SQRT", "SHIFT SQR", "SHIFT LOG_BASE", "SHIFT LN", "SHIFT NEG", "SHIFT INV", "SHIFT SIN", "SHIFT COS",
  "SHIFT TAN", "SHIFT LPAREN", "SHIFT MUL", "SHIFT DIV", "SHIFT EXP", "SHIFT ANS", "ALPHA EXP",
  "LEFT", "RIGHT", "DEL",
];

const FUNCTIONS = [
  "SQRT", "LN", "SIN", "COS", "TAN", "LPAREN", "SHIFT SQRT", "SHIFT LOG_BASE", "SHIFT LN", "SHIFT NEG",
  "SHIFT SIN", "SHIFT COS", "SHIFT TAN", "SHIFT LPAREN",
];
const OPERATORS = ["PLUS", "MINUS", "MUL", "DIV", "FRAC", "PLUS", "MINUS", "MUL", "DIV", "SHIFT MUL", "SHIFT DIV"];
const POSTFIX = ["SQR", "INV", "SHIFT SQR", "SHIFT INV", "SHIFT ANS"];

/** Keys of an expression without a Syntax ERROR. */
function expression(pick, depth) {
  const one = (list) => list[pick(list.length)];
  const number = () => {
    const keys = Array.from({ length: 1 + pick(3) }, () => String(pick(10)));
    if (!pick(4)) keys.push("DOT", String(pick(10)));
    if (!pick(12)) keys.push("EXP", ...(pick(2) ? ["NEG"] : []), String(pick(10)));
    return keys;
  };
  const operand = () => {
    const kind = pick(depth > 0 ? 10 : 6);
    if (kind < 4) return number();
    if (kind === 4) return [one(["SHIFT EXP", "ALPHA EXP", "ANS"])];
    if (kind === 5) return ["NEG", ...number()];
    return [one(FUNCTIONS), ...expression(pick, depth - 1), "RPAREN"];
  };
  const keys = operand();
  for (let n = pick(3); n > 0; n -= 1) {
    if (!pick(4)) keys.push(one(POSTFIX));
    if (!pick(6)) keys.push("POW", ...expression(pick, 0), "RPAREN");
    // A factor without × before it must not start with a digit
    if (!pick(6)) keys.push(one(FUNCTIONS), ...expression(pick, 0), "RPAREN");
    else keys.push(one(OPERATORS), ...operand());
  }
  return keys;
}

function random(seed) {
  return (below) => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return Math.floor((seed / 2 ** 32) * below);
  };
}

/** Results are compared as numbers when the two engines write them in different forms. */
function valueOf(text) {
  const plain = String(text).replace(/\((\d+)\)$/, (_, period) => period.repeat(16));
  const match = plain.match(/^(-?[\d.]+)(?:\/(\d+)|×10\^(-?\d+))?$/);
  return match ? (Number(match[1]) / Number(match[2] ?? 1)) * 10 ** Number(match[3] ?? 0) : NaN;
}

const errorOf = (frame) => frame.error?.code ?? frame.outputLines[0];

function difference(js, wasm) {
  if (js.screen !== wasm.screen) return "screen";
  if (js.inputLine !== wasm.inputLine) return "inputLine";
  if (js.screen === "ErrorScreen") return errorOf(js) === errorOf(wasm) ? null : "error";
  if (js.showingResult !== wasm.showingResult) return "showingResult";
  if (js.cursorIndex !== wasm.cursorIndex) return "cursorIndex";
  if (!js.showingResult || js.display === wasm.display) return null;
  const [a, b] = [valueOf(js.display), valueOf(wasm.display)];
  const sameForm = /[/(]/.test(js.display) === /[/(]/.test(wasm.display);
  return !sameForm && Math.abs(a - b) <= 6e-10 * Math.abs(b) ? null : "display";
}

test(`js-preview-v1 agrees with the Rust engine on ${ROUNDS} random key sequences or refuses`, async () => {
  const js = createJsBackend();
  const wasm = await createWasmBackend();
  const pick = random(Number(process.env.JS_PREVIEW_SEED ?? 580));
  const press = async (keys) => {
    let frames;
    for (const key of keys.split(" ")) frames = [js.pressKey(`KEY_${key}`), await wasm.pressKey(`KEY_${key}`)];
    return frames;
  };
  const count = { results: 0, errors: 0, refused: 0 };
  const wrong = [];

  for (let round = 0; round < ROUNDS; round += 1) {
    js.resetAll();
    await wasm.resetAll();
    await press(LINE_INPUT);
    const sequence = [["", "SHIFT MENU 2 2", "SHIFT MENU 2 3"][Math.max(0, pick(5) - 2)]].filter(Boolean);
    for (let part = 1 + pick(2); part > 0; part -= 1) {
      if (round % 4) sequence.push(...expression(pick, 2));
      else for (let n = 1 + pick(9); n > 0; n -= 1) sequence.push(KEYS[pick(KEYS.length)]);
      sequence.push(pick(8) ? "EQ" : "SHIFT EQ");
      if (!pick(3)) sequence.push("SD");
    }
    for (const [i, keys] of sequence.entries()) {
      const [a, b] = await press(keys);
      if (a.error?.code === NOT_SUPPORTED) {
        count.refused += 1;
        break;
      }
      const field = difference(a, b);
      if (field) {
        const show = (f) => `${f.inputLine} → ${f.screen === "ErrorScreen" ? errorOf(f) : f.display}`;
        wrong.push(`${sequence.slice(0, i + 1).join(" ")}\n    ${field}: ${show(a)}  |  Rust: ${show(b)}`);
        break;
      }
      if (a.screen === "ErrorScreen") {
        count.errors += 1;
        break;
      }
      if (a.showingResult) count.results += 1;
    }
  }
  await wasm.dispose();
  assert.equal(wrong.length, 0, `${wrong.length} wrong, such as:\n${wrong.slice(0, Number(process.env.SHOW ?? 12)).join("\n")}`);
  assert.ok(count.results > ROUNDS / 5, `too few results compared: ${JSON.stringify(count)}`);
  console.log(JSON.stringify(count));
});
