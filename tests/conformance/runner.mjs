#!/usr/bin/env node
/**
 * CASIO fx-580VN X Conformance Test Runner & Suite Validator
 *
 * Usage:
 *   node tests/conformance/runner.mjs --validate
 *   node tests/conformance/runner.mjs --adapter ./path/to/adapter.mjs [--suite 01-precedence-and-arithmetic]
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");
const SUITES_DIR = path.join(__dirname, "suites");
const SSOT_CONST_CONV_FILE = path.join(
  REPO_ROOT,
  "casio-fx580vnx-kb/02-core-data/constants-and-units.json"
);

const VALID_MODES = new Set([
  "Calculate",
  "Complex",
  "Base-N",
  "Matrix",
  "Vector",
  "Statistics",
  "Distribution",
  "Table",
  "Equation",
  "Inequality",
  "Verify",
  "Ratio",
]);

const VALID_ERRORS = new Set([
  "Syntax ERROR",
  "Math ERROR",
  "Stack ERROR",
  "Argument ERROR",
  "Dimension ERROR",
  "Variable ERROR",
  "Cannot Solve",
  "Range ERROR",
  "Time Out",
  "Insufficient MEM",
]);

function parseArgs(argv) {
  const args = { validate: false, adapter: null, suite: null };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--validate") args.validate = true;
    else if (a === "--adapter") args.adapter = argv[++i];
    else if (a === "--suite") args.suite = argv[++i];
    else if (a === "--help" || a === "-h") {
      console.log(
        "Usage:\n" +
          "  node tests/conformance/runner.mjs --validate\n" +
          "  node tests/conformance/runner.mjs --adapter <adapter.mjs> [--suite <suiteId>]"
      );
      process.exit(0);
    }
  }
  return args;
}

function readJson(filePath) {
  return JSON.parse(fs.readFileSync(filePath, "utf8"));
}

function loadSuites(filterSuiteId = null) {
  const files = fs
    .readdirSync(SUITES_DIR)
    .filter((f) => f.endsWith(".json"))
    .sort();
  const suites = files.map((f) => ({
    file: f,
    data: readJson(path.join(SUITES_DIR, f)),
  }));
  if (filterSuiteId) {
    return suites.filter(
      (s) => s.data.suiteId === filterSuiteId || s.file === `${filterSuiteId}.json`
    );
  }
  return suites;
}

function validateDataAndSuites() {
  const errors = [];
  const warnings = [];

  // 1. Validate SSOT constants-and-units.json (47 CODATA 2014 constants & 40 NIST SP 811 conversions)
  const ssotData = readJson(SSOT_CONST_CONV_FILE);
  const constants = ssotData.scientific_constants?.items || [];
  if (ssotData.scientific_constants?.total_count !== 47 || constants.length !== 47) {
    errors.push(`constants-and-units.json: expected 47 constants, got ${constants.length}`);
  }
  const constBySymbol = new Map();
  constants.forEach((c, idx) => {
    if (c.index !== idx + 1) {
      errors.push(`constants-and-units.json: constant ${c.symbol} has index ${c.index}, expected ${idx + 1}`);
    }
    const num = Number(c.value);
    if (!Number.isFinite(num)) {
      errors.push(`constants-and-units.json: constant ${c.symbol} has non-finite value "${c.value}"`);
    }
    constBySymbol.set(c.symbol, num);
  });

  // Self-consistency physics checks on CODATA 2014 table
  const c0 = constBySymbol.get("c0");
  const eps0 = constBySymbol.get("ε0");
  const mu0 = constBySymbol.get("μ0");
  const cFromEM = 1 / Math.sqrt(eps0 * mu0);
  if (Math.abs(cFromEM - c0) / c0 > 1e-8) {
    errors.push(`constants-and-units.json: 1/sqrt(ε0*μ0)=${cFromEM} deviates from c0=${c0}`);
  }
  const h = constBySymbol.get("h");
  const hbar = constBySymbol.get("ħ");
  if (Math.abs(h / (2 * Math.PI) - hbar) / hbar > 1e-8) {
    errors.push(`constants-and-units.json: h/(2π) deviates from ħ`);
  }

  // 2. Validate 40 metric conversions from SSOT
  const conversions = ssotData.metric_conversions?.items || [];
  if (ssotData.metric_conversions?.total_count !== 40 || conversions.length !== 40) {
    errors.push(`constants-and-units.json: expected 40 conversions, got ${conversions.length}`);
  }
  conversions.forEach((cv, idx) => {
    if (cv.index !== idx + 1) {
      errors.push(`constants-and-units.json: conversion ${cv.code} has index ${cv.index}, expected ${idx + 1}`);
    }
    if (cv.kind === "linear") {
      if (!Number.isFinite(cv.factor) || cv.factor <= 0) {
        errors.push(`constants-and-units.json: conversion ${cv.code} invalid factor ${cv.factor}`);
      }
      if (typeof cv.exact_rational === "string" && cv.exact_rational.includes("/")) {
        const [num, den] = cv.exact_rational.split("/").map(Number);
        const ratio = num / den;
        if (Math.abs(ratio - cv.factor) / cv.factor > 1e-12) {
          errors.push(`constants-and-units.json: ${cv.code} rational ${cv.exact_rational} != factor ${cv.factor}`);
        }
      }
    }
  });

  // Verify every pair (2k-1, 2k) of linear conversions are inverses
  for (let i = 0; i < conversions.length; i += 2) {
    const a = conversions[i];
    const b = conversions[i + 1];
    if (a.kind === "linear" && b.kind === "linear") {
      const prod = a.factor * b.factor;
      if (Math.abs(prod - 1) > 1e-9) {
        errors.push(`constants-and-units.json: pair (${a.code}, ${b.code}) product = ${prod}, expected 1`);
      }
    }
  }

  // 3. Validate all test suites
  const suites = loadSuites();
  const seenIds = new Set();
  const coveredModes = new Set();
  let totalCases = 0;

  for (const { file, data } of suites) {
    if (!data.suiteId || !data.title || !Array.isArray(data.cases) || data.cases.length === 0) {
      errors.push(`${file}: missing suiteId, title, or non-empty cases[]`);
      continue;
    }
    for (const ref of data.specRefs || []) {
      const refPath = path.join(REPO_ROOT, ref);
      if (!fs.existsSync(refPath)) {
        errors.push(`${file}: specRef "${ref}" does not exist`);
      }
    }
    for (const tc of data.cases) {
      totalCases++;
      if (!tc.id || !/^[A-Z0-9_-]+$/.test(tc.id)) {
        errors.push(`${file}: invalid test case id "${tc.id}"`);
      } else if (seenIds.has(tc.id)) {
        errors.push(`${file}: duplicate test case id "${tc.id}"`);
      }
      seenIds.add(tc.id);

      if (!VALID_MODES.has(tc.mode)) {
        errors.push(`${file} (${tc.id}): invalid mode "${tc.mode}"`);
      } else {
        coveredModes.add(tc.mode);
      }

      if (!tc.expect || !["ok", "error"].includes(tc.expect.status)) {
        errors.push(`${file} (${tc.id}): expect.status must be "ok" or "error"`);
      } else if (tc.expect.status === "error") {
        if (!VALID_ERRORS.has(tc.expect.errorCode)) {
          errors.push(`${file} (${tc.id}): invalid errorCode "${tc.expect.errorCode}"`);
        }
      }
    }
  }

  for (const mode of VALID_MODES) {
    if (!coveredModes.has(mode)) {
      errors.push(`Coverage gap: mode "${mode}" has 0 conformance test cases`);
    }
  }

  console.log("=== CASIO fx-580VN X Conformance Suite Validation ===");
  console.log(`Constants verified : ${constants.length} / 47`);
  console.log(`Conversions verified: ${conversions.length} / 40`);
  console.log(`Suites loaded      : ${suites.length}`);
  console.log(`Total test cases   : ${totalCases}`);
  console.log(`Modes covered      : ${coveredModes.size} / ${VALID_MODES.size}`);

  if (warnings.length > 0) {
    console.log("\nWarnings:");
    for (const w of warnings) console.log(`  [WARN] ${w}`);
  }
  if (errors.length > 0) {
    console.error("\nValidation FAILED:");
    for (const e of errors) console.error(`  [FAIL] ${e}`);
    process.exit(1);
  }
  console.log("\nValidation PASSED.");
}

function approxEqual(actual, expected, tol = 1e-9) {
  const a = Number(actual);
  const b = Number(expected);
  if (!Number.isFinite(a) || !Number.isFinite(b)) return false;
  const scale = Math.max(1, Math.abs(b));
  return Math.abs(a - b) <= tol * scale || Math.abs(a - b) <= tol;
}

function deepMatch(actual, expected, tol, pathPrefix = "") {
  if (expected === null || typeof expected !== "object") {
    if (typeof expected === "number") {
      if (!approxEqual(actual, expected, tol)) {
        return [`${pathPrefix}: expected ${expected} (±${tol}), got ${actual}`];
      }
      return [];
    }
    if (actual !== expected) {
      return [`${pathPrefix}: expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`];
    }
    return [];
  }

  if (Array.isArray(expected)) {
    if (!Array.isArray(actual) || actual.length !== expected.length) {
      return [`${pathPrefix}: expected array len ${expected.length}, got ${JSON.stringify(actual)}`];
    }
    const diffs = [];
    for (let i = 0; i < expected.length; i++) {
      diffs.push(...deepMatch(actual[i], expected[i], tol, `${pathPrefix}[${i}]`));
    }
    return diffs;
  }

  if (!actual || typeof actual !== "object") {
    return [`${pathPrefix}: expected object, got ${JSON.stringify(actual)}`];
  }
  const diffs = [];
  for (const [k, v] of Object.entries(expected)) {
    diffs.push(...deepMatch(actual[k], v, tol, pathPrefix ? `${pathPrefix}.${k}` : k));
  }
  return diffs;
}

function checkOutputHygiene(val, pathPrefix, diffs) {
  if (val === null || val === undefined) return;
  if (typeof val === "number") {
    if (!Number.isFinite(val)) {
      diffs.push(`${pathPrefix}: non-finite number ${val}`);
    } else if (Object.is(val, -0)) {
      diffs.push(`${pathPrefix}: negative zero (-0)`);
    }
    return;
  }
  if (typeof val === "string") {
    if (/(?:^|[^A-Za-z])(?:NaN|nan|Infinity|inf)(?:[^A-Za-z]|$)/.test(val)) {
      diffs.push(`${pathPrefix}: forbidden NaN/Infinity token in "${val}"`);
    }
    if (val.trim() === "-0") {
      diffs.push(`${pathPrefix}: forbidden "-0" string`);
    }
    return;
  }
  if (Array.isArray(val)) {
    val.forEach((v, i) => checkOutputHygiene(v, `${pathPrefix}[${i}]`, diffs));
    return;
  }
  if (typeof val === "object") {
    for (const [k, v] of Object.entries(val)) {
      if (k === "detail") continue;
      checkOutputHygiene(v, pathPrefix ? `${pathPrefix}.${k}` : k, diffs);
    }
  }
}

function compareResult(actual, expect) {
  const diffs = [];
  const tol = expect.tolerance ?? 1e-9;

  if (!actual || actual.status !== expect.status) {
    return [`status: expected "${expect.status}", got ${JSON.stringify(actual?.status)}`];
  }
  checkOutputHygiene(actual, "actual", diffs);
  if (expect.status === "error") {
    if (actual.errorCode !== expect.errorCode) {
      diffs.push(`errorCode: expected "${expect.errorCode}", got "${actual.errorCode}"`);
    }
    return diffs;
  }
  if (expect.display !== undefined && actual.display !== expect.display) {
    diffs.push(`display: expected "${expect.display}", got "${actual.display}"`);
  }
  if (expect.exact !== undefined && actual.exact !== expect.exact) {
    diffs.push(`exact: expected "${expect.exact}", got "${actual.exact}"`);
  }
  if (expect.decimal !== undefined && !approxEqual(actual.decimal, expect.decimal, tol)) {
    diffs.push(`decimal: expected ${expect.decimal} (±${tol}), got ${actual.decimal}`);
  }
  if (expect.toggledDisplays !== undefined) {
    diffs.push(...deepMatch(actual.toggledDisplays, expect.toggledDisplays, tol, "toggledDisplays"));
  }
  if (expect.outputs !== undefined) {
    diffs.push(...deepMatch(actual.outputs, expect.outputs, tol, "outputs"));
  }
  if (expect.memory !== undefined) {
    diffs.push(...deepMatch(actual.memory, expect.memory, tol, "memory"));
  }
  return diffs;
}

async function runWithAdapter(adapterPath, filterSuite) {
  const absPath = path.resolve(process.cwd(), adapterPath);
  const mod = await import(pathToFileURL(absPath).href);
  const createAdapter = mod.createAdapter || mod.default;
  if (typeof createAdapter !== "function") {
    console.error(`Adapter module "${adapterPath}" must export createAdapter() or default factory function.`);
    process.exit(1);
  }

  const adapter = await createAdapter();
  const suites = loadSuites(filterSuite);
  if (suites.length === 0) {
    console.error(`No suite matched filter "${filterSuite}".`);
    process.exit(1);
  }

  let passed = 0;
  let failed = 0;

  for (const { data } of suites) {
    console.log(`\nSuite: ${data.suiteId} — ${data.title}`);
    for (const tc of data.cases) {
      try {
        adapter.resetAll();
        if (tc.setup) adapter.applySetup(tc.setup);
        adapter.setMode(tc.mode);
        const actual = await adapter.execute(tc);
        const diffs = compareResult(actual, tc.expect);
        if (diffs.length === 0) {
          passed++;
          console.log(`  [PASS] ${tc.id}: ${tc.description}`);
        } else {
          failed++;
          console.log(`  [FAIL] ${tc.id}: ${tc.description}`);
          for (const d of diffs) console.log(`         - ${d}`);
        }
      } catch (err) {
        failed++;
        console.log(`  [FAIL] ${tc.id}: uncaught exception: ${err.message}`);
      }
    }
  }

  console.log(`\n=== Summary: ${passed} passed, ${failed} failed, ${passed + failed} total ===`);
  if (failed > 0) process.exit(1);
}

const args = parseArgs(process.argv.slice(2));
if (args.validate) {
  validateDataAndSuites();
} else if (args.adapter) {
  await runWithAdapter(args.adapter, args.suite);
} else {
  console.log("Run with --validate to verify test suite integrity, or --adapter <file.mjs> to test an emulator.");
  process.exit(1);
}
