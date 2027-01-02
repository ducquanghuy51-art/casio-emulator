import test from "node:test";
import assert from "node:assert/strict";

import { createBackend as createWasmBackend } from "../../../models/casio-fx580vnx/backends/rust-wasm-v1/index.mjs";
import {
  NOT_SUPPORTED, createBackend as createJsBackend,
} from "../../../models/casio-fx580vnx/backends/js-preview-v1/index.mjs";

const press = (backend, keys) => keys.split(" ").map((key) => backend.pressKey(`KEY_${key}`)).at(-1);
const after = (keys) => press(createJsBackend(), keys);
async function pressWasm(wasm, keys) {
  let frame;
  for (const key of keys.split(" ")) frame = await wasm.pressKey(`KEY_${key}`);
  return frame;
}
async function wasmAfter(keys) {
  const wasm = await createWasmBackend();
  await pressWasm(wasm, keys);
  return wasm;
}

test("js-preview-v1 calculates with the keys it has", () => {
  for (const [keys, expected] of [
    ["5 SHIFT INV EQ", "120"],
    ["5 SHIFT MUL 2 EQ", "20"],
    ["1 EXP 3 EQ", "1000"],
    ["2 POW 1 0 RPAREN PLUS 1 EQ", "1025"],
    ["1 2 3 4 5 6 7 8 9 0 1 2 EQ", "1.23456789×10^11"],
    ["1 FRAC 3 EQ SD", "0.(3)"],
    ["SHIFT MENU 2 2 SIN SHIFT EXP DIV 6 EQ SD", "1/2"],
    // 15 digits are kept on the way (manual, p. 185): nothing is left of 10⁻¹⁵
    ["LN 1 EXP NEG 1 5 PLUS SHIFT EXP MINUS SHIFT EXP EQ", "Math ERROR"],
  ]) {
    assert.equal(after(keys).display, expected, keys);
  }
});

test("js-preview-v1 works the examples of the manual", () => {
  for (const [page, steps] of [
    ["p. 34, 2⅓ + 1½", [["2 SHIFT FRAC 1 SHIFT FRAC 3 PLUS 1 SHIFT FRAC 1 SHIFT FRAC 2 EQ", "23/6"], ["SHIFT SD", "3 5/6"], ["SHIFT SD", "23/6"]]],
    ["p. 40, 1234", [["1 2 3 4 EQ", "1234"], ["ENG", "1.234×10^3"], ["ENG", "1234×10^0"]]],
    ["p. 40, 123", [["1 2 3 EQ", "123"], ["SHIFT ENG", "0.123×10^3"], ["SHIFT ENG", "0.000123×10^6"]]],
    ["p. 47, 3×4÷30", [["3 MUL 4 EQ", "12"], ["DIV 3 0 EQ", "0.4"]]],
    ["p. 48, 123+456, 789−Ans", [["1 2 3 PLUS 4 5 6 EQ", "579"], ["7 8 9 MINUS ANS EQ", "210"]]],
    ["p. 48, Fibonacci", [["1 EQ", "1"], ["1 EQ", "1"], ["ANS PLUS ALPHA ANS EQ", "2"], ["EQ", "3"], ["EQ", "5"]]],
    ["p. 49, 3+5→A", [["3 PLUS 5 STO NEG", "8"], ["AC SHIFT STO NEG", "8"]]],
    ["p. 49, 4×6→x", [["4 MUL 6 STO X", "24"], ["AC ALPHA LPAREN EQ", "24"]]],
    ["p. 50, B and C", [["9 MUL 6 PLUS 3 STO DMS", "57"], ["5 MUL 8 STO INV", "40"], ["ALPHA DMS DIV ALPHA INV SHIFT EQ", "1.425"]]],
    ["p. 51, clear A", [["5 STO NEG", "5"], ["0 STO NEG", "0"], ["ALPHA NEG EQ", "0"]]],
    ["p. 52, M", [["2 3 PLUS 9 MPLUS", "32"], ["5 3 MINUS 6 MPLUS", "47"], ["4 5 MUL 2 SHIFT MPLUS", "90"], ["9 9 DIV 3 MPLUS", "33"], ["SHIFT STO MPLUS", "22"]]],
    ["p. 58, log", [["LOG_BASE 2 SHIFT RPAREN 1 6 RPAREN EQ", "4"], ["SHIFT NEG 1 6 RPAREN EQ", "1.204119983"], ["LN 9 0 RPAREN EQ", "4.49980967"]]],
    ["p. 71, Abs", [["SHIFT LPAREN 2 MINUS 7 RPAREN EQ", "5"]]],
    ["p. 72, Fix 3", [["SHIFT MENU 3 1 3 2 0 0 DIV 7 EQ", "28.571"], ["MUL 1 4 EQ", "400.000"]]],
    ["p. 73, GCD", [["ALPHA MUL 2 8 SHIFT RPAREN 3 5 RPAREN EQ", "7"]]],
    ["p. 72, Rnd(10÷3)×3", [["SHIFT MENU 3 1 3 SHIFT 0 1 0 DIV 3 RPAREN MUL 3 EQ", "9.999"], ["1 0 DIV 3 MUL 3 EQ", "10.000"]]],
  ]) {
    const js = createJsBackend();
    for (const [keys, expected] of steps) assert.equal(press(js, keys).display, expected, `${page}: ${keys}`);
  }
  assert.equal(after("3 PLUS 5 STO NEG").inputLine, "3+5→A");
  assert.ok(after("2 3 PLUS 9 MPLUS").indicators.includes("IND_MEM"));
  assert.ok(!after("5 MPLUS 0 STO MPLUS").indicators.includes("IND_MEM"));
});

