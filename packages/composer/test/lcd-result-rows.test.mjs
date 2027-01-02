import test from "node:test";
import assert from "node:assert/strict";

import { createBackend } from "../../../models/casio-fx580vnx/backends/rust-wasm-v1/index.mjs";
import { normalizePixelDisplayFrame } from "../../../casio-fx580vnx-ui-spec/src/lcd-pixel-engine/dom-canvas-adapter.mjs";

test("LineO gives the quotient and the remainder a row each (manual, p. 43)", async () => {
  const backend = await createBackend();
  for (const [dividend, remainder] of [["5", "1"], ["5 DOT 5", "3/2"]]) {
    await backend.resetAll();
    let frame;
    for (const key of `SHIFT MENU 1 3 ${dividend} ALPHA FRAC 2 EQ`.split(" ")) {
      frame = await backend.pressKey(`KEY_${key}`);
    }
    assert.deepEqual(normalizePixelDisplayFrame(frame).linear.results, [
      { label: "", value: "2" },
      { label: "R=", value: remainder },
    ]);
  }
});
