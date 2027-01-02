import test from "node:test";
import assert from "node:assert/strict";

import { assertBackendContract, validateDisplayFrame } from "../../contracts/src/index.mjs";
import { createBackend as createWasmBackend } from "../../../models/casio-fx580vnx/backends/rust-wasm-v1/index.mjs";
import { createBackend as createJsBackend } from "../../../models/casio-fx580vnx/backends/js-preview-v1/index.mjs";

test("casio-fx580vnx/backend/js-preview-v1 evaluates expressions, S<=>D, ErrorScreen, and state export/import", () => {
  const b = createJsBackend();
  assertBackendContract(b, "js-preview-v1");

  // 2 + 3 * 4 = 14
  for (const k of ["KEY_2", "KEY_PLUS", "KEY_3", "KEY_MUL", "KEY_4", "KEY_EQ"]) {
    const f = b.pressKey(k);
    assert.equal(validateDisplayFrame(f).ok, true);
  }
  assert.equal(b.getFrame().display, "14");

  // LineO without a typed fraction (manual, p. 32): sin(30) = 0.5 -> S<=>D -> 1/2
  b.pressKey("KEY_AC");
  for (const k of ["KEY_SIN", "KEY_3", "KEY_0", "KEY_RPAREN", "KEY_EQ"]) {
    b.pressKey(k);
  }
  assert.equal(b.getFrame().display, "0.5");
  b.pressKey("KEY_SD");
  assert.equal(b.getFrame().display, "1/2");

  // 1 / 0 -> ErrorScreen (Math ERROR)
  b.pressKey("KEY_AC");
  for (const k of ["KEY_1", "KEY_DIV", "KEY_0", "KEY_EQ"]) {
    b.pressKey(k);
  }
  assert.equal(b.getFrame().screen, "ErrorScreen");
  assert.equal(b.getFrame().errorCode, "Math ERROR");

  b.dispose();
});

test("casio-fx580vnx/backend/rust-wasm-v1 runs real casio_wasm.wasm and hot-swaps state with js-preview-v1", async () => {
  const wasmB = await createWasmBackend();
  assertBackendContract(wasmB, "rust-wasm-v1");

  for (const k of ["KEY_2", "KEY_PLUS", "KEY_3", "KEY_MUL", "KEY_4", "KEY_EQ"]) {
    const f = await wasmB.pressKey(k);
    assert.equal(validateDisplayFrame(f).ok, true);
  }
  const wasmFrame = await wasmB.getFrame();
  assert.equal(wasmFrame.display, "14");

  // Export live state from Rust WASM backend -> import into JS Preview backend
  const snap = await wasmB.exportState();
  const jsB = createJsBackend();
  jsB.importState(snap);
  assert.equal(jsB.getFrame().display, "14");

  // Continue in JS backend: + 6 = 20 -> export back into Rust WASM backend
  jsB.pressKey("KEY_PLUS");
  jsB.pressKey("KEY_6");
  jsB.pressKey("KEY_EQ");
  assert.equal(jsB.getFrame().display, "20");

  const snap2 = jsB.exportState();
  await wasmB.importState(snap2);
  assert.equal((await wasmB.getFrame()).display, "20");

  await wasmB.dispose();
  jsB.dispose();
});
