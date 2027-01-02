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
  ["calc-results-and-errors/35-result-div-remainder-zero", "6 ALPHA FRAC 2 EQ"],
  ["calc-results-and-errors/36-poly3-three-roots-x1", CUBIC],
  ["calc-results-and-errors/37-poly3-three-roots-x2", `${CUBIC} EQ`],
  ["calc-results-and-errors/38-poly3-three-roots-x3", `${CUBIC} EQ EQ`],
  ["calc-results-and-errors/39-result-integral-one-third", "INT X SQR RIGHT 0 RIGHT 1 EQ"],
  ["calc-results-and-errors/40-linei-block-cursor", "SHIFT MENU 1 3 1*189"],
  ["calc-results-and-errors/41-result-integral-sqrt", "INT SQRT X RIGHT*2 0 RIGHT 1 EQ"],
  ["calc-results-and-errors/42-result-integral-fraction", "INT 1 FRAC X RIGHT*2 1 RIGHT 2 EQ"],
  ["calc-results-and-errors/43-result-integral-quarter-pi", "SHIFT MENU 2 2 INT 1 FRAC 1 PLUS X SQR RIGHT*2 0 RIGHT 1 EQ"],
  ["calc-results-and-errors/44-complex-e-digits", "MENU 2 ALPHA EXP MINUS 2 DOT 7 1 8 2 8 1 8 EQ"],
  ["calc-results-and-errors/45-calculate-e-digits", "ALPHA EXP MINUS 2 DOT 7 1 8 2 8 1 8 EQ"],
  ["calc-results-and-errors/46-result-remainder-decimal", "5 DOT 5 ALPHA FRAC 2 EQ"],
  ["calc-results-and-errors/47-result-remainder-ten-digits", "9*10 ALPHA FRAC 7 EQ"],
  ["calc-results-and-errors/48-result-remainder-eleven-digits", "1 0*10 ALPHA FRAC 7 EQ"],
  ["calc-results-and-errors/49-recall-after-remainder", "5 ALPHA FRAC 2 EQ AC NEG 5 ALPHA FRAC 2 EQ SHIFT STO"],
  ["calc-results-and-errors/50-result-e-negative-difference", "ALPHA EXP MINUS 2 DOT 7 1 8 2 8 1 8 2 8 5 9 EQ"],
  ["calc-results-and-errors/51-result-derivative-of-pi", "SHIFT INT SHIFT EXP X SQR RIGHT 1 EQ"],
  ["calc-results-and-errors/52-result-mixed-negative", "SHIFT FRAC NEG 2 RIGHT 1 RIGHT 3 EQ"],
  ["calc-results-and-errors/53-result-remainder-none", "1 ALPHA FRAC LPAREN 3 FRAC 7 RIGHT RPAREN EQ"],
  ["calc-results-and-errors/54-result-residue-e-459", "ALPHA EXP MINUS 2 DOT 7 1 8 2 8 1 8 2 8 4 5 9 EQ"],
  ["calc-results-and-errors/55-result-residue-e-4589", "ALPHA EXP MINUS 2 DOT 7 1 8 2 8 1 8 2 8 4 5 8 9 EQ"],
  ["calc-results-and-errors/56-result-remainder-of-fraction", "1 ALPHA FRAC LPAREN 2 FRAC 5 RIGHT RPAREN EQ"],
  ["calc-results-and-errors/57-result-derivative-fraction", "SHIFT INT X SQR DIV 4 RIGHT 1 EQ"],
  ["calc-results-and-errors/58-result-derivative-decimal", "SHIFT INT X SQR DIV 4 RIGHT 1 EQ SD"],
  ["calc-results-and-errors/59-result-derivative-of-fraction", "SHIFT INT 1 FRAC X RIGHT*2 3 EQ"],
  // The last page of OPTN in each mode
  ["modes-and-editors/07-matrix-optn-p3", "MENU 2 OPTN DOWN*2"],
  ["modes-and-editors/69-basen-optn-p2", "MENU 3 OPTN DOWN"],
  ["modes-and-editors/07-matrix-optn-p3", "MENU 4 1 2 2 AC OPTN DOWN*2"],
  ["modes-and-editors/07-matrix-optn-p3", "MENU 5 1 2 AC OPTN DOWN*2"],
  // Three pages in the table of Statistics with two variables, two in Distribution (manual, pp. 122, 156)
  ["modes-and-editors/07-matrix-optn-p3", "MENU 6 2 OPTN DOWN*2"],
  ["modes-and-editors/90-optn-last-page-of-two", "MENU 7 2 OPTN DOWN"],
  ["modes-and-editors/90-optn-last-page-of-two", "MENU 9 2 2 OPTN DOWN"],
  ["modes-and-editors/90-optn-last-page-of-two", "MENU NEG 2 1 OPTN DOWN"],
  ["modes-and-editors/90-optn-last-page-of-two", "MENU DMS OPTN DOWN"],
  ["modes-and-editors/90-optn-last-page-of-two", "MENU INV 1 OPTN DOWN"],
]) {
  test(`${name}: ${keys}`, async () => {
    const backend = await createBackend();
    let frame;
    for (const token of keys.split(" ")) {
      const [key, times = "1"] = token.split("*");
      for (let n = 0; n < Number(times); n += 1) frame = await backend.pressKey(`KEY_${key}`);
    }
    const capture = decodePngRgba(`${REF_ROOT}/${name}.png`);
    const drawn = renderDisplayFrameToRgba3x(normalizePixelDisplayFrame(frame), atlas, "light-pure-bw", { exactMode: true });
    assert.equal(compareRegion(drawn, capture.rgba, 0, 0, capture.width - 1, capture.height - 1, 1).diffPixels, 0);
  });
}