test("js-preview-v1 goes back to former calculations", () => {
  const js = createJsBackend();
  press(js, "1 PLUS 1 EQ 2 PLUS 2 EQ 3 PLUS 3 EQ");
  const lines = ["UP", "UP", "UP", "UP", "DOWN", "DOWN", "DOWN"].map((key) => press(js, key)).map((f) => `${f.inputLine}=${f.display}`);
  assert.deepEqual(lines, ["3+3=6", "2+2=4", "1+1=2", "1+1=2", "2+2=4", "3+3=6", "=0"]);
  assert.equal(press(js, "UP UP LEFT DEL 9 EQ").display, "11");
  // ON and another Input/Output erase them (manual, p. 45)
  assert.equal(press(js, "SHIFT MENU 1 3 AC UP").inputLine, "2+9");
  assert.equal(press(js, "SHIFT MENU 1 4 AC UP").inputLine, "");
  assert.equal(press(js, "7 EQ ON UP").inputLine, "");
});

test("js-preview-v1 refuses what it cannot do until AC", () => {
  for (const key of ["OPTN", "CALC", "SHIFT CALC", "INT", "DMS", "SHIFT DMS", "SHIFT X", "SHIFT 7", "SHIFT 8", "SHIFT 9", "SHIFT PLUS", "SHIFT DOT", "SHIFT DEL", "ALPHA DEL", "ALPHA FRAC", "ALPHA INT", "ALPHA CALC"]) {
    const js = createJsBackend();
    press(js, "1 2 PLUS 3");
    assert.equal(press(js, key).display, NOT_SUPPORTED, key);
    // The rest of what is being typed must not give a result of its own
    assert.equal(press(js, "2 RIGHT 8 EQ").display, NOT_SUPPORTED, key);
    assert.equal(press(js, "AC 1 2 PLUS 3 EQ").display, "15", key);
  }
  assert.equal(after("MENU 2").display, NOT_SUPPORTED);
  assert.equal(after("MENU RIGHT EQ").display, NOT_SUPPORTED);
  assert.equal(after("MENU 1").screen, "NormalInput");
  assert.equal(after("SHIFT MENU 1 1").display, NOT_SUPPORTED);
  assert.equal(after("SHIFT MENU 4").display, NOT_SUPPORTED);
  // ▶ leaves the template in MathI: log₂8, √9+7
  assert.equal(after("LOG_BASE 2 RIGHT 8 EQ").display, NOT_SUPPORTED);
  assert.equal(after("SQRT 9 RIGHT PLUS 7 EQ").display, NOT_SUPPORTED);
});

test("js-preview-v1 refuses what the Rust engine does against the manual", () => {
  for (const [why, keys] of [
    // 6 on the screen; the Rust engine calculates Ans+1 again and adds 7
    ["p. 51, M+ on a former result", "5 EQ PLUS 1 EQ UP MPLUS"],
    // 2 on the screen; the Rust engine stores 5
    ["p. 49, STO on a former result", "1 PLUS 1 EQ 5 EQ UP UP STO NEG"],
    // The Rust engine shows A=-123456789
    ["p. 50, ten digits and a sign on the RECALL screen", "NEG 1 2 3 4 5 6 7 8 9 0 STO NEG SHIFT STO"],
  ]) {
    assert.equal(after(keys).display, NOT_SUPPORTED, why);
  }
});

