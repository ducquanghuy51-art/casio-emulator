/** Cursor shapes, open parentheses and the full line, from the keys to the dots of the LCD. */
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import { createBackend as createWasmBackend } from "../../../models/casio-fx580vnx/backends/rust-wasm-v1/index.mjs";
import { createBackend as createJsBackend } from "../../../models/casio-fx580vnx/backends/js-preview-v1/index.mjs";
import { compileLcdAtlas } from "../../../casio-fx580vnx-ui-spec/src/lcd-pixel-engine/atlas-loader.mjs";
import { normalizePixelDisplayFrame } from "../../../casio-fx580vnx-ui-spec/src/lcd-pixel-engine/dom-canvas-adapter.mjs";
import { LcdFramebuffer, renderDisplayFrameToFramebuffer } from "../../../casio-fx580vnx-ui-spec/src/lcd-pixel-engine/index.mjs";

const asset = (name) => JSON.parse(readFileSync(
  new URL(`../../../casio-fx580vnx-ui-spec/02-extracted-blueprint/lcd-assets/${name}.json`, import.meta.url), "utf8"));
const atlas = compileLcdAtlas({
  annunciatorsJson: asset("annunciators-3x-alpha"),
  menuTilesJson: asset("menu-tiles-1bit"),
  primaryFontJson: asset("font-primary-11x13"),
  compactFontJson: asset("font-compact-6x9"),
  miniFontJson: asset("font-mini-6x7"),
});

const LINE_INPUT = "SHIFT MENU 1 3";

async function type(backend, keys) {
  let frame;
  for (const token of keys.split(" ")) {
    const [key, times = "1"] = token.split("*");
    for (let n = 0; n < Number(times); n += 1) frame = await backend.pressKey(`KEY_${key}`);
  }
  return frame;
}

/** Dots of the columns [x, x + width) of the first text rows. */
function dots(frame, x, width, height = 13, y = 0) {
  const fb = new LcdFramebuffer();
  renderDisplayFrameToFramebuffer(fb, normalizePixelDisplayFrame(frame), atlas);
  return Array.from({ length: height }, (_, dy) =>
    Array.from({ length: width }, (_, dx) => (fb.dotMatrix[(y + dy) * 192 + x + dx] ? "#" : ".")).join(""));
}

const withBackend = (name, body) => test(name, async () => {
  const backend = await createWasmBackend();
  try {
    await body((keys) => backend.resetAll().then(() => type(backend, keys)));
  } finally {
    await backend.dispose();
  }
});

withBackend("INS in MathI draws ▸ over the value it takes (manual, p. 23)", async (press) => {
  const keys = "1 PLUS LPAREN 2 PLUS 3 RPAREN PLUS 4 RIGHT*3";
  const line = await press(keys);
  const armed = await press(`${keys} SHIFT DEL`);
  assert.equal(line.overwrite, false);
  assert.equal(armed.overwrite, true);
  const plain = dots({ ...line, cursorVisible: false }, 22, 11);
  const arrow = [2, 4, 6, 8, 8, 6, 4, 2];
  assert.deepEqual(dots(armed, 22, 11), plain.map((row, y) =>
    row.split("").map((dot, x) => (x >= 2 && x < 2 + (arrow[y - 2] ?? 0) ? "#" : dot)).join("")));
});

withBackend("a parenthesis left open in a box shows no )", async (press) => {
  const open = { ...(await press("SQRT LPAREN 4")), cursorVisible: false };
  const closed = { ...(await press("SQRT LPAREN 4 RPAREN")), cursorVisible: false };
  // √ is 10 dots wide, then ( and 4
  assert.deepEqual(dots(open, 10, 22), dots(closed, 10, 22));
  const after = (frame) => dots(frame, 32, 11, 12, 3).join("");
  assert.match(after(closed), /#/);
  assert.doesNotMatch(after(open), /#/);
});

const BLOCK = Array(13).fill("#".repeat(10));

withBackend("10 bytes or less: the cursor is a block in every input line (manual, p. 18)", async (press) => {
  for (const format of ["", `${LINE_INPUT} `]) {
    const before = await press(`${format}1*188 LEFT*188`);
    const low = await press(`${format}1*189 LEFT*189`);
    assert.equal(before.lineNearlyFull, false);
    assert.equal(low.lineNearlyFull, true);
    assert.notDeepEqual(dots(before, 1, 10), BLOCK);
    assert.deepEqual(dots(low, 1, 10), BLOCK);
  }
  // f(𝑥)= is five characters, a cell shows its line at the bottom
  assert.deepEqual(dots(await press("MENU 8 1*189 LEFT*189"), 56, 10), BLOCK);
  assert.deepEqual(dots(await press("MENU 9 1 2 1*189 LEFT*189"), 1, 10, 13, 49), BLOCK);
});

test("the fallback engine has the same line limit and caret ends", async () => {
  const wasm = await createWasmBackend();
  const js = createJsBackend();
  for (const keys of [LINE_INPUT, "1*188", "SIN", "RIGHT", "2", "LEFT*2", "3*20", "RIGHT*5", "DEL", "4"]) {
    const [a, b] = [await type(js, keys), await type(wasm, keys)];
    for (const field of ["inputLine", "cursorIndex", "lineNearlyFull"]) assert.equal(a[field], b[field], `${keys}: ${field}`);
  }
  await wasm.dispose();
});
