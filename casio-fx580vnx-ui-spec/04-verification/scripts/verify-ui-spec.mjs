#!/usr/bin/env node
/**
 * Visual Specification Integrity Verifier (Gates V1, V2, V3, V5)
 * Verifies:
 *   - V1: SOURCE-MANIFEST.json exists, model locked to fx-580VN X, SHA-256 hashes match on-disk sources
 *   - V2: All 5 zones Z1..Z5 extracted in geometry.json, zero solar panel, all 5 zone crops exist
 *   - V3: 50/50 physical keys in keycaps-matrix.json match SSOT keymap.json 100%, all ink/style/SVG refs resolve
 *   - V5: Model-lock guard (zero Spreadsheet / HOME / CATALOG / FORMAT / EXE / fx-570 MODE leakage in UI spec & src/)
 */

import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../../..");
const SPEC_ROOT = path.resolve(__dirname, "../..");

function readJson(p) {
  return JSON.parse(fs.readFileSync(p, "utf-8"));
}

function sha256File(p) {
  return crypto.createHash("sha256").update(fs.readFileSync(p)).digest("hex");
}

function assert(cond, msg) {
  if (!cond) {
    console.error(`[FAIL] ${msg}`);
    process.exit(1);
  }
}

// --- V1: Official Ground Truth Sources & SHA-256 ---
const manifest = readJson(path.join(SPEC_ROOT, "00-official-sources/SOURCE-MANIFEST.json"));
assert(manifest.verified_model === "fx-580VN X", "Manifest verified_model must be fx-580VN X");

const rawFaceplate = path.join(SPEC_ROOT, "00-official-sources/faceplate/faceplate-ortho-raw.png");
const manualPdf = path.join(SPEC_ROOT, "00-official-sources/manuals/fx-580VNX_VI.pdf");
assert(fs.existsSync(rawFaceplate), "Missing faceplate-ortho-raw.png");
assert(fs.existsSync(manualPdf), "Missing fx-580VNX_VI.pdf");