test("js-preview-v1 keeps fractions and roots in the memories", () => {
  for (const [keys, forms] of [
    // Manual, pp. 28, 29 and 32
    ["SHIFT MENU DOWN DOWN 2 1 1 FRAC 7 EQ", ["1/7", "0.(142857)", "0.1428571429", "1/7"]],
    ["SHIFT MENU DOWN DOWN 2 1 1 DIV 7 EQ", ["0.1428571429", "1/7", "0.(142857)", "0.1428571429"]],
    ["SHIFT MENU DOWN DOWN 2 2 1 DIV 5 EQ", ["0.2", "1/5", "0.2"]],
    ["SHIFT MENU DOWN DOWN 2 2 1 MINUS 4 FRAC 5 EQ", ["1/5", "0.2", "1/5"]],
    ["SHIFT MENU DOWN DOWN 2 2 1 FRAC 5 STO NEG AC ALPHA NEG MUL 2 EQ", ["2/5", "0.4"]],
    ["SHIFT MENU DOWN DOWN 2 2 1 DIV 5 STO NEG AC ALPHA NEG MUL 2 EQ", ["0.4", "2/5"]],
    ["SQRT 2 EQ ANS SQR EQ", ["2"]],
  ]) {
    const js = createJsBackend();
    press(js, keys);
    for (const form of forms) {
      assert.equal(js.getFrame().display, form, keys);
      press(js, "SD");
    }
  }
  // Manual, p. 49, without its 2°15'18". In LineO only the fraction would be kept
  const { view } = after(
    "SHIFT MENU 1 4 3 PLUS 5 STO NEG SQRT 2 RPAREN STO DMS SHIFT EXP STO INV DOT 4 2 8 5 7 1 4 2 8 5 7 STO SIN 1 FRAC 3 STO COS "
    + "SQRT 7 RPAREN STO TAN 7 2 1 5 0 0 0 0 0 0 0 STO MPLUS 4 MUL 6 STO LPAREN NEG 3 STO SD SHIFT STO",
  );
  assert.deepEqual(view.vars, {
    A: "8", B: "√(2)", C: "3.14159265", D: "0.42857142", E: "1⌟3", F: "√(7)", x: "24", y: "0", z: "-3", M: "7.215×10^10",
  });
});

test("js-preview-v1 follows the manual on Ans, M+, Rnd and variables", () => {
  for (const [why, keys, line, display] of [
    ["p. 50, 3×C×2", "5 STO INV AC 3 ALPHA INV LPAREN 2 RPAREN EQ", "3\u2062C(2)", "30"],
    ["a number after a variable", "5 STO INV AC 3 ALPHA INV 2 EQ", "3\u2062C2", "Syntax ERROR"],
    ["p. 72, 6÷Rnd(4)", "6 DIV SHIFT 0 4 RPAREN EQ", "6÷Rnd(4)", "1.5"],
    ["p. 73, Rnd on a result", "SHIFT MENU 3 1 3 2 0 0 DIV 7 EQ SHIFT 0 EQ", "Rnd(Ans", "28.571"],
    ["p. 47, RECALL changes Ans", "8 STO NEG 5 EQ SHIFT STO NEG PLUS 1 EQ", "Ans+1", "9"],
    ["p. 51, M+ on a result", "5 EQ PLUS 1 EQ MPLUS AC ALPHA MPLUS EQ", "M", "6"],
  ]) {
    const frame = after(keys);
    assert.deepEqual([frame.inputLine, frame.display], [line, display], why);
  }
});

test("js-preview-v1 has the SETUP lists of the Rust engine", async () => {
  const wasm = await createWasmBackend();
  const js = createJsBackend();
  const pages = ["", " DOWN", " DOWN DOWN", " UP"];
  const lists = ["1", "2", "3", "3 1", "3 2", "3 3", "DOWN 1", "DOWN DOWN 2", "DOWN DOWN 3", "DOWN DOWN 4"].map((keys) => ` ${keys}`);
  for (const keys of [...pages, ...lists]) {
    const [own, expected] = [press(js, `SHIFT MENU${keys}`), await pressWasm(wasm, `SHIFT MENU${keys}`)];
    for (const field of ["screen", "inputLine", "outputLines", "view", "scroll"]) {
      assert.deepEqual(own[field], expected[field], `SHIFT MENU${keys}: ${field}`);
    }
  }
});

