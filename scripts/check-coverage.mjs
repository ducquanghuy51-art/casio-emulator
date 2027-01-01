#!/usr/bin/env node
/**
 * Gate G2 Code Coverage Measurement using built-in rustc `-C instrument-coverage`
 * + `llvm-tools-preview` (`llvm-profdata` & `llvm-cov`) — 100% offline, zero crates.io deps.
 */

import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "..");
const COV_DIR = path.join(REPO_ROOT, "target/cov-build");
const PROFRAW_DIR = path.join(COV_DIR, "profraw");
const PROFDATA = path.join(COV_DIR, "casio.profdata");

function findLlvmBin(name) {
  const sysroot = execFileSync("rustc", ["--print", "sysroot"], { encoding: "utf8" }).trim();
  const libDir = path.join(sysroot, "lib/rustlib");
  for (const entry of fs.readdirSync(libDir)) {
    const cand = path.join(libDir, entry, "bin", name);
    if (fs.existsSync(cand)) return cand;
  }
  throw new Error(`Could not locate ${name} in rustc sysroot (${sysroot}). Run: rustup component add llvm-tools-preview`);
}

function listTestBinaries(depsDir) {
  if (!fs.existsSync(depsDir)) return [];
  const bins = [];
  for (const f of fs.readdirSync(depsDir)) {
    if (f.includes(".")) continue;
    const full = path.join(depsDir, f);
    const st = fs.statSync(full);
    if (st.isFile() && (st.mode & 0o111) !== 0) {
      bins.push(full);
    }
  }
  return bins;
}

function pct(covered, count) {
  if (count === 0) return 100.0;
  return (covered / count) * 100.0;
}

