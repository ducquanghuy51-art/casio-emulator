import test from "node:test";
import assert from "node:assert/strict";

import { createBackend as createWasmBackend } from "../../../models/casio-fx580vnx/backends/rust-wasm-v1/index.mjs";
import {
  NOT_SUPPORTED, createBackend as createJsBackend,
} from "../../../models/casio-fx580vnx/backends/js-preview-v1/index.mjs";

const press = (backend, keys) => keys.split(" ").map((key) => backend.pressKey(`KEY_${key}`)).at(-1);
const after = (keys) => press(createJsBackend(), keys);
async function wasmAfter(keys) {
  const wasm = await createWasmBackend();
  for (const key of keys.split(" ")) await wasm.pressKey(`KEY_${key}`);
  return wasm;
}

test("js-preview-v1 calculates with the keys it has", () => {
  for (const [keys, expected] of [
    ["5 SHIFT INV EQ", "120"],
    ["5 SHIFT MUL 2 EQ", "20"],
    ["1 EXP 3 EQ", "1000"],
    ["2 POW 1 0 RPAREN PLUS 1 EQ", "1025"],
    ["1 2 3 4 5 6 7 8 9 0 1 2 EQ", "1.23456789×10^11"],
    ["1 DIV 3 EQ SD", "0.(3)"],
    ["SHIFT MENU 2 2 SIN SHIFT EXP DIV 6 EQ", "0.5"],
  ]) {
    assert.equal(after(keys).display, expected, keys);
  }
});

test("js-preview-v1 refuses what it cannot do until AC", () => {
  for (const key of ["LOG_BASE", "MPLUS", "STO", "OPTN", "CALC", "INTEGRAL", "X", "ENG", "DMS", "UP", "ALPHA NEG", "SHIFT 7", "SHIFT FRAC"]) {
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
  // ln(1+10^-15): a double has lost the digits by then
  assert.equal(after("LN 1 EXP NEG 1 5 PLUS SHIFT EXP MINUS SHIFT EXP EQ").display, NOT_SUPPORTED);
});

test("js-preview-v1 state replays in the Rust engine", async () => {
  const js = createJsBackend();
  press(js, "2 POW 3 RPAREN PLUS 1 STO LEFT");
  const wasm = await createWasmBackend();
  await wasm.importState(js.exportState());
  assert.equal((await wasm.getFrame()).inputLine, "2^(3)+1");
  assert.equal((await wasm.pressKey("KEY_EQ")).display, "9");

  // On the refusal itself the line before the key goes over
  press(js, "AC 4 PLUS 5 EQ MPLUS");
  await wasm.importState(js.exportState());
  assert.equal((await wasm.getFrame()).display, "9");
  const copy = createJsBackend();
  copy.importState(js.exportState());
  assert.equal(copy.getFrame().display, "9");
});

test("js-preview-v1 takes over from the Rust engine only what it can show the same", async () => {
  for (const [keys, display] of [
    ["2 PLUS 3 MUL 4 EQ", "14"],
    // A template in MathI: ▶ leaves the exponent, which LineI does not have
    ["2 POW 3 RIGHT PLUS 1 EQ", NOT_SUPPORTED],
    ["5 STO NEG", NOT_SUPPORTED],
    ["MENU 2 2 PLUS 3 EQ", NOT_SUPPORTED],
  ]) {
    const js = createJsBackend();
    js.importState(await (await wasmAfter(keys)).exportState());
    assert.equal(js.getFrame().display, display, keys);
    if (display === NOT_SUPPORTED) assert.equal(press(js, "AC").inputLine, "", keys);
  }
});