let hashedChecked = 0;
function checkSourceEntry(entry) {
  if (!entry || typeof entry !== "object") return;
  const rel = entry.path || entry.local_path;
  if (rel && entry.sha256) {
    const abs = path.isAbsolute(rel)
      ? rel
      : path.join(SPEC_ROOT, rel.replace(/^casio-fx580vnx-ui-spec\//, ""));
    assert(fs.existsSync(abs), `Manifest file missing on disk: ${rel}`);
    const actual = sha256File(abs);
    assert(actual === entry.sha256, `SHA-256 mismatch for ${rel}: expected ${entry.sha256}, got ${actual}`);
    hashedChecked++;
  }
  for (const v of Object.values(entry)) {
    if (Array.isArray(v)) v.forEach(checkSourceEntry);
    else if (v && typeof v === "object") checkSourceEntry(v);
  }
}
checkSourceEntry(manifest);
assert(hashedChecked >= 50, `Expected >=50 SHA-256 verified official files, got ${hashedChecked}`);

// --- V2: Zone Crops & Blueprint Geometry ---
for (const crop of [
  "z1-header-bezel.png",
  "z2-lcd-frame.png",
  "z3-top-cluster-dpad.png",
  "z4-scientific-pad.png",
  "z5-numeric-pad.png",
]) {
  assert(fs.existsSync(path.join(SPEC_ROOT, "01-zone-crops", crop)), `Missing zone crop ${crop}`);
}

const geom = readJson(path.join(SPEC_ROOT, "02-extracted-blueprint/geometry.json"));
assert(geom.zones.Z1.solar_panel === false, "fx-580VN X must have solar_panel: false");
for (const zid of ["Z1", "Z2", "Z3", "Z4", "Z5"]) {
  assert(geom.zones[zid] && !String(geom.zones[zid].status).startsWith("PENDING"), `Zone ${zid} not extracted`);
}

// --- V3: 50/50 Keys vs SSOT & SVG Symbol Integrity ---
const ssot = readJson(path.join(REPO_ROOT, "casio-fx580vnx-kb/02-core-data/keymap.json"));
const km = readJson(path.join(SPEC_ROOT, "02-extracted-blueprint/keycaps-matrix.json"));
const pal = readJson(path.join(SPEC_ROOT, "02-extracted-blueprint/palette-and-materials.json"));
const lcd = readJson(path.join(SPEC_ROOT, "02-extracted-blueprint/lcd-layout-tokens.json"));
const svgText = fs.readFileSync(path.join(SPEC_ROOT, "03-svg-glyphs/key-symbols.svg"), "utf-8");

assert(km.keys.length === 50, `Expected 50 keys, got ${km.keys.length}`);
const ssotIds = new Set(ssot.keys.map((k) => k.key_id));
const uiIds = new Set(km.keys.map((k) => k.key_id));
assert(uiIds.size === 50, "Duplicate key_id detected in keycaps-matrix.json");
for (const id of ssotIds) {
  assert(uiIds.has(id), `Missing SSOT key_id in UI blueprint: ${id}`);
}

const symIds = new Set([...svgText.matchAll(/<symbol\s+id="([^"]+)"/g)].map((m) => m[1]));
const inks = new Set(Object.keys(pal.branding_and_ink_layers));
const styles = new Set(Object.keys(pal.keycaps));

for (const k of km.keys) {
  assert(styles.has(k.keycap_style), `Unknown keycap_style ${k.keycap_style} on ${k.key_id}`);
  if (k.face_svg_glyph_id) {
    assert(symIds.has(k.face_svg_glyph_id), `Missing face SVG symbol ${k.face_svg_glyph_id}`);
  }
  for (const leg of k.top_legends || []) {
    assert(inks.has(leg.ink), `Unknown ink token ${leg.ink} on ${k.key_id}`);
    if (leg.bracket_ink) assert(inks.has(leg.bracket_ink), `Unknown bracket_ink ${leg.bracket_ink}`);
    if (leg.svg_glyph_id) assert(symIds.has(leg.svg_glyph_id), `Missing legend SVG symbol ${leg.svg_glyph_id}`);
  }
}

assert(lcd.screen_archetypes.main_menu_grid.modes.length === 12, "Expected 12 MENU modes");
for (const mode of lcd.screen_archetypes.main_menu_grid.modes) {
  assert(symIds.has(mode.svg_glyph_id), `Missing LCD mode icon ${mode.svg_glyph_id}`);
}

// --- V5: Strict Model Lock (no foreign Casio models leaked into UI blueprint or src/) ---
const forbiddenTerms = ["Spreadsheet", "fx-991EX", "fx-880BTG", "fx-570VN", "CATALOG", "KEY_EXE", "KEY_HOME", "KEY_FORMAT"];
const scanFiles = [
  path.join(SPEC_ROOT, "02-extracted-blueprint/geometry.json"),
  path.join(SPEC_ROOT, "02-extracted-blueprint/keycaps-matrix.json"),
  path.join(SPEC_ROOT, "02-extracted-blueprint/lcd-layout-tokens.json"),
  path.join(SPEC_ROOT, "src/index.html"),
  path.join(SPEC_ROOT, "src/studio.html"),
  path.join(SPEC_ROOT, "src/faceplate-renderer.js"),
  path.join(SPEC_ROOT, "src/lcd-renderer.js"),
];
for (const f of scanFiles) {
  assert(fs.existsSync(f), `Missing required UI file ${f}`);
  const txt = fs.readFileSync(f, "utf-8");
  for (const term of forbiddenTerms) {
    assert(!txt.includes(term), `Forbidden foreign-model term "${term}" found in ${path.relative(REPO_ROOT, f)}`);
  }
}

// --- Check V4 metrics file if already generated ---
const metricsPath = path.join(SPEC_ROOT, "04-verification/visual-diff-metrics.json");
if (fs.existsSync(metricsPath)) {
  const m = readJson(metricsPath);
  assert(m.global_mae_1x <= 25.0, `Global 1x MAE too high: ${m.global_mae_1x}`);
  console.log(`[PASS] V4 metrics verified: Global MAE 1x=${m.global_mae_1x}/255, 4x=${m.global_mae_4x}/255`);
}

console.log(
  `[PASS] UI Visual Spec Gates V1/V2/V3/V5: ${hashedChecked} SHA-256 sources, 5/5 zones, 50/50 SSOT keys, ${symIds.size} SVG symbols, 0 foreign-model leaks.`
);
