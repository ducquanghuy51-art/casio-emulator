#!/usr/bin/env node
/**
 * Gate P4: 3-Mode Publish & Tree-Shaking Audit (DES-004 §5)
 *
 * 1. Builds all 3 canonical publish targets (`single-config`, `multi-config`, `super-app`)
 *    into `dist/apps/<target-id>/`.
 * 2. Performs strict tree-shaking audit on built directories:
 *    - `fx580vnx-single-mobile` MUST contain 0 files and 0 text references to any excluded
 *      model or plugin (`emulator-clean`, `rune-armor`, `stn-math2d-svg`, `high-contrast-oled`,
 *      `js-preview-v1`, `desktop-studio`, `tablet-split`, `compact-widget`, `demo-scientific-lite`).
 *    - `fx580vnx-pro-studio` MUST contain 0 files and 0 text references to `demo-scientific-lite`.
 * 3. Boots all 3 built apps in real headless Chrome over HTTP (`?p4smoke=1`) and verifies:
 *    - `fx580vnx-single-mobile`: 0 `<select>` switchers, 50 keys, real Rust WASM `6×7=42`!
 *    - `fx580vnx-pro-studio`: 4 `<select>` switchers (0 model switcher), 50 keys, `6×7=42`!
 *    - `casio-super-app`: 5 `<select>` switchers, `6×7=42` on `casio-fx580vnx`, AND live
 *      model switch to `demo-scientific-lite` with 24 Nordic keys computing `8×9=72`!
 */

import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";

import { buildPublishTarget } from "../tools/build-target.mjs";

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

const TEXT_EXTS = new Set([".html", ".js", ".mjs", ".json", ".css", ".svg"]);

function scanForbiddenTokens(dirPath, forbiddenTokens) {
  const leaks = [];
  function walk(cur) {
    for (const entry of fs.readdirSync(cur, { withFileTypes: true })) {
      const abs = path.join(cur, entry.name);
      const rel = path.relative(dirPath, abs).split(path.sep).join("/");
      for (const tok of forbiddenTokens) {
        if (rel.includes(tok)) {
          leaks.push(`Forbidden path '${rel}' contains '${tok}'`);
        }
      }
      if (entry.isDirectory()) {
        walk(abs);
      } else if (TEXT_EXTS.has(path.extname(entry.name))) {
        const text = fs.readFileSync(abs, "utf8");
        for (const tok of forbiddenTokens) {
          if (text.includes(tok)) {
            leaks.push(`Forbidden reference to '${tok}' inside '${rel}'`);
          }
        }
      }
    }
  }
  walk(dirPath);
  return leaks;
}

function findChrome() {
  for (const p of ["/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser"]) {
    if (fs.existsSync(p)) return p;
  }
  throw new Error("No headless Chrome binary found for Gate P4");
}

async function runChromeSmoke(chrome, appDir, query = "p4smoke=1&keys=KEY_6,KEY_MUL,KEY_7,KEY_EQ") {
  let resolveReport;
  let rejectReport;
  const reportPromise = new Promise((res, rej) => {
    resolveReport = res;
    rejectReport = rej;
  });

  const server = http.createServer((req, res) => {
    const urlPath = decodeURIComponent((req.url || "/").split("?")[0]);
    if (req.method === "POST" && urlPath === "/__p4_report") {
      let body = "";
      req.on("data", (chunk) => (body += chunk));
      req.on("end", () => {
        res.writeHead(200, { "Content-Type": "application/json" });
        res.end('{"ok":true}');
        try {
          resolveReport(JSON.parse(body));
        } catch (err) {
          rejectReport(err);
        }
      });
      return;
    }
    const safePath = path.normalize(urlPath).replace(/^(\.\.(\/|\\|$))+/, "");
    const filePath = path.join(appDir, safePath === "/" ? "index.html" : safePath);
    fs.readFile(filePath, (err, data) => {
      if (err) {
        res.writeHead(404);
        res.end();
        return;
      }
      res.writeHead(200, { "Content-Type": MIME[path.extname(filePath)] || "application/octet-stream" });
      res.end(data);
    });
  });

  await new Promise((resolve, reject) => {
    server.on("error", reject);
    server.listen(0, "127.0.0.1", resolve);
  });
  const port = server.address().port;

  const child = spawn(
    chrome,
    [
      "--headless=new",
      "--no-sandbox",
      "--disable-gpu",
      "--disable-dev-shm-usage",
      "--remote-debugging-port=0",
      `http://127.0.0.1:${port}/index.html?${query}`,
    ],
    { stdio: "ignore" }
  );

  const timer = setTimeout(() => {
    rejectReport(new Error(`Timeout waiting for /__p4_report from ${appDir}`));
  }, 15000);

  try {
    return await reportPromise;
  } finally {
    clearTimeout(timer);
    child.kill("SIGKILL");
    server.close();
  }
}

