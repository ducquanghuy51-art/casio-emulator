#!/usr/bin/env node
/**
 * export-context.mjs
 * Builds clean, token-optimized context bundles (Markdown + JSON) for AI systems
 * from the Casio fx-580VN X SSOT knowledge base.
 *
 * Usage:
 *   node scripts/export-context.mjs [--out-dir ./dist]
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const KB_ROOT = path.resolve(__dirname, "..");

function readJson(relPath) {
  return JSON.parse(fs.readFileSync(path.join(KB_ROOT, relPath), "utf8"));
}

function parseOutDir(argv) {
  const idx = argv.indexOf("--out-dir");
  if (idx !== -1 && argv[idx + 1]) return path.resolve(process.cwd(), argv[idx + 1]);
  return path.join(KB_ROOT, "dist");
}

function main() {
  const outDir = parseOutDir(process.argv.slice(2));
  fs.mkdirSync(outDir, { recursive: true });

  const modesIndex = readJson("02-core-data/modes-index.json");
  const keymap = readJson("02-core-data/keymap.json");
  const setupMenu = readJson("02-core-data/setup-menu.json");
  const optnMenus = readJson("02-core-data/optn-menus.json");
  const constUnits = readJson("02-core-data/constants-and-units.json");
  const errorCodes = readJson("02-core-data/error-codes.json");
  const statusInd = readJson("02-core-data/status-indicators.json");

  const disambiguationMd = fs.readFileSync(
    path.join(KB_ROOT, "04-rules/model-disambiguation.md"),
    "utf8"
  );

  // 1. Compact JSON context bundle
  const jsonBundle = {
    model: "Casio fx-580VN X",
    generated_at: new Date().toISOString(),
    hardware: {
      lcd: "192x63 monochrome dot-matrix",
      languages: ["Tiếng Việt", "English"],
      functions_count: 521,
      internal_precision_digits: 15,
      display_digits: "10+2",
      forbidden_other_model_features: ["Spreadsheet", "QR Code", "MODE key", "HOME", "CATALOG", "FORMAT", "EXE"],
    },
    modes: modesIndex.modes.map((m) => ({
      mode_id: m.mode_id,
      menu_code: m.menu_code,
      shortcut_key_id: m.shortcut_key_id,
      name_en: m.name_en,
      name_vi: m.name_vi,
      core_limits: m.core_limits,
    })),
    key_ids: keymap.keys.map((k) => ({
      key_id: k.key_id,
      label: k.label_primary,
      shift: k.layers.shift_yellow?.action ?? null,
      alpha: k.layers.alpha_red?.action ?? null,
      complex: k.layers.complex_purple?.action ?? null,
      base_n: k.layers.base_n_blue?.action ?? null,
      status: k.verification.status,
    })),
    setup_pages: setupMenu.pages.length,
    optn_modes: Object.keys(optnMenus.by_mode),
    scientific_constants_count: constUnits.scientific_constants.total_count,
    metric_conversions_count: constUnits.metric_conversions.total_count,
    error_codes: errorCodes.errors.map((e) => ({ code: e.code, vi: e.vi })),
    status_indicators: statusInd.indicators.map((i) => ({ symbol: i.symbol, en: i.meaning_en })),
  };

  const jsonPath = path.join(outDir, "casio-fx580vnx-context.json");
  fs.writeFileSync(jsonPath, JSON.stringify(jsonBundle, null, 2) + "\n", "utf8");

  // 2. Compact Markdown context bundle
  const modeLines = modesIndex.modes
    .map((m) => `| \`${m.menu_code}\` | \`${m.mode_id}\` | \`${m.shortcut_key_id}\` | ${m.name_en} | ${m.name_vi} |`)
    .join("\n");

  const errorLines = errorCodes.errors
    .map((e) => `- **${e.code}** (${e.vi}): ${e.causes[0]}`)
    .join("\n");

  const mdContent = [
    "# Casio fx-580VN X — Compact AI Context Bundle (SSOT)",
    "",
    "- **Model Lock:** `Casio fx-580VN X` (ClassWiz EX, Vietnam, LCD `192×63`, `521` functions, 15-digit internal decimal).",
    "- **Core Rules:** Use `[MENU]`, `[OPTN]`, `[STO]` (primary), `[SHIFT]+[STO]` (`RECALL`), `[S⇔D]`, `[=]`. Never mention other-model features outside disambiguation.",
    "",
    "## 1. Locked 12 MENU Modes",
    "",
    "| Code | `mode_id` | Shortcut | EN | VI |",
    "| :--: | --------- | -------- | -- | -- |",
    modeLines,
    "",
    "## 2. 10 Official Error Codes",
    "",
    errorLines,
    "",
    "## 3. Model Disambiguation Reference",
    "",
    disambiguationMd.trim(),
    "",
  ].join("\n");

  const mdPath = path.join(outDir, "casio-fx580vnx-context.md");
  fs.writeFileSync(mdPath, mdContent, "utf8");

  console.log("=== [export-context.mjs] Context Export Complete ===");
  console.log(`JSON bundle: ${path.relative(KB_ROOT, jsonPath)} (${fs.statSync(jsonPath).size} bytes)`);
  console.log(`MD bundle  : ${path.relative(KB_ROOT, mdPath)} (${fs.statSync(mdPath).size} bytes)`);
}

main();
