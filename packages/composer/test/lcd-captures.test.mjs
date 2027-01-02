/** Keys typed into the engine give the same dots, annunciators included, as the captures. */
import test from "node:test";
import assert from "node:assert/strict";

import { createBackend } from "../../../models/casio-fx580vnx/backends/rust-wasm-v1/index.mjs";
import {
  REF_ROOT, compareRegion, decodePngRgba, loadLcdAtlas,
} from "../../../casio-fx580vnx-ui-spec/04-verification/scripts/verify-lcd-pixel-diff.mjs";
import { normalizePixelDisplayFrame } from "../../../casio-fx580vnx-ui-spec/src/lcd-pixel-engine/dom-canvas-adapter.mjs";
import { renderDisplayFrameToRgba3x } from "../../../casio-fx580vnx-ui-spec/src/lcd-pixel-engine/index.mjs";

const atlas = loadLcdAtlas();
const CUBIC = "MENU 9 2 3 1 EQ 0 EQ NEG 3 EQ 1 EQ EQ";

for (const [name, keys] of [
  ["35-result-div-remainder-zero", "6 ALPHA FRAC 2 EQ"],
  ["36-poly3-three-roots-x1", CUBIC],
  ["37-poly3-three-roots-x2", `${CUBIC} EQ`],
  ["38-poly3-three-roots-x3", `${CUBIC} EQ EQ`],
  ["39-result-integral-one-third", "INT X SQR RIGHT 0 RIGHT 1 EQ"],
  ["40-linei-block-cursor", "SHIFT MENU 1 3 1*189"],
]) {
  test(name, async () => {
    const backend = await createBackend();
    let frame;
    for (const token of keys.split(" ")) {
      const [key, times = "1"] = token.split("*");
      for (let n = 0; n < Number(times); n += 1) frame = await backend.pressKey(`KEY_${key}`);
    }
    const capture = decodePngRgba(`${REF_ROOT}/calc-results-and-errors/${name}.png`);
    const drawn = renderDisplayFrameToRgba3x(normalizePixelDisplayFrame(frame), atlas, "light-pure-bw", { exactMode: true });
    assert.equal(compareRegion(drawn, capture.rgba, 0, 0, capture.width - 1, capture.height - 1, 1).diffPixels, 0);
  });
}
