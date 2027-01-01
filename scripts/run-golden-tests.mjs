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

function extractLastNumber(s) {
  const m = s.match(/[-+]?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?(?!.*\d)/);
  return m ? Number(m[0]) : null;
}

function norm(s) {
  return s
    .replace(/\s+/g, "")
    .replace(/≈/g, "=")
    .replace(/Cựcđại/g, "LocalMax")
    .replace(/Cựctiểu/g, "LocalMin");
}

function screenMatches(actual, expected, tol) {
  if (actual === expected) return true;
  if (norm(actual) === norm(expected)) return true;
  const aNum = extractLastNumber(actual);
  const eNum = extractLastNumber(expected);
  if (aNum !== null && eNum !== null && approxEq(aNum, eNum, tol)) {
    const aKey = norm(actual).split("=")[0];
    const eKey = norm(expected).split("=")[0];
    if (aKey === eKey || (aKey.startsWith("x") && eKey.startsWith("x"))) return true;
  }
  return false;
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
        const diffs = [];

        if (exp.type === "error") {
          if (res.errorCode !== exp.expected_error) {
            diffs.push(`errorCode: expected "${exp.expected_error}", got ${JSON.stringify(res.errorCode)}`);
          }
        } else {
          if (res.errorCode) {
            diffs.push(`unexpected error "${res.errorCode}"`);
          }
          if (exp.display !== undefined && !screenMatches(res.display ?? "", exp.display, tol)) {
            diffs.push(`display: expected "${exp.display}", got "${res.display}"`);
          }
          if (exp.decimal !== undefined && !approxEq(res.decimal, exp.decimal, tol)) {
            diffs.push(`decimal: expected ${exp.decimal} (±${tol}), got ${res.decimal}`);
          }
          if (Array.isArray(exp.screens)) {
            const actualScreens = res.screens ?? [];
            if (actualScreens.length !== exp.screens.length) {
              diffs.push(`screens len: expected ${exp.screens.length}, got ${actualScreens.length} (${JSON.stringify(actualScreens)})`);
            } else {
              for (let i = 0; i < exp.screens.length; i++) {
                const e = exp.screens[i];
                const ok =
                  screenMatches(actualScreens[i], e, tol) ||
                  actualScreens.some((a) => screenMatches(a, e, tol));
                if (!ok) {
                  diffs.push(`screens[${i}]: expected "${e}", got ${JSON.stringify(actualScreens)}`);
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