test("js-preview-v1 state replays in the Rust engine", async () => {
  const js = createJsBackend();
  press(js, "2 POW 3 RPAREN PLUS 1 OPTN LEFT");
  const wasm = await createWasmBackend();
  await wasm.importState(js.exportState());
  assert.equal((await wasm.getFrame()).inputLine, "2^(3)+1");
  assert.equal((await wasm.pressKey("KEY_EQ")).display, "9");

  // On the refusal itself the line before the key goes over
  press(js, "AC 4 PLUS 5 EQ DMS");
  await wasm.importState(js.exportState());
  assert.equal((await wasm.getFrame()).display, "9");
  const copy = createJsBackend();
  copy.importState(js.exportState());
  assert.equal(copy.getFrame().display, "9");
  // Also out of a list: AC leaves it, another one clears the line
  press(js, "AC 1 2 SHIFT MENU 4 AC 3 EQ");
  await wasm.importState(js.exportState());
  assert.equal((await wasm.getFrame()).inputLine, "3");
});

test("variables, M and Ans go over with the state, both ways", async () => {
  const stores = "7 STO NEG AC 1 DIV 3 STO COS AC 5 MPLUS AC 2 0 EQ AC";
  const uses = "ALPHA NEG MUL 1 0 0 PLUS ALPHA MPLUS PLUS ANS PLUS 3 ALPHA COS EQ"; // 700+5+20+1
  const js = createJsBackend();
  press(js, stores);
  const wasm = await createWasmBackend();
  await wasm.importState(js.exportState());
  assert.equal((await pressWasm(wasm, uses)).display, "726");
  const copy = createJsBackend();
  copy.importState(js.exportState());
  assert.equal(press(copy, uses).display, "726");

  const other = createJsBackend();
  other.importState(await (await wasmAfter(stores)).exportState());
  assert.ok(other.getFrame().indicators.includes("IND_MEM"));
  assert.equal(press(other, uses).display, "726");
  // And back again, with what was added here
  press(other, "STO DMS");
  await wasm.importState(other.exportState());
  assert.equal((await pressWasm(wasm, "AC ALPHA DMS MINUS 2 6 EQ")).display, "700");
});

test("js-preview-v1 takes over from the Rust engine only what it can show the same", async () => {
  for (const [keys, display] of [
    ["2 PLUS 3 MUL 4 EQ", "14"],
    ["5 STO NEG", "5"],
    ["2 SHIFT LN 0 EQ", "2"],
    ["SHIFT MENU 3 1 2 1 DIV 8 EQ", "0.13"],
    // A template in MathI: ▶ leaves the exponent, which LineI does not have
    ["2 POW 3 RIGHT PLUS 1 EQ", NOT_SUPPORTED],
    ["2 POW 3", NOT_SUPPORTED],
    ["MENU 2 2 PLUS 3 EQ", NOT_SUPPORTED],
    ["5 EQ STO", NOT_SUPPORTED],
    // The M of a line with a template is not known here
    ["SQRT 9 MPLUS", NOT_SUPPORTED],
    // Older keys are lost, and may have set a variable
    [`3 STO NEG AC ${"1 ".repeat(520)}AC 2 EQ`, NOT_SUPPORTED],
  ]) {
    const js = createJsBackend();
    js.importState(await (await wasmAfter(keys)).exportState());
    assert.equal(js.getFrame().display, display, keys.slice(0, 40));
    if (display === NOT_SUPPORTED) assert.equal(press(js, "AC").inputLine, "", keys.slice(0, 40));
  }
});

test("js-preview-v1 does not trust values of templates it cannot see", async () => {
  // MathI: √16)+9 is an error and leaves Ans at 0; on one line it is 13
  const js = createJsBackend();
  js.importState(await (await wasmAfter("SQRT 1 6 RPAREN PLUS 9 EQ AC")).exportState());
  assert.equal(press(js, "ANS PLUS 1 EQ").display, NOT_SUPPORTED);
  js.importState(await (await wasmAfter("SQRT 1 6 RPAREN PLUS 9 STO NEG AC 2 STO DMS AC")).exportState());
  assert.equal(press(js, "ALPHA DMS EQ").display, "2");
  assert.equal(press(js, "ALPHA NEG EQ").display, NOT_SUPPORTED);
  // The result on the screen is known: the lines are the same
  js.importState(await (await wasmAfter("SQRT 1 6 EQ")).exportState());
  assert.equal(press(js, "PLUS 1 EQ").display, "5");
  // ◀ goes back into the template there
  js.importState(await (await wasmAfter("SQRT 1 6 EQ")).exportState());
  assert.equal(press(js, "LEFT").display, NOT_SUPPORTED);
});
