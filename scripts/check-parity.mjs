#!/usr/bin/env node
/**
 * Gate G7 Cross-Target Bit-for-Bit Parity Checker (Native CLI vs WebAssembly).
 *
 * Executes every Conformance test case (`tests/conformance/suites/*.json`) AND
 * every Golden Keystroke scenario (`casio-fx580vnx-kb/05-golden-tests/*.json`)
 * on BOTH:
 *   1. Native Rust (`target/release/casio-cli --json-rpc`)
 *   2. WebAssembly (`packages/web-sdk/dist/casio_wasm.wasm`)
 *
 * Asserts 100% byte-for-byte identical UTF-8 JSON output for every single case
 * and reports Gate G7 full-suite execution latency (Native < 100 ms, WASM < 500 ms).
 */

import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { performance } from "node:perf_hooks";
import readline from "node:readline";
import { fileURLToPath } from "node:url";

import { CasioEmulator } from "../packages/web-sdk/src/index.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "..");
const SUITES_DIR = path.join(REPO_ROOT, "tests/conformance/suites");
const GOLDEN_DIR = path.join(REPO_ROOT, "casio-fx580vnx-kb/05-golden-tests");
const CLI_BIN = path.join(REPO_ROOT, "target/release/casio-cli");

function createNativeRawClient() {
  if (!fs.existsSync(CLI_BIN)) {
    throw new Error(`Native casio-cli missing at ${CLI_BIN}. Run cargo build --release -p casio-cli.`);
  }
  const child = spawn(CLI_BIN, ["--json-rpc"], { stdio: ["pipe", "pipe", "inherit"] });
  const rl = readline.createInterface({ input: child.stdout });
  const queue = [];
  rl.on("line", (line) => {
    const resolve = queue.shift();
    if (resolve) resolve(line);
  });

  const sendRaw = (jsonStr) =>
    new Promise((resolve) => {
      queue.push(resolve);
      child.stdin.write(jsonStr + "\n");
    });

  return {
    sendRaw,
    close() {
      child.stdin.end();
      child.kill();
    },
  };
}

function loadAllConformanceCases() {
  const files = fs
    .readdirSync(SUITES_DIR)
    .filter((f) => f.endsWith(".json"))
    .sort();
  const cases = [];
  for (const f of files) {
    const suite = JSON.parse(fs.readFileSync(path.join(SUITES_DIR, f), "utf8"));
    for (const tc of suite.cases) {
      cases.push({ suiteId: suite.suiteId, tc });
    }
  }
  return cases;
}

function loadAllGoldenCases() {
  const files = fs
    .readdirSync(GOLDEN_DIR)
    .filter((f) => f.endsWith(".json"))
    .sort();
  const cases = [];
  for (const f of files) {
    const suite = JSON.parse(fs.readFileSync(path.join(GOLDEN_DIR, f), "utf8"));
    for (const tc of suite.tests) {
      cases.push({ suiteName: suite.suite_name, tc });
    }
  }
  return cases;
}

async function main() {
  const confCases = loadAllConformanceCases();
  const goldenCases = loadAllGoldenCases();

  const nativeClient = createNativeRawClient();
  const wasmEmu = await CasioEmulator.create();

  let confMatched = 0;
  let goldenMatched = 0;
  const mismatches = [];

  // Warmup 1 ping on both targets
  const pingReq = JSON.stringify({ cmd: "ping" });
  const pingNative = await nativeClient.sendRaw(pingReq);
  const pingWasm = wasmEmu.dispatchRaw(pingReq);
  if (pingNative !== pingWasm) {
    mismatches.push({ id: "PING", native: pingNative, wasm: pingWasm });
  }

  let nativeMs = 0;
  let wasmMs = 0;

  try {
    // 1. Conformance suites parity
    for (const { tc } of confCases) {
      const cmds = [JSON.stringify({ cmd: "reset_all" })];
      if (tc.setup) cmds.push(JSON.stringify({ cmd: "apply_setup", setup: tc.setup }));
      cmds.push(JSON.stringify({ cmd: "set_mode", mode: tc.mode }));
      cmds.push(JSON.stringify({ cmd: "execute_conformance", testCase: tc }));

      const tN0 = performance.now();
      let nativeOut = "";
      for (const c of cmds) nativeOut = await nativeClient.sendRaw(c);
      nativeMs += performance.now() - tN0;

      const tW0 = performance.now();
      let wasmOut = "";
      for (const c of cmds) wasmOut = wasmEmu.dispatchRaw(c);
      wasmMs += performance.now() - tW0;

      if (nativeOut === wasmOut) {
        confMatched++;
      } else {
        mismatches.push({ id: tc.id, native: nativeOut, wasm: wasmOut });
      }
    }

    // 2. Golden keystroke suites parity
    for (const { tc } of goldenCases) {
      const setup = {};
      if (tc.preconditions.angle_unit) setup.angle_unit = tc.preconditions.angle_unit;
      if (tc.preconditions.io_format) setup.io_format = tc.preconditions.io_format;
      if (tc.preconditions.extra_setup) Object.assign(setup, tc.preconditions.extra_setup);

      const cmds = [
        JSON.stringify({ cmd: "reset_all" }),
        JSON.stringify({ cmd: "apply_setup", setup }),
        JSON.stringify({ cmd: "set_mode", mode: tc.preconditions.mode }),
        JSON.stringify({ cmd: "run_keystrokes", keystrokes: tc.keystrokes }),
      ];

      const tN0 = performance.now();
      let nativeOut = "";
      for (const c of cmds) nativeOut = await nativeClient.sendRaw(c);
      nativeMs += performance.now() - tN0;

      const tW0 = performance.now();
      let wasmOut = "";
      for (const c of cmds) wasmOut = wasmEmu.dispatchRaw(c);
      wasmMs += performance.now() - tW0;

      if (nativeOut === wasmOut) {
        goldenMatched++;
      } else {
        mismatches.push({ id: tc.test_id, native: nativeOut, wasm: wasmOut });
      }
    }
  } finally {
    nativeClient.close();
    wasmEmu.dispose();
  }

  console.log("=== Gate G7 Native <-> WASM Bit-for-Bit Parity Report ===");
  console.log(`  Conformance parity : ${confMatched}/${confCases.length}`);
  console.log(`  Golden parity      : ${goldenMatched}/${goldenCases.length}`);
  console.log(`  Total exact matches: ${confMatched + goldenMatched}/${confCases.length + goldenCases.length}`);
  console.log(`  Native IPC time    : ${nativeMs.toFixed(2)} ms`);
  console.log(`  WASM in-proc time  : ${wasmMs.toFixed(2)} ms  (Gate G7 budget < 500 ms)`);

  if (mismatches.length > 0) {
    console.error(`\n[FAIL] ${mismatches.length} bit-for-bit parity mismatch(es):`);
    for (const m of mismatches.slice(0, 10)) {
      console.error(`  Case ${m.id}:`);
      console.error(`    Native: ${m.native}`);
      console.error(`    WASM  : ${m.wasm}`);
    }
    process.exit(1);
  }

  if (wasmMs >= 500) {
    console.error(`[FAIL] WASM full-suite runtime ${wasmMs.toFixed(2)} ms exceeds 500 ms Gate G7 budget`);
    process.exit(1);
  }

  console.log("[PASS] 100% bit-for-bit parity verified across Native and WebAssembly!");
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
