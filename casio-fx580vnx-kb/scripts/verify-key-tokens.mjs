#!/usr/bin/env node
/**
 * verify-key-tokens.mjs
 * Cross-checks 03-specs/ and 05-golden-tests/ against 02-core-data/keymap.json and
 * 02-core-data/modes-index.json:
 *  1. Every KEY_* token must exist in keymap.json.
 *  2. Every MODE_* token must exist in modes-index.json.
 *  3. Any [MENU] followed by shortcut key in golden tests must match preconditions.mode.
 *  4. Forbidden keywords from other Casio models (Spreadsheet, phím MODE/[MODE], HOME,
 *     CATALOG, FORMAT, EXE, QR Code) MUST NOT appear in 03-specs/ or 05-golden-tests/.
 *  5. Every mode spec file in 03-specs/modes/ must contain all 7 mandatory sections.
 *  6. Prints a consolidated audit list of NEEDS_HARDWARE_CHECK items.
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const KB_ROOT = path.resolve(__dirname, "..");

function readJson(relPath) {
  return JSON.parse(fs.readFileSync(path.join(KB_ROOT, relPath), "utf8"));
}

function walkFiles(dirPath, exts) {
  const results = [];
  for (const entry of fs.readdirSync(dirPath, { withFileTypes: true })) {
    const full = path.join(dirPath, entry.name);
    if (entry.isDirectory()) {
      results.push(...walkFiles(full, exts));
    } else if (exts.some((ext) => entry.name.endsWith(ext))) {
      results.push(full);
    }
  }
  return results.sort();
}

const FORBIDDEN_PATTERNS = [
  { name: "Spreadsheet (fx-991EX/880BTG)", regex: /\bSpreadsheet\b/i },
  { name: "QR Code (fx-991EX/880BTG)", regex: /\bQR\s*Code\b/i },
  { name: "Physical key [MODE] / phím MODE (fx-570VN PLUS)", regex: /(\[MODE\]|\bphím\s+MODE\b|\bKEY_MODE\b)/ },
  { name: "Physical key HOME (fx-880BTG)", regex: /\bHOME\b/ },
  { name: "Physical key CATALOG (fx-880BTG)", regex: /\bCATALOG\b/ },
  { name: "Physical key FORMAT (fx-880BTG)", regex: /\bFORMAT\b/ },
  { name: "Physical key EXE (fx-880BTG)", regex: /\bEXE\b/ },
];

const MANDATORY_MODE_SECTIONS = [
  /^##\s+1\.\s+Định danh/m,
  /^##\s+2\.\s+Tiền điều kiện/m,
  /^##\s+3\.\s+Phạm vi/m,
  /^##\s+4\.\s+Cây menu phụ/m,
  /^##\s+5\.\s+Tương tác bộ nhớ/m,
  /^##\s+6\.\s+Các trường hợp biên/m,
  /^##\s+7\.\s+Ví dụ thao tác/m,
];

function collectHardwareChecks(obj, sourceFile, pathStr, out) {
  if (obj === null || typeof obj !== "object") return;
  if (Array.isArray(obj)) {
    obj.forEach((item, idx) => collectHardwareChecks(item, sourceFile, `${pathStr}[${idx}]`, out));
    return;
  }
  if (obj.verification?.status === "NEEDS_HARDWARE_CHECK") {
    const label = obj.key_id || obj.mode_id || obj.test_id || obj.id || obj.code || obj.context_name || pathStr;
    out.push({
      file: sourceFile,
      entity: label,
      todo: obj.verification.todo_check || obj.verification.notes || "(no todo_check note)",
    });
  }
  for (const [k, v] of Object.entries(obj)) {
    if (k !== "verification") {
      collectHardwareChecks(v, sourceFile, pathStr ? `${pathStr}.${k}` : k, out);
    }
  }
}

function main() {
  const keymap = readJson("02-core-data/keymap.json");
  const modesIndex = readJson("02-core-data/modes-index.json");

  const validKeys = new Set(keymap.keys.map((k) => k.key_id));
  const modeById = new Map(modesIndex.modes.map((m) => [m.mode_id, m]));
  const modeByShortcut = new Map(modesIndex.modes.map((m) => [m.shortcut_key_id, m]));

  const errors = [];

  // 1. Check all spec_file targets & 7 sections
  for (const m of modesIndex.modes) {
    const specFull = path.join(KB_ROOT, m.spec_file);
    if (!fs.existsSync(specFull)) {
      errors.push(`modes-index.json: missing spec_file "${m.spec_file}"`);
      continue;
    }
    const content = fs.readFileSync(specFull, "utf8");
    for (const secRe of MANDATORY_MODE_SECTIONS) {
      if (!secRe.test(content)) {
        errors.push(`${m.spec_file}: missing mandatory section matching ${secRe}`);
      }
    }
    if (!content.includes(m.mode_id)) {
      errors.push(`${m.spec_file}: must declare canonical mode_id "${m.mode_id}"`);
    }
  }

  // 2. Scan 03-specs/ for tokens & forbidden words
  const specFiles = walkFiles(path.join(KB_ROOT, "03-specs"), [".md"]);
  for (const full of specFiles) {
    const rel = path.relative(KB_ROOT, full);
    const content = fs.readFileSync(full, "utf8");

    for (const match of content.matchAll(/\bKEY_[A-Z0-9_]+\b/g)) {
      if (!validKeys.has(match[0])) {
        errors.push(`${rel}: unknown key token "${match[0]}"`);
      }
    }
    for (const match of content.matchAll(/\bMODE_[1-9ABC]_[A-Z0-9_]+\b/g)) {
      if (!modeById.has(match[0])) {
        errors.push(`${rel}: unknown mode_id "${match[0]}"`);
      }
    }
    for (const rule of FORBIDDEN_PATTERNS) {
      if (rule.regex.test(content)) {
        errors.push(`${rel}: forbidden cross-model term detected (${rule.name})`);
      }
    }
  }

  // 3. Scan 05-golden-tests/ for key tokens, mode tokens, MENU consistency, forbidden words
  const testFiles = walkFiles(path.join(KB_ROOT, "05-golden-tests"), [".json"]);
  for (const full of testFiles) {
    const rel = path.relative(KB_ROOT, full);
    const raw = fs.readFileSync(full, "utf8");
    const suite = JSON.parse(raw);

    for (const rule of FORBIDDEN_PATTERNS) {
      if (rule.regex.test(raw)) {
        errors.push(`${rel}: forbidden cross-model term detected (${rule.name})`);
      }
    }

    for (const tc of suite.tests || []) {
      const modeObj = modeById.get(tc.preconditions?.mode);
      if (!modeObj) {
        errors.push(`${rel} (${tc.test_id}): invalid preconditions.mode "${tc.preconditions?.mode}"`);
      }
      for (const tok of tc.keystrokes || []) {
        if (!validKeys.has(tok)) {
          errors.push(`${rel} (${tc.test_id}): unknown keystroke token "${tok}"`);
        }
      }
      // If keystrokes start with KEY_MENU + shortcut, verify shortcut matches preconditions.mode!
      if (tc.keystrokes?.[0] === "KEY_MENU" && tc.keystrokes?.length >= 2 && modeObj) {
        const chosenShortcut = tc.keystrokes[1];
        if (chosenShortcut !== modeObj.shortcut_key_id) {
          const actualMode = modeByShortcut.get(chosenShortcut);
          errors.push(
            `${rel} (${tc.test_id}): KEY_MENU followed by ${chosenShortcut} (${actualMode?.mode_id ?? "unknown"}) mismatches preconditions.mode ${modeObj.mode_id} (expected ${modeObj.shortcut_key_id})`
          );
        }
      }
    }
  }

  // 4. Collect NEEDS_HARDWARE_CHECK inventory across JSON files
  const hwChecks = [];
  for (const full of [
    ...walkFiles(path.join(KB_ROOT, "02-core-data"), [".json"]),
    ...testFiles,
  ]) {
    const rel = path.relative(KB_ROOT, full);
    collectHardwareChecks(JSON.parse(fs.readFileSync(full, "utf8")), rel, "", hwChecks);
  }

  console.log("=== [verify-key-tokens.mjs] Cross-Check & Model-Lock Audit ===");
  console.log(`Specs scanned       : ${specFiles.length} files`);
  console.log(`Golden test suites  : ${testFiles.length} files`);
  console.log(`NEEDS_HARDWARE_CHECK: ${hwChecks.length} JSON item(s)`);

  if (hwChecks.length > 0) {
    console.log("\n--- Hardware Verification Queue ---");
    for (const item of hwChecks) {
      console.log(`  - [${item.file}] ${item.entity}: ${item.todo}`);
    }
  }

  if (errors.length > 0) {
    console.error(`\nFAILED with ${errors.length} error(s):`);
    for (const e of errors) console.error(`  - ${e}`);
    process.exit(1);
  }
  console.log("\nPASSED: 0 invalid key tokens, 0 wrong MENU mappings, 0 cross-model leaks.");
}

main();
