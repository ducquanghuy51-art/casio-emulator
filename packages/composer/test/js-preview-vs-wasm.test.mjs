/**
 * The fallback engine may refuse a calculation, never get it wrong: random keys go to it and to the
 * Rust engine in LineI/LineO, and both must show the same thing unless the fallback refuses.
 */
import test from "node:test";
import assert from "node:assert/strict";
import { isDeepStrictEqual } from "node:util";

import { createBackend as createWasmBackend } from "../../../models/casio-fx580vnx/backends/rust-wasm-v1/index.mjs";
import {
  NOT_SUPPORTED, createBackend as createJsBackend,
} from "../../../models/casio-fx580vnx/backends/js-preview-v1/index.mjs";

const ROUNDS = Number(process.env.JS_PREVIEW_ROUNDS ?? 2000);
const LINE_INPUT = "SHIFT MENU 1 3";

const VARIABLES = ["NEG", "DMS", "INV", "SIN", "COS", "TAN", "LPAREN", "RPAREN", "SD", "MPLUS"];
const FUNCTIONS = [
  "SQRT", "LN", "SIN", "COS", "TAN", "LPAREN", "LOG_BASE", "SHIFT SQRT", "SHIFT LOG_BASE", "SHIFT LN", "SHIFT NEG",
  "SHIFT SIN", "SHIFT COS", "SHIFT TAN", "SHIFT LPAREN", "SHIFT 0", "ALPHA PLUS", "ALPHA MINUS",
];
const TWO_ARGUMENTS = ["LOG_BASE", "ALPHA MUL", "ALPHA DIV"];
const OPERATORS = [...Array(5).fill(["PLUS", "MINUS", "MUL", "DIV"]).flat(), "FRAC", "FRAC", "FRAC", "SHIFT MUL", "SHIFT DIV"];
const POSTFIX = ["SQR", "INV", "SHIFT SQR", "SHIFT ANS", "SQR", "INV", "SHIFT SQR", "SHIFT ANS", "SHIFT INV"];
/** What leaves something waiting on the stacks (manual, p. 184). */
const WAITING = ["1 PLUS LPAREN", "2 MUL LPAREN", "1 PLUS 2 MUL LPAREN", "SIN", "LPAREN", "NEG", "2 POW", "SHIFT LN", "3 MINUS", "4 FRAC LPAREN"];
const NAMES = ["SHIFT EXP", "ALPHA EXP", "ANS", "ANS", "ALPHA ANS", "X", ...VARIABLES.map((key) => `ALPHA ${key}`)];
const ON_A_RESULT = [
  "SD", "SD", "SD SD", "SHIFT SD", "SHIFT SD SHIFT SD", "ENG", "ENG ENG", "SHIFT ENG", "ENG SD", "MPLUS", "SHIFT MPLUS",
  "EQ", "SHIFT EQ", "UP", "UP UP", "UP UP DOWN", "UP DOWN", "RIGHT", "RIGHT RIGHT LEFT", "LEFT DEL", "DEL",
  "SHIFT LEFT", "SHIFT RIGHT", "STO", "SHIFT STO",
];

/** Any key may follow any other: mostly errors, and the editing keys. */
const KEYS = [
  ..."0123456789".split("").flatMap((digit) => [digit, digit, digit]),
  "DOT", "PLUS", "PLUS", "MINUS", "MINUS", "MUL", "MUL", "DIV", "DIV", "FRAC", "FRAC", "NEG", "NEG", "EXP",
  "RPAREN", "RPAREN", "RPAREN", "POW", "SHIFT POW", "SHIFT FRAC", "SHIFT RPAREN", "LEFT", "RIGHT", "DEL",
  ...FUNCTIONS, ...TWO_ARGUMENTS, ...POSTFIX, ...NAMES, ...ON_A_RESULT,
];