function main() {
  const enforce = process.argv.includes("--enforce");
  const llvmProfdata = findLlvmBin("llvm-profdata");
  const llvmCov = findLlvmBin("llvm-cov");

  fs.rmSync(PROFRAW_DIR, { recursive: true, force: true });
  fs.mkdirSync(PROFRAW_DIR, { recursive: true });

  console.log("[coverage] Running instrumented cargo test -p casio-core...");
  execFileSync(
    "cargo",
    ["test", "-p", "casio-core", "--target-dir", COV_DIR],
    {
      cwd: REPO_ROOT,
      stdio: "inherit",
      env: {
        ...process.env,
        RUSTFLAGS: "-C instrument-coverage",
        LLVM_PROFILE_FILE: path.join(PROFRAW_DIR, "casio-%p-%m.profraw"),
      },
    }
  );

  const profraws = fs
    .readdirSync(PROFRAW_DIR)
    .filter((f) => f.endsWith(".profraw"))
    .map((f) => path.join(PROFRAW_DIR, f));
  if (profraws.length === 0) {
    throw new Error("No .profraw files generated");
  }

  execFileSync(llvmProfdata, ["merge", "-sparse", ...profraws, "-o", PROFDATA], {
    cwd: REPO_ROOT,
    stdio: "inherit",
  });

  // Collect test executables across both debug/deps and debug/build (if any)
  const depsDir = path.join(COV_DIR, "debug/deps");
  let bins = listTestBinaries(depsDir);
  if (bins.length === 0) {
    // Rust 1.100+ places test executables under debug/build/<pkg>/<hash>/out/
    const walk = (dir) => {
      if (!fs.existsSync(dir)) return;
      for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
        const full = path.join(dir, entry.name);
        if (entry.isDirectory()) walk(full);
        else if (
          entry.isFile() &&
          !entry.name.includes(".") &&
          (fs.statSync(full).mode & 0o111) !== 0 &&
          !entry.name.startsWith("build-script-")
        ) {
          bins.push(full);
        }
      }
    };
    walk(path.join(COV_DIR, "debug/build/casio-core"));
  }
  if (bins.length === 0) {
    throw new Error(`No instrumented test binaries found under ${COV_DIR}/debug`);
  }

  const covArgs = [
    "export",
    "--summary-only",
    `--instr-profile=${PROFDATA}`,
    "--ignore-filename-regex=(/.cargo/|/rustc/|/tests/|/examples/|ssot_generated\\.rs)",
    bins[0],
    ...bins.slice(1).flatMap((b) => ["--object", b]),
  ];
  const rawJson = execFileSync(llvmCov, covArgs, {
    cwd: REPO_ROOT,
    encoding: "utf8",
    maxBuffer: 32 * 1024 * 1024,
  });
  const data = JSON.parse(rawJson);
  const files = data.data[0].files;

  const corePrefix = path.join(REPO_ROOT, "crates/casio-core/src") + path.sep;
  const groups = new Map();
  const addTo = (key, f) => {
    if (!groups.has(key)) {
      groups.set(key, { linesCov: 0, linesTot: 0, regCov: 0, regTot: 0 });
    }
    const g = groups.get(key);
    g.linesCov += f.summary.lines.covered;
    g.linesTot += f.summary.lines.count;
    g.regCov += f.summary.regions.covered;
    g.regTot += f.summary.regions.count;
  };

  const fileRows = [];
  for (const f of files) {
    if (!f.filename.startsWith(corePrefix)) continue;
    const rel = f.filename.slice(corePrefix.length);
    const mod = rel.includes(path.sep) ? rel.split(path.sep)[0] + "/" : "(root)";
    addTo("TOTAL", f);
    addTo(mod, f);
    fileRows.push({
      rel,
      linesPct: pct(f.summary.lines.covered, f.summary.lines.count),
      regPct: pct(f.summary.regions.covered, f.summary.regions.count),
      linesCov: f.summary.lines.covered,
      linesTot: f.summary.lines.count,
    });
  }

  console.log("\n=== Gate G2 Code Coverage Summary (`crates/casio-core/src/`) ===");
  console.log(
    `${"Module".padEnd(18)} ${"Lines".padStart(18)} ${"Line %".padStart(10)} ${"Region %".padStart(10)}`
  );
  console.log("-".repeat(60));
  for (const key of Array.from(groups.keys()).sort((a, b) =>
    a === "TOTAL" ? 1 : b === "TOTAL" ? -1 : a.localeCompare(b)
  )) {
    const g = groups.get(key);
    console.log(
      `${key.padEnd(18)} ${`${g.linesCov}/${g.linesTot}`.padStart(18)} ${pct(g.linesCov, g.linesTot)
        .toFixed(2)
        .padStart(9)}% ${pct(g.regCov, g.regTot).toFixed(2).padStart(9)}%`
    );
  }

  fileRows.sort((a, b) => a.linesPct - b.linesPct);
  console.log("\nLowest-coverage files (top 10):");
  for (const r of fileRows.slice(0, 10)) {
    console.log(
      `  ${r.rel.padEnd(36)} ${`${r.linesCov}/${r.linesTot}`.padStart(12)}  ${r.linesPct
        .toFixed(2)
        .padStart(6)}% lines  ${r.regPct.toFixed(2).padStart(6)}% regions`
    );
  }

  if (enforce) {
    const kernel = groups.get("kernel/");
    const parser = groups.get("parser/");
    const total = groups.get("TOTAL");
    const checks = [
      ["kernel/ lines", pct(kernel.linesCov, kernel.linesTot), 95],
      ["kernel/ regions", pct(kernel.regCov, kernel.regTot), 90],
      ["parser/ lines", pct(parser.linesCov, parser.linesTot), 95],
      ["parser/ regions", pct(parser.regCov, parser.regTot), 90],
      ["casio-core/src TOTAL lines", pct(total.linesCov, total.linesTot), 90],
    ];
    let failed = false;
    for (const [label, val, min] of checks) {
      if (val < min) {
        console.error(`[FAIL] Coverage gate: ${label} = ${val.toFixed(2)}% < ${min}%`);
        failed = true;
      }
    }
    if (failed) process.exit(1);
    console.log("\n[PASS] All Gate G2 coverage thresholds satisfied!");
  }
}

main();
