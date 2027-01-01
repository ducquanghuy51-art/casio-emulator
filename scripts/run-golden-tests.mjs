#!/usr/bin/env node
/**
 * Gate G4 Golden Keystroke Test Runner for Casio fx-580VN X.
 * Executes all 36 official keystroke scenarios in `casio-fx580vnx-kb/05-golden-tests/*.json`
 * through `casio-cli --json-rpc` (same JSON-RPC protocol used by C ABI FFI and WASM).
 */

import fs from "node:fs";
import path from "node:path";
import { spawn } from "node:child_process";
import readline from "node:readline";
import { fileURLToPath, pathToFileURL } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "..");
const GOLDEN_DIR = path.join(REPO_ROOT, "casio-fx580vnx-kb/05-golden-tests");
const BIN_PATH = path.join(REPO_ROOT, "target/release/casio-cli");

function parseArgs(argv) {
  let adapter = null;
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === "--adapter") adapter = argv[++i];
  }
  return { adapter };
}

function approxEq(a, b, tol = 1e-7) {
  if (!Number.isFinite(a) || !Number.isFinite(b)) return false;
  const scale = Math.max(1, Math.abs(b));
  return Math.abs(a - b) <= tol * scale || Math.abs(a - b) <= tol;
}

function extractAllNumbers(s) {
  const re = /[-+]?(?:\d+\.\d+|\d+|\.\d+)(?:[eE][-+]?\d+)?/g;
  const nums = [];
  let m;
  while ((m = re.exec(s)) !== null) {
    nums.push(Number(m[0]));
  }
  return nums;
}

function normTemplate(s, allowViLabels = false) {
  let out = s.replace(/\s+/g, "").replace(/≈/g, "=");
  if (allowViLabels) {
    out = out.replace(/Cựcđại/g, "LocalMax").replace(/Cựctiểu/g, "LocalMin");
  }
  return out.replace(/[-+]?(?:\d+\.\d+|\d+|\.\d+)(?:[eE][-+]?\d+)?/g, "#");
}

function assertCleanString(s, ctx, diffs) {
  if (typeof s !== "string") return;
  if (/(?:^|[^A-Za-z])(?:NaN|nan|Infinity|inf)(?:[^A-Za-z]|$)/.test(s)) {
    diffs.push(`${ctx}: forbidden NaN/Infinity in "${s}"`);
  }
  if (s.trim() === "-0") {
    diffs.push(`${ctx}: forbidden "-0" output`);
  }
}

function screenMatchesStrict(actual, expected, tol, isExtremaHwCheck = false) {
  if (actual === expected) return true;
  const aClean = actual.replace(/\s+/g, "");
  const eClean = expected.replace(/\s+/g, "");
  if (aClean === eClean) return true;

  const aTpl = normTemplate(actual, isExtremaHwCheck);
  const eTpl = normTemplate(expected, isExtremaHwCheck);
  const tplMatch =
    aTpl === eTpl ||
    (isExtremaHwCheck && aTpl.startsWith("x#=") && eTpl.startsWith("x#="));
  if (!tplMatch) return false;

  const aNums = extractAllNumbers(actual);
  const eNums = extractAllNumbers(expected);
  if (aNums.length !== eNums.length) return false;

  // For x1=, x2=, x3= in EQN_POLY3_EXTREMA_01, skip index #0 (root label number) when comparing unordered roots
  const startIdx = isExtremaHwCheck && aTpl.startsWith("x#=") ? 1 : 0;
  for (let i = startIdx; i < aNums.length; i++) {
    if (!approxEq(aNums[i], eNums[i], tol)) return false;
  }
  return true;
}

async function createDefaultCliGoldenAdapter() {
  const child = spawn(BIN_PATH, ["--json-rpc"], { stdio: ["pipe", "pipe", "inherit"] });
  const rl = readline.createInterface({ input: child.stdout });
  const queue = [];
  rl.on("line", (line) => {
    const resolve = queue.shift();
    if (resolve) resolve(JSON.parse(line));
  });
  const send = (obj) =>
    new Promise((resolve) => {
      queue.push(resolve);
      child.stdin.write(JSON.stringify(obj) + "\n");
    });

  return {
    resetAll: () => send({ cmd: "reset_all" }),
    applySetup: (setup) => send({ cmd: "apply_setup", setup }),
    setMode: (mode) => send({ cmd: "set_mode", mode }),
    runKeystrokes: (keystrokes) => send({ cmd: "run_keystrokes", keystrokes }),
    close: async () => {
      child.stdin.end();
      child.kill();
    },
  };
}

