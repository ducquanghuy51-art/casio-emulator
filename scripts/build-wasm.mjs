#!/usr/bin/env node
/**
 * Builds `crates/casio-wasm` for `wasm32-unknown-unknown` using `[profile.wasm-release]`,
 * tries `wasm-opt -Oz` when available (kept only if the gzip gets smaller), copies the binary to
 * `packages/web-sdk/dist/casio_wasm.wasm`, and verifies Gate G7 footprint (< 250 KB gzip/brotli).
 */

import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "..");
const RAW_WASM = path.join(
  REPO_ROOT,
  "target/wasm32-unknown-unknown/wasm-release/casio_wasm.wasm"
);
const DIST_DIR = path.join(REPO_ROOT, "packages/web-sdk/dist");
const DIST_WASM = path.join(DIST_DIR, "casio_wasm.wasm");
const BUDGET_KB = 250; // DES-001 §6.1
const MAX_COMPRESSED_BYTES = BUDGET_KB * 1024;

function run(cmd, args, opts = {}) {
  return execFileSync(cmd, args, {
    cwd: REPO_ROOT,
    stdio: "inherit",
    ...opts,
  });
}

function tryWasmOpt(src, dst) {
  try {
    execFileSync("wasm-opt", ["--version"], { stdio: "ignore" });
  } catch {
    return { used: false, reason: "wasm-opt not installed" };
  }

  const featureFlagSets = [
    [
      "-Oz",
      "--strip-debug",
      "--strip-producers",
      "--enable-bulk-memory",
      "--enable-sign-ext",
      "--enable-mutable-globals",
      "--enable-nontrapping-float-to-int",
      "--enable-reference-types",
      "--enable-multivalue",
      src,
      "-o",
      dst,
    ],
    [
      "-Oz",
      "--strip-debug",
      "--enable-bulk-memory",
      "--enable-sign-ext",
      "--enable-mutable-globals",
      "--enable-nontrapping-float-to-int",
      src,
      "-o",
      dst,
    ],
    ["-Oz", src, "-o", dst],
  ];

  for (const flags of featureFlagSets) {
    try {
      execFileSync("wasm-opt", flags, { cwd: REPO_ROOT, stdio: "pipe" });
      return { used: true, reason: flags.slice(0, -3).join(" ") };
    } catch {
      // Try next flag set
    }
  }
  return { used: false, reason: "wasm-opt incompatible with rustc wasm features" };
}

function main() {
  console.log("[build-wasm] Compiling casio-wasm (wasm32-unknown-unknown, profile=wasm-release)...");
  run("cargo", [
    "build",
    "-p",
    "casio-wasm",
    "--target",
    "wasm32-unknown-unknown",
    "--profile",
    "wasm-release",
  ]);

  if (!fs.existsSync(RAW_WASM)) {
    throw new Error(`Expected WASM output missing: ${RAW_WASM}`);
  }

  fs.mkdirSync(DIST_DIR, { recursive: true });
  const rawBytes = fs.readFileSync(RAW_WASM);
  const gzipSize = (bytes) => zlib.gzipSync(bytes, { level: 9 }).length;
  let opt = tryWasmOpt(RAW_WASM, DIST_WASM);
  if (opt.used && gzipSize(fs.readFileSync(DIST_WASM)) >= gzipSize(rawBytes)) {
    opt = { used: false, reason: "wasm-opt did not make the gzip smaller" };
  }
  if (!opt.used) {
    fs.copyFileSync(RAW_WASM, DIST_WASM);
    console.log(`[build-wasm] Copied raw rustc WASM (${opt.reason})`);
  } else {
    console.log(`[build-wasm] Optimized with wasm-opt (${opt.reason})`);
  }

  const finalBytes = fs.readFileSync(DIST_WASM);
  const gzipBytes = zlib.gzipSync(finalBytes, { level: 9 });
  const brotliBytes = zlib.brotliCompressSync(finalBytes, {
    params: { [zlib.constants.BROTLI_PARAM_QUALITY]: 11 },
  });

  const kb = (n) => `${(n / 1024).toFixed(2)} KB (${n} bytes)`;
  console.log(`[build-wasm] Output: ${path.relative(REPO_ROOT, DIST_WASM)}`);
  console.log(`[build-wasm]   rustc raw : ${kb(rawBytes.length)}`);
  console.log(`[build-wasm]   final raw : ${kb(finalBytes.length)}`);
  console.log(`[build-wasm]   gzip -9   : ${kb(gzipBytes.length)}  (budget < ${BUDGET_KB} KB)`);
  console.log(`[build-wasm]   brotli -11: ${kb(brotliBytes.length)}  (budget < ${BUDGET_KB} KB)`);

  if (gzipBytes.length >= MAX_COMPRESSED_BYTES) {
    console.error(
      `[FAIL] WASM gzip size ${gzipBytes.length} exceeds Gate G7 budget (${MAX_COMPRESSED_BYTES} bytes)`
    );
    process.exit(1);
  }
  if (brotliBytes.length >= MAX_COMPRESSED_BYTES) {
    console.error(
      `[FAIL] WASM brotli size ${brotliBytes.length} exceeds Gate G7 budget (${MAX_COMPRESSED_BYTES} bytes)`
    );
    process.exit(1);
  }
  console.log(`[PASS] Gate G7 WASM footprint budget satisfied (< ${BUDGET_KB} KB).`);
}

main();