const SETTINGS = [
  "2 2", "2 2", "2 3", "1 4", "1 3", "3 1 0", "3 1 2", "3 1 9", "3 2 0", "3 2 1", "3 2 4", "3 3 1", "3 3 2",
  "DOWN 1 1", "DOWN 1 1", "DOWN 1 2", "DOWN DOWN 2 2", "DOWN DOWN 2 1", "UP UP 3 2", "DOWN DOWN 4 1", "3 1 LEFT LEFT 2 2", "3 AC",
].map((keys) => `SHIFT MENU ${keys}`);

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
    const kind = pick(depth > 0 ? 11 : 7);
    if (kind < 3) return number();
    if (kind === 3) return [one(NAMES)];
    if (kind === 4) return ["NEG", ...number()];
    if (kind === 5) return [String(pick(20)), "SHIFT FRAC", String(pick(20)), "SHIFT FRAC", String(pick(20))].flatMap((key) => (/^\d+$/.test(key) ? [...key] : [key]));
    if (kind === 6) {
      const small = () => String(pick(13)).split("");
      return [
        [...number(), "SHIFT POW", ...number(), "RPAREN"], [...small(), "SHIFT INV"], [...small(), one(["SHIFT MUL", "SHIFT DIV"]), String(pick(6))],
      ][pick(3)];
    }
    if (kind === 7) return [one(TWO_ARGUMENTS), ...expression(pick, depth - 1), "SHIFT RPAREN", ...expression(pick, depth - 1), "RPAREN"];
    return [one(FUNCTIONS), ...expression(pick, depth - 1), "RPAREN"];
  };
  const keys = operand();
  for (let n = pick(3); n > 0; n -= 1) {
    if (!pick(4)) keys.push(one(POSTFIX));
    if (!pick(6)) keys.push("POW", ...expression(pick, 0), "RPAREN");
    // A factor without × before it must not start with a digit
    if (!pick(6)) keys.push(...(pick(2) ? [one(FUNCTIONS), ...expression(pick, 0), "RPAREN"] : [one(NAMES)]));
    else keys.push(one(OPERATORS), ...operand());
  }
  return keys;
}

/** Settings, then a few calculations with what may come after each. */
function session(pick, anyKeys) {
  const one = (list) => list[pick(list.length)];
  const variable = () => one(VARIABLES);
  const keys = [];
  for (let n = Math.max(0, pick(5) - 2); n > 0; n -= 1) keys.push(one(SETTINGS));
  for (let n = pick(4); n > 0; n -= 1) keys.push(...String(1 + pick(40)), ...(pick(2) ? ["DIV", String(2 + pick(8))] : []), `STO ${variable()}`, "AC");
  for (let part = 1 + pick(4); part > 0; part -= 1) {
    if (anyKeys) for (let n = 1 + pick(9); n > 0; n -= 1) keys.push(one(KEYS));
    else if (!pick(25)) keys.push(...Array.from({ length: pick(9) + pick(9) + pick(9) }, () => one(pick(4) ? [WAITING[0], WAITING[3]] : WAITING)), "1");
    else keys.push(...expression(pick, pick(3)));
    const end = pick(12);
    if (end < 6) keys.push("EQ");
    else if (end === 6) keys.push("SHIFT EQ");
    else if (end < 9) keys.push(`STO ${variable()}`);
    else if (end < 11) keys.push(pick(3) ? "MPLUS" : "SHIFT MPLUS");
    for (let n = Math.max(0, pick(5) - 2); n > 0; n -= 1) keys.push(one(ON_A_RESULT));
    if (!pick(8)) keys.push(`STO ${variable()}`);
    if (!pick(20)) keys.push(`SHIFT STO ${variable()}`);
    if (!pick(20)) keys.push(one(["MENU 1", "ON", "SHIFT AC", "MENU AC", "SHIFT STO AC", "MENU RIGHT LEFT EQ", one(SETTINGS)]));
    if (pick(3)) keys.push("AC");
    // After a result these go on from it
    else if (pick(2)) keys.push(one(["PLUS", "MINUS", "MUL", "DIV", "FRAC", "POW", "SQR DIV"]));
  }
  return keys;
}

function random(seed) {
  return (below) => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return Math.floor((seed / 2 ** 32) * below);
  };
}

const errorOf = (frame) => frame.error?.code ?? frame.outputLines[0];

