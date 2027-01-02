import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { DPAD, LCD, RECT_KEYS, ROUND_KEYS, VIEW_BOX } from "../../../models/casio-fx580vnx/faceplates/rune-armor/geometry.mjs";
import { layoutLegends } from "../../../models/casio-fx580vnx/faceplates/rune-armor/lettering.mjs";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");
const PLUGIN_DIR = path.join(REPO_ROOT, "models/casio-fx580vnx/faceplates/rune-armor");
const { keys } = JSON.parse(
  fs.readFileSync(path.join(REPO_ROOT, "casio-fx580vnx-ui-spec/02-extracted-blueprint/keycaps-matrix.json"), "utf8")
);

const WELL = 5; // dark recess drawn around every keycap
const MIN_GAP = 3; // px between two printed legends on the same row

const keyBoxes = [
  ...Object.entries(RECT_KEYS).map(([id, k]) => ({ id, x0: k.x, y0: k.y, x1: k.x + k.w, y1: k.y + k.h })),
  ...Object.entries(ROUND_KEYS).map(([id, k]) => ({ id, x0: k.cx - k.r, y0: k.cy - k.r, x1: k.cx + k.r, y1: k.cy + k.r })),
];
const legends = keys.flatMap((k) => layoutLegends(k).map((l) => ({ ...l, keyId: k.key_id })));

const overlaps = (a, b, padX = 0, padY = 0) =>
  a.x0 < b.x1 + padX && b.x0 < a.x1 + padX && a.y0 < b.y1 + padY && b.y0 < a.y1 + padY;
const name = (l) => `${l.keyId}:${l.id}`;

test("rune-armor geometry places exactly the 50 SSOT keys", () => {
  const placed = [...Object.keys(RECT_KEYS), ...Object.keys(ROUND_KEYS), ...DPAD.keys].sort();
  assert.deepEqual(placed, keys.map((k) => k.key_id).sort());
});

test("rune-armor keys never overlap each other or the LCD", () => {
  const bezel = { id: "LCD", x0: LCD.bezel.x, y0: LCD.bezel.y, x1: LCD.bezel.x + LCD.bezel.w, y1: LCD.bezel.y + LCD.bezel.h };
  const boxes = [...keyBoxes, bezel];
  boxes.forEach((a, i) => {
    for (const b of boxes.slice(i + 1)) assert.ok(!overlaps(a, b, 2 * WELL, 2 * WELL), `${a.id} overlaps ${b.id}`);
  });
});

test("rune-armor prints every SSOT legend with its SSOT ink", () => {
  for (const key of keys) {
    assert.deepEqual(
      layoutLegends(key).map((l) => l.ink),
      (key.top_legends ?? []).map((l) => l.ink),
      key.key_id
    );
  }
});

test("rune-armor legends stay inside the body and clear of keycaps and each other", () => {
  legends.forEach((l, i) => {
    for (const v of [l.x0, l.y0, l.x1, l.y1]) assert.ok(Number.isFinite(v), `${name(l)} has a non-finite box`);
    assert.ok(l.x1 > l.x0 && l.y1 > l.y0, `${name(l)} is empty`);
    assert.ok(l.x0 > VIEW_BOX.x + 50 && l.x1 < VIEW_BOX.x + VIEW_BOX.width - 50, `${name(l)} leaves the body`);
    for (const k of keyBoxes) assert.ok(!overlaps(l, k, WELL, WELL), `${name(l)} touches keycap ${k.id}`);
    for (const o of legends.slice(i + 1)) assert.ok(!overlaps(l, o, MIN_GAP), `${name(l)} collides with ${name(o)}`);
  });
});

test("rune-armor is pure vector: no raster, no live fonts, no remote resources", () => {
  for (const file of fs.readdirSync(PLUGIN_DIR).filter((f) => f.endsWith(".mjs"))) {
    const code = fs.readFileSync(path.join(PLUGIN_DIR, file), "utf8");
    for (const bad of [/<image\b/, /el\("image"/, /<text\b/, /el\("text"/, /font-family/, /data:image/, /@font-face/, /url\(["']?https?:/]) {
      assert.ok(!bad.test(code), `${file} contains ${bad}`);
    }
  }
});