async function main() {
  const errors = [];
  const targets = ["fx580vnx-single-mobile", "fx580vnx-pro-studio", "casio-super-app"];
  const built = {};

  // 1. Build all 3 targets
  for (const id of targets) {
    built[id] = buildPublishTarget(id, REPO_ROOT);
    console.log(
      `  [BUILD] ${id} (${built[id].mode}): files=${built[id].fileCount}, size=${(built[id].totalBytes / 1024).toFixed(1)} KB`
    );
  }

  // 2. Strict Tree-Shaking Audit
  const singleForbidden = [
    "emulator-clean",
    "rune-armor",
    "stn-pixel-exact-192x63",
    "stn-math2d-svg",
    "high-contrast-oled",
    "js-preview-v1",
    "desktop-studio",
    "tablet-split",
    "compact-widget",
    "demo-scientific-lite",
    "nordic-minimal",
    "mono-amber-160x48",
  ];
  const singleLeaks = scanForbiddenTokens(
    path.join(REPO_ROOT, "dist/apps/fx580vnx-single-mobile"),
    singleForbidden
  );
  if (singleLeaks.length > 0) {
    errors.push(...singleLeaks.map((l) => `[single-mobile tree-shake] ${l}`));
  } else {
    console.log("  [PASS] Tree-shaking fx580vnx-single-mobile: 0 excluded files, 0 forbidden references");
  }

  const proForbidden = ["demo-scientific-lite", "nordic-minimal", "mono-amber-160x48", "js-lite-v1"];
  const proLeaks = scanForbiddenTokens(
    path.join(REPO_ROOT, "dist/apps/fx580vnx-pro-studio"),
    proForbidden
  );
  if (proLeaks.length > 0) {
    errors.push(...proLeaks.map((l) => `[pro-studio tree-shake] ${l}`));
  } else {
    console.log("  [PASS] Tree-shaking fx580vnx-pro-studio: 0 cross-model files, 0 references to demo-scientific-lite");
  }

  // 3. Real Headless Chrome Boot & Interaction Check for ALL 3 built apps
  const chrome = findChrome();

  const singleSmoke = await runChromeSmoke(chrome, path.join(REPO_ROOT, "dist/apps/fx580vnx-single-mobile"));
  if (
    singleSmoke.error ||
    singleSmoke.selectCount !== 0 ||
    singleSmoke.initialKeys !== 50 ||
    singleSmoke.displayAfterCalc !== "42"
  ) {
    errors.push(`fx580vnx-single-mobile runtime check failed: ${JSON.stringify(singleSmoke)}`);
  } else {
    console.log(
      `  [PASS] Chrome runtime fx580vnx-single-mobile: switchers=${singleSmoke.selectCount}, keys=${singleSmoke.initialKeys}/50, WASM 6×7=${singleSmoke.displayAfterCalc}`
    );
  }

  const proSmoke = await runChromeSmoke(chrome, path.join(REPO_ROOT, "dist/apps/fx580vnx-pro-studio"));
  if (
    proSmoke.error ||
    proSmoke.selectCount !== 4 ||
    proSmoke.initialKeys !== 50 ||
    proSmoke.displayAfterCalc !== "42"
  ) {
    errors.push(`fx580vnx-pro-studio runtime check failed: ${JSON.stringify(proSmoke)}`);
  } else {
    console.log(
      `  [PASS] Chrome runtime fx580vnx-pro-studio: switchers=${proSmoke.selectCount} (0 model switcher), keys=${proSmoke.initialKeys}/50, WASM 6×7=${proSmoke.displayAfterCalc}`
    );
  }

  const superSmoke = await runChromeSmoke(
    chrome,
    path.join(REPO_ROOT, "dist/apps/casio-super-app"),
    "p4smoke=1&keys=KEY_6,KEY_MUL,KEY_7,KEY_EQ&altKeys=LITE_8,LITE_MUL,LITE_9,LITE_EQ"
  );
  if (
    superSmoke.error ||
    superSmoke.selectCount !== 5 ||
    superSmoke.initialKeys !== 50 ||
    superSmoke.displayAfterCalc !== "42" ||
    superSmoke.switchedModel !== "demo-scientific-lite" ||
    superSmoke.switchedKeys !== 24 ||
    superSmoke.switchedDisplay !== "72"
  ) {
    errors.push(`casio-super-app runtime check failed: ${JSON.stringify(superSmoke)}`);
  } else {
    console.log(
      `  [PASS] Chrome runtime casio-super-app: switchers=${superSmoke.selectCount}, fx-580VN X (50 keys, 6×7=${superSmoke.displayAfterCalc}) -> swapped live -> demo-scientific-lite (${superSmoke.switchedKeys} keys, 8×9=${superSmoke.switchedDisplay})`
    );
  }

  if (errors.length > 0) {
    console.error(`[Gate P4] FAIL — ${errors.length} error(s):`);
    for (const e of errors) console.error(`  - ${e}`);
    process.exit(1);
  }

  console.log("[Gate P4] PASS — All 3 publish modes built, tree-shaken, and verified live in headless Chrome.");
}

main().catch((err) => {
  console.error("[Gate P4] ERROR:", err);
  process.exit(1);
});