/** First part of the screen that differs. */
function difference(js, wasm, erased) {
  const show = (frame) => ({
    screen: frame.screen,
    inputLine: frame.inputLine,
    cursorIndex: frame.cursorIndex,
    error: frame.screen === "ErrorScreen" ? errorOf(frame) : null,
    showingResult: frame.showingResult,
    display: frame.showingResult && frame.screen === "NormalInput" ? frame.display : null,
    lineNearlyFull: frame.screen === "NormalInput" ? frame.lineNearlyFull : null,
    resultScroll: frame.showingResult && frame.screen === "NormalInput" ? frame.resultScroll : null,
    view: ["NormalInput", "ErrorScreen"].includes(frame.screen) ? null : frame.view,
    outputLines: frame.screen.startsWith("Setup") || frame.screen === "RecallScreen" ? frame.outputLines : null,
    scroll: erased || !frame.scroll ? null : frame.scroll,
    // ON erases the former calculations by the manual (p. 45), not in the Rust engine
    indicators: frame.indicators.filter((name) => !(erased && name === "IND_SCROLL_V")).sort(),
  });
  const [a, b] = [show(js), show(wasm)];
  return Object.keys(a).find((field) => !isDeepStrictEqual(a[field], b[field])) ?? null;
}

test(`js-preview-v1 agrees with the Rust engine on ${ROUNDS} random key sequences or refuses`, async () => {
  const js = createJsBackend();
  const wasm = await createWasmBackend();
  const pick = random(Number(process.env.JS_PREVIEW_SEED ?? 580));
  const press = async (keys) => {
    let frames;
    for (const key of keys.split(" ")) {
      frames = [js.pressKey(`KEY_${key}`), await wasm.pressKey(`KEY_${key}`)];
      if (frames[0].error?.code === NOT_SUPPORTED) break;
    }
    return frames;
  };
  const count = { results: 0, errors: 0, refused: 0 };
  const wrong = [];

  for (let round = 0; round < ROUNDS; round += 1) {
    js.resetAll();
    await wasm.resetAll();
    await press(LINE_INPUT);
    const keys = session(pick, round % 4 === 0);
    const erasing = keys.findIndex((key) => key === "ON" || key.startsWith("SHIFT MENU 1"));
    for (const [i, key] of keys.entries()) {
      const [a, b] = await press(key);
      if (a.error?.code === NOT_SUPPORTED) {
        count.refused += 1;
        break;
      }
      const field = difference(a, b, erasing >= 0 && erasing <= i);
      if (field) {
        const show = (f) => `${f.inputLine} → ${f.screen === "ErrorScreen" ? errorOf(f) : f.display} ${JSON.stringify(f[field])}`;
        wrong.push(`${keys.slice(0, i + 1).join(" ")}\n    ${field}: ${show(a)}  |  Rust: ${show(b)}`);
        break;
      }
      if (a.screen === "ErrorScreen") {
        count.errors += 1;
        await press(pick(2) ? "AC" : "LEFT");
      } else if (a.showingResult) count.results += 1;
    }
  }
  await wasm.dispose();
  assert.equal(wrong.length, 0, `${wrong.length} wrong, such as:\n${wrong.slice(0, Number(process.env.SHOW ?? 12)).join("\n")}`);
  assert.ok(count.results > 2 * ROUNDS, `too few results compared: ${JSON.stringify(count)}`);
  assert.ok(count.refused < ROUNDS / 4, `too much refused: ${JSON.stringify(count)}`);
  console.log(JSON.stringify(count));
});

test("js-preview-v1 has the limits of the Rust engine", async () => {
  const js = createJsBackend();
  const wasm = await createWasmBackend();
  const times = (n, keys) => Array(n).fill(keys).join(" ");
  for (const keys of [
    `${times(24, "LPAREN")} 1 EQ`, `${times(25, "LPAREN")} 1 EQ LEFT`, `${times(25, "NEG")} 1 EQ`, `${times(130, "NEG")} 1 EQ`,
    `${times(10, "1 PLUS LPAREN")} 1 EQ LEFT`, `${times(188, "1")}`, `${times(189, "1")}`, `${times(199, "1")} 2 DEL DEL 3 RIGHT LEFT`,
    `${times(99, "1 PLUS")} 1 EQ`, `${times(99, "1 PLUS")} 1 STO NEG`, `1 ${times(198, "SQR")} EQ`, `1 2 LEFT LEFT LEFT 3 RIGHT 4`,
  ]) {
    js.resetAll();
    await wasm.resetAll();
    for (const key of LINE_INPUT.split(" ")) await wasm.pressKey(`KEY_${key}`);
    for (const key of keys.split(" ")) {
      const frames = [js.pressKey(`KEY_${key}`), await wasm.pressKey(`KEY_${key}`)];
      assert.equal(difference(...frames), null, `${keys.slice(0, 60)}: ${frames.map((f) => f.display).join(" | ")}`);
    }
  }
  await wasm.dispose();
});
