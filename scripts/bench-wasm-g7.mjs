#!/usr/bin/env node
/**
 * Gate G7 WebAssembly Performance Budget Benchmark (DES-001 §6.1).
 *
 * Measures and enforces all WASM latency budgets in Node.js:
 *   - Engine init (`CasioEmulator.create` instance from compiled module): < 2 ms
 *   - Parse + Eval scientific expression: < 200 µs
 *   - Matrix 4x4 (Det, Inv) & Poly4: < 1 ms
 *   - Integral ∫, Derivative d/dx, SOLVE: < 5 ms
 *   - Table 45 rows: < 3 ms
 */

import fs from "node:fs";
import path from "node:path";
import { performance } from "node:perf_hooks";
import { fileURLToPath } from "node:url";

import { CasioEmulator } from "../packages/web-sdk/src/index.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "..");
const WASM_PATH = path.join(REPO_ROOT, "packages/web-sdk/dist/casio_wasm.wasm");

function bench(label, iters, budgetUs, fn) {
  const warmup = Math.max(5, Math.floor(iters / 10));
  for (let i = 0; i < warmup; i++) fn();
  const t0 = performance.now();
  for (let i = 0; i < iters; i++) fn();
  const avgUs = ((performance.now() - t0) * 1000) / iters;
  const ok = avgUs < budgetUs;
  const fmt =
    budgetUs >= 1000
      ? `${(avgUs / 1000).toFixed(3)} ms (budget < ${(budgetUs / 1000).toFixed(1)} ms)`
      : `${avgUs.toFixed(2)} µs (budget < ${budgetUs} µs)`;
  console.log(`  [${ok ? "PASS" : "FAIL"}] ${label.padEnd(38)} ${fmt}`);
  if (!ok) {
    throw new Error(`Gate G7 WASM budget exceeded for ${label}: ${fmt}`);
  }
}

async function main() {
  console.log("=== Gate G7 WebAssembly Performance Benchmark (DES-001 §6.1) ===");
  const wasmBytes = fs.readFileSync(WASM_PATH);
  const wasmModule = await WebAssembly.compile(wasmBytes);

  // 1. Engine instantiation cost (< 2 ms)
  const warmupInst = await CasioEmulator.create({ wasmModule });
  warmupInst.dispose();
  const initIters = 50;
  const tInit0 = performance.now();
  for (let i = 0; i < initIters; i++) {
    const inst = await CasioEmulator.create({ wasmModule });
    inst.dispose();
  }
  const initUs = ((performance.now() - tInit0) * 1000) / initIters;
  const initOk = initUs < 2000;
  console.log(
    `  [${initOk ? "PASS" : "FAIL"}] ${"WASM engine init".padEnd(38)} ${(initUs / 1000).toFixed(3)} ms (budget < 2.0 ms)`
  );
  if (!initOk) throw new Error(`WASM init exceeded 2 ms: ${initUs} µs`);

  const emu = await CasioEmulator.create({ wasmModule });

  try {
    // 2. Parse + Eval scientific expression (< 200 µs)
    emu.resetAll();
    const evalReq = JSON.stringify({
      cmd: "evaluate",
      expression: "sin(30)+2×(3+4)^2-√(2)",
    });
    bench("WASM Parse+Eval scientific expr", 1000, 200, () => {
      emu.dispatchRaw(evalReq);
    });

    // 3. Matrix 4x4 Det & Inv (< 1 ms)
    emu.resetAll();
    emu.setMode("Matrix");
    const matA = [
      [2, 1, 0, 3],
      [1, 4, 2, 1],
      [3, 0, 5, 2],
      [1, 2, 1, 6],
    ];
    const detReq = JSON.stringify({
      cmd: "execute_conformance",
      testCase: { input: { matrices: { MatA: matA }, expression: "Det(MatA)" } },
    });
    const invReq = JSON.stringify({
      cmd: "execute_conformance",
      testCase: { input: { matrices: { MatA: matA }, expression: "MatA^-1" } },
    });
    bench("WASM Matrix 4x4 Det", 500, 1000, () => {
      emu.dispatchRaw(detReq);
    });
    bench("WASM Matrix 4x4 Inv", 300, 1000, () => {
      emu.dispatchRaw(invReq);
    });

    // 4. Poly4 (< 1 ms)
    emu.resetAll();
    emu.setMode("Equation");
    const polyReq = JSON.stringify({
      cmd: "execute_conformance",
      testCase: {
        input: { eqnType: "Polynomial", degree: 4, coeffs: [1, 0, -5, 0, 4] },
      },
    });
    bench("WASM Polynomial Degree 4", 300, 1000, () => {
      emu.dispatchRaw(polyReq);
    });

    // 5. Integral, Derivative, SOLVE (< 5 ms)
    emu.resetAll();
    const intReq = JSON.stringify({ cmd: "evaluate", expression: "integrate(ln(x),1,e)" });
    const diffReq = JSON.stringify({ cmd: "evaluate", expression: "diff(sin(x),60)" });
    const solveReq = JSON.stringify({
      cmd: "execute_conformance",
      testCase: { input: { action: "solve", equation: "e^x=2", target: "x", seed: { x: 1 } } },
    });
    bench("WASM Integral ∫_1^e ln(x) dx", 100, 5000, () => {
      emu.dispatchRaw(intReq);
    });
    bench("WASM Derivative d/dx(sin(x))", 200, 5000, () => {
      emu.dispatchRaw(diffReq);
    });
    bench("WASM SOLVE e^x=2", 100, 5000, () => {
      emu.dispatchRaw(solveReq);
    });

    // 6. Table 45 rows (< 3 ms)
    emu.resetAll();
    emu.applySetup({ tableMode: "f(x)" });
    emu.setMode("Table");
    const tblReq = JSON.stringify({
      cmd: "execute_conformance",
      testCase: { input: { f: "x^2+sin(x)", start: 0, end: 44, step: 1 } },
    });
    bench("WASM Table 45 rows", 100, 3000, () => {
      emu.dispatchRaw(tblReq);
    });
  } finally {
    emu.dispose();
  }

  console.log("[PASS] All WebAssembly Gate G7 performance budgets satisfied!");
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
