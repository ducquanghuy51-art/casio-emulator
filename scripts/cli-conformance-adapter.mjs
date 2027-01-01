/**
 * Node.js Conformance Test Adapter backed by the native Rust `casio-cli --json-rpc` binary.
 *
 * Usage:
 *   node tests/conformance/runner.mjs --adapter ./scripts/cli-conformance-adapter.mjs --suite 01-precedence-and-arithmetic
 */

import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import readline from "node:readline";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "..");

function resolveCliBinary() {
  const releaseBin = path.join(REPO_ROOT, "target/release/casio-cli");
  const debugBin = path.join(REPO_ROOT, "target/debug/casio-cli");
  if (fs.existsSync(releaseBin)) return releaseBin;
  if (fs.existsSync(debugBin)) return debugBin;
  throw new Error(
    "casio-cli binary not found. Run `cargo build -p casio-cli` or `cargo build --release -p casio-cli` first."
  );
}

export async function createAdapter() {
  const binPath = resolveCliBinary();
  const child = spawn(binPath, ["--json-rpc"], {
    stdio: ["pipe", "pipe", "inherit"],
  });

  const rl = readline.createInterface({ input: child.stdout });
  const pending = [];

  const setIdle = () => {
    child.stdout.unref();
    child.stdin.unref();
    child.unref();
  };
  const setActive = () => {
    child.ref();
    child.stdout.ref();
  };
  setIdle();

  rl.on("line", (line) => {
    const resolve = pending.shift();
    if (pending.length === 0) setIdle();
    if (resolve) resolve(JSON.parse(line));
  });

  function send(payload) {
    return new Promise((resolve, reject) => {
      if (child.killed) {
        reject(new Error("casio-cli process exited unexpectedly"));
        return;
      }
      setActive();
      pending.push(resolve);
      child.stdin.write(JSON.stringify(payload) + "\n");
    });
  }

  // Ensure subprocess exits cleanly when runner finishes
  process.on("exit", () => {
    if (!child.killed) child.kill();
  });

  // Queue state updates so synchronous resetAll/applySetup/setMode execute in strict order before execute()
  let opChain = Promise.resolve();
  const enqueue = (payload) => {
    opChain = opChain.then(() => send(payload));
    return opChain;
  };

  return {
    resetAll() {
      enqueue({ cmd: "reset_all" });
    },
    applySetup(setup) {
      enqueue({ cmd: "apply_setup", setup });
    },
    setMode(mode) {
      enqueue({ cmd: "set_mode", mode });
    },
    async execute(testCase) {
      return enqueue({ cmd: "execute_conformance", testCase });
    },
  };
}