async function main() {
  const { adapter: adapterArg } = parseArgs(process.argv.slice(2));
  let adapter;
  if (adapterArg) {
    const resolved = path.resolve(process.cwd(), adapterArg);
    const mod = await import(pathToFileURL(resolved).href);
    const factory = mod.createGoldenAdapter || mod.createAdapter || mod.default;
    if (typeof factory !== "function") {
      throw new Error(`Golden adapter ${adapterArg} must export createGoldenAdapter()`);
    }
    adapter = await factory();
  } else {
    adapter = await createDefaultCliGoldenAdapter();
  }

  const files = fs
    .readdirSync(GOLDEN_DIR)
    .filter((f) => f.endsWith(".json"))
    .sort();

  let passed = 0;
  let failed = 0;

  try {
    for (const file of files) {
      const suite = JSON.parse(fs.readFileSync(path.join(GOLDEN_DIR, file), "utf8"));
      console.log(`\nGolden Suite: ${suite.suite_name} (${suite.tests.length} cases)`);
      for (const tc of suite.tests) {
        await adapter.resetAll();
        const setup = {};
        if (tc.preconditions.angle_unit) setup.angle_unit = tc.preconditions.angle_unit;
        if (tc.preconditions.io_format) setup.io_format = tc.preconditions.io_format;
        if (tc.preconditions.extra_setup) Object.assign(setup, tc.preconditions.extra_setup);
        await adapter.applySetup(setup);
        await adapter.setMode(tc.preconditions.mode);

        const res = await adapter.runKeystrokes(tc.keystrokes);
        const exp = tc.expected_output;
        const tol = exp.tolerance ?? 1e-7;
        const isExtremaHwCheck = tc.test_id === "EQN_POLY3_EXTREMA_01";
        const diffs = [];

        // Global output & display-frame hygiene assertions
        assertCleanString(res.display, "display", diffs);
        assertCleanString(res.inputLine, "inputLine", diffs);
        if (Array.isArray(res.screens)) {
          res.screens.forEach((s, idx) => assertCleanString(s, `screens[${idx}]`, diffs));
        }
        if (res.decimal !== undefined) {
          if (!Number.isFinite(res.decimal) || Object.is(res.decimal, -0)) {
            diffs.push(`decimal: non-finite or -0 (${res.decimal})`);
          }
        }
        if (!Array.isArray(res.indicators) || res.indicators.length === 0) {
          diffs.push(`indicators: expected non-empty array, got ${JSON.stringify(res.indicators)}`);
        }

        if (exp.type === "error") {
          if (res.errorCode !== exp.expected_error) {
            diffs.push(`errorCode: expected "${exp.expected_error}", got ${JSON.stringify(res.errorCode)}`);
          }
        } else {
          if (res.errorCode) {
            diffs.push(`unexpected error "${res.errorCode}"`);
          }
          if (exp.display !== undefined && !screenMatchesStrict(res.display ?? "", exp.display, tol, isExtremaHwCheck)) {
            diffs.push(`display: expected "${exp.display}", got "${res.display}"`);
          }
          if (exp.decimal !== undefined && !approxEq(res.decimal, exp.decimal, tol)) {
            diffs.push(`decimal: expected ${exp.decimal} (±${tol}), got ${res.decimal}`);
          }
          if (Array.isArray(exp.screens)) {
            const actualScreens = res.screens ?? [];
            if (actualScreens.length !== exp.screens.length) {
              diffs.push(`screens len: expected ${exp.screens.length}, got ${actualScreens.length} (${JSON.stringify(actualScreens)})`);
            } else if (!isExtremaHwCheck) {
              // Strict positional matching for all verified golden scenarios
              for (let i = 0; i < exp.screens.length; i++) {
                if (!screenMatchesStrict(actualScreens[i], exp.screens[i], tol, false)) {
                  diffs.push(`screens[${i}]: expected "${exp.screens[i]}", got "${actualScreens[i]}"`);
                }
              }
            } else {
              // Strict 1-to-1 bijective matching for EQN_POLY3_EXTREMA_01 (order NEEDS_HARDWARE_CHECK)
              const used = new Set();
              for (let i = 0; i < exp.screens.length; i++) {
                const e = exp.screens[i];
                const matchIdx = actualScreens.findIndex(
                  (a, j) => !used.has(j) && screenMatchesStrict(a, e, tol, true)
                );
                if (matchIdx === -1) {
                  diffs.push(`screens[${i}]: no unmatched screen matches "${e}" in ${JSON.stringify(actualScreens)}`);
                } else {
                  used.add(matchIdx);
                }
              }
            }
          }
        }

        if (diffs.length === 0) {
          passed++;
          console.log(`  [PASS] ${tc.test_id}: ${tc.description}`);
        } else {
          failed++;
          console.log(`  [FAIL] ${tc.test_id}: ${tc.description}`);
          for (const d of diffs) console.log(`         - ${d}`);
        }
      }
    }
  } finally {
    if (typeof adapter.close === "function") await adapter.close();
  }

  console.log(`\n=== Gate G4 Golden Summary: ${passed} passed, ${failed} failed, ${passed + failed} total ===`);
  if (failed > 0 || passed !== 36) process.exit(1);
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
