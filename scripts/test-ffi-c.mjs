#!/usr/bin/env node
/**
 * Builds `casio-ffi` (`cdylib` + `staticlib`), compiles `crates/casio-ffi/tests/smoke_test.c`
 * against BOTH `libcasio_ffi.so` (dynamic) and `libcasio_ffi.a` (static) with `gcc`,
 * and runs memory-safety verification via `valgrind` (or ASan fallback).
 */

import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "..");
const INCLUDE_DIR = path.join(REPO_ROOT, "crates/casio-ffi/include");
const SMOKE_SRC = path.join(REPO_ROOT, "crates/casio-ffi/tests/smoke_test.c");
const TARGET_RELEASE = path.join(REPO_ROOT, "target/release");
const OUT_DIR = path.join(REPO_ROOT, "target/ffi-smoke");

function run(cmd, args, env = process.env) {
  return execFileSync(cmd, args, {
    cwd: REPO_ROOT,
    stdio: "inherit",
    env,
  });
}

function hasCommand(cmd) {
  try {
    execFileSync(cmd, ["--version"], { stdio: "ignore" });
    return true;
  } catch {
    return false;
  }
}

function main() {
  console.log("[test-ffi-c] Building casio-ffi (release: cdylib + staticlib)...");
  run("cargo", ["build", "--release", "-p", "casio-ffi"]);

  fs.mkdirSync(OUT_DIR, { recursive: true });
  const dynBin = path.join(OUT_DIR, "smoke_cdylib");
  const staticBin = path.join(OUT_DIR, "smoke_staticlib");
  const staticLib = path.join(TARGET_RELEASE, "libcasio_ffi.a");

  console.log("[test-ffi-c] Compiling C smoke test against libcasio_ffi.so (cdylib)...");
  run("gcc", [
    "-Wall",
    "-Wextra",
    "-Werror",
    "-std=c11",
    `-I${INCLUDE_DIR}`,
    SMOKE_SRC,
    `-L${TARGET_RELEASE}`,
    "-lcasio_ffi",
    `-Wl,-rpath,${TARGET_RELEASE}`,
    "-o",
    dynBin,
  ]);

  console.log("[test-ffi-c] Compiling C smoke test against libcasio_ffi.a (staticlib)...");
  run("gcc", [
    "-Wall",
    "-Wextra",
    "-Werror",
    "-std=c11",
    `-I${INCLUDE_DIR}`,
    SMOKE_SRC,
    staticLib,
    "-lpthread",
    "-ldl",
    "-lm",
    "-o",
    staticBin,
  ]);

  console.log("[test-ffi-c] Running cdylib smoke test...");
  run(dynBin, []);

  console.log("[test-ffi-c] Running staticlib smoke test...");
  run(staticBin, []);

  if (hasCommand("valgrind")) {
    console.log("[test-ffi-c] Running Valgrind leak check on cdylib smoke test...");
    run("valgrind", [
      "--leak-check=full",
      "--show-leak-kinds=definite,indirect",
      "--errors-for-leak-kinds=definite,indirect",
      "--error-exitcode=1",
      "--quiet",
      dynBin,
    ]);
    console.log("[test-ffi-c] Running Valgrind leak check on staticlib smoke test...");
    run("valgrind", [
      "--leak-check=full",
      "--show-leak-kinds=definite,indirect",
      "--errors-for-leak-kinds=definite,indirect",
      "--error-exitcode=1",
      "--quiet",
      staticBin,
    ]);
    console.log("[PASS] Valgrind reported 0 crashes and 0 definite/indirect memory leaks.");
  } else {
    console.log("[test-ffi-c] Valgrind unavailable; running ASan smoke build...");
    const asanBin = path.join(OUT_DIR, "smoke_asan");
    run("gcc", [
      "-Wall",
      "-Wextra",
      "-Werror",
      "-std=c11",
      "-fsanitize=address",
      `-I${INCLUDE_DIR}`,
      SMOKE_SRC,
      `-L${TARGET_RELEASE}`,
      "-lcasio_ffi",
      `-Wl,-rpath,${TARGET_RELEASE}`,
      "-o",
      asanBin,
    ]);
    run(asanBin, []);
  }
}

main();
