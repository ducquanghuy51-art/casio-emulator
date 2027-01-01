#!/usr/bin/env node
/**
 * Gate P3: Standalone Component Workbench Smoke Test (DES-004 §5)
 *
 * 1. Launches real headless Chrome against `tools/workbench/index.html?smoke=1`
 *    to verify every LCD, Faceplate, and Shell plugin mounts, interacts, and destroys
 *    cleanly in complete isolation (0 cross-plugin dependencies, 0 runtime errors).
 * 2. Runs standalone Node smoke checks for every Backend plugin (`rust-wasm-v1`, `js-preview-v1`)
 *    with 0 browser/UI dependency.
 */

import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { fileURLToPath } from "node:url";

import { assertBackendContract, validateDisplayFrame } from "../packages/contracts/src/index.mjs";
import { createBackend as createWasmBackend } from "../models/casio-fx580vnx/backends/rust-wasm-v1/index.mjs";
import { createBackend as createJsBackend } from "../models/casio-fx580vnx/backends/js-preview-v1/index.mjs";

const execFileAsync = promisify(execFile);
const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "..");

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".mjs": "application/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".wasm": "application/wasm",
};

function startServer() {
  return new Promise((resolve, reject) => {
    const server = http.createServer((req, res) => {
      const urlPath = decodeURIComponent((req.url || "/").split("?")[0]);
      const safePath = path.normalize(urlPath).replace(/^(\.\.(\/|\\|$))+/, "");
      const filePath = path.join(REPO_ROOT, safePath);
      fs.readFile(filePath, (err, data) => {
        if (err) {
          res.writeHead(404);
          res.end();
          return;
        }
        res.writeHead(200, {
          "Content-Type": MIME[path.extname(filePath)] || "application/octet-stream",
        });
        res.end(data);
      });
    });
    server.on("error", reject);
    server.listen(0, "127.0.0.1", () => resolve({ server, port: server.address().port }));
  });
}

function findChrome() {
  for (const p of ["/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser"]) {
    if (fs.existsSync(p)) return p;
  }
  throw new Error("No headless Chrome binary found for Gate P3 workbench smoke test");
}

async function runBackendSmokeChecks() {
  const checks = [];
  for (const [id, factory] of [
    ["casio-fx580vnx/backend/rust-wasm-v1", createWasmBackend],
    ["casio-fx580vnx/backend/js-preview-v1", createJsBackend],
  ]) {
    const b = await factory();
    assertBackendContract(b, id);
    await b.pressKey("KEY_6");
    await b.pressKey("KEY_MUL");
    await b.pressKey("KEY_7");
    const frame = await b.pressKey("KEY_EQ");
    const okFrame = validateDisplayFrame(frame).ok && frame.display === "42";
    await b.dispose();
    checks.push({
      name: `backend:${id}`,
      ok: okFrame,
      detail: `6×7=${frame.display}, validFrame=${validateDisplayFrame(frame).ok}`,
    });
  }
  return checks;
}

async function main() {
  const backendChecks = await runBackendSmokeChecks();
  const { server, port } = await startServer();
  const chrome = findChrome();

  let domHtml = "";
  try {
    const url = `http://127.0.0.1:${port}/tools/workbench/index.html?smoke=1`;
    const { stdout } = await execFileAsync(
      chrome,
      [
        "--headless=new",
        "--no-sandbox",
        "--disable-gpu",
        "--disable-dev-shm-usage",
        "--virtual-time-budget=5000",
        "--dump-dom",
        url,
      ],
      { maxBuffer: 16 * 1024 * 1024 }
    );
    domHtml = stdout;
  } finally {
    server.close();
  }

  const m = domHtml.match(/<script id="p3-smoke-result" type="application\/json">([\s\S]*?)<\/script>/);
  if (!m) {
    console.error("[Gate P3] FAIL — workbench did not emit #p3-smoke-result JSON");
    process.exit(1);
  }

  const uiResult = JSON.parse(m[1]);
  const allChecks = [...backendChecks, ...uiResult.checks];
  const failures = allChecks.filter((c) => !c.ok);

  for (const c of allChecks) {
    console.log(`  [${c.ok ? "PASS" : "FAIL"}] ${c.name} (${c.detail})`);
  }

  if (!uiResult.ok || failures.length > 0) {
    console.error(`[Gate P3] FAIL — ${failures.length} check(s) failed`);
    for (const e of uiResult.errors || []) console.error(`  - ${e}`);
    process.exit(1);
  }

  console.log(`[Gate P3] PASS — ${allChecks.length}/${allChecks.length} isolated plugin smoke checks succeeded.`);
}

main().catch((err) => {
  console.error("[Gate P3] ERROR:", err);
  process.exit(1);
});
