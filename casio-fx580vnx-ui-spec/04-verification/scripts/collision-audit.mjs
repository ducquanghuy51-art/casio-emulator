#!/usr/bin/env node
/**
 * Gate V6: Automated Cross-OS Bounding-Box Collision & Typography Safety Audit
 *
 * Launches real headless Chrome on `casio-fx580vnx-ui-spec/src/index.html?verify=1&audit=1`,
 * reads exact SVG getBBox() measurements for every legend and keycap face across all 50 keys,
 * and asserts:
 *   1. ZERO font-weight >= 800 (prevents Windows/macOS Arial Black bloat)
 *   2. ZERO colliding or cramped top-legend pairs (min horizontal gap >= 1.5 px in 268x569 ref,
 *      AND >= 1.2 px under synthetic +25% Windows Arial width stress test!)
 *   3. ZERO face labels crowding or clipping keycap edges (min inner horizontal padding >= 1.5 px)
 */

import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { fileURLToPath } from "node:url";

const execFileAsync = promisify(execFile);
const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../../..");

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
        if (err) { res.writeHead(404); res.end(); return; }
        res.writeHead(200, { "Content-Type": MIME[path.extname(filePath)] || "application/octet-stream" });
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
  throw new Error("No headless Chrome binary found for Gate V6 collision audit");
}

/**
 * Merges a bracket <path> with the item it encloses (when horizontally overlapping > 60%)
 * so we measure gaps BETWEEN distinct legends (e.g. FACT vs ⌜B⌝, sin⁻¹ vs ⌜D⌝, ⌜∠⌝ vs ←).
 */
function clusterBracketedItems(items) {
  const clusters = [];
  const used = new Set();
  for (let i = 0; i < items.length; i++) {
    if (used.has(i)) continue;
    const cur = items[i];
    let x0 = cur.x;
    let x1 = cur.x + cur.w;
    let label = cur.text || cur.tag;
    let maxW = cur.maxW;
    let isText = cur.tag === "text";

    // Merge bracket path immediately following (or enclosing) this item
    for (let j = i + 1; j < items.length; j++) {
      if (used.has(j)) continue;
      const other = items[j];
      const o0 = other.x;
      const o1 = other.x + other.w;
      const overlap = Math.min(x1, o1) - Math.max(x0, o0);
      if (other.tag === "path" && overlap > 0) {
        x0 = Math.min(x0, o0);
        x1 = Math.max(x1, o1);
        label = `⌜${label}⌝`;
        isText = false; // Outer horizontal boundary is locked by vector bracket path!
        used.add(j);
      }
    }
    clusters.push({ x0, x1, w: x1 - x0, label, maxW, isText });
  }
  return clusters.sort((a, b) => a.x0 - b.x0);
}

async function main() {
  const { server, port } = await startServer();
  const chrome = findChrome();
  let domHtml = "";
  try {
    const { stdout } = await execFileAsync(chrome, [
      "--headless=new",
      "--no-sandbox",
      "--disable-gpu",
      "--disable-dev-shm-usage",
      "--virtual-time-budget=2500",
      "--dump-dom",
      `http://127.0.0.1:${port}/casio-fx580vnx-ui-spec/src/index.html?verify=1&audit=1`,
    ], { timeout: 25000, maxBuffer: 10 * 1024 * 1024 });
    domHtml = stdout;
  } finally {
    server.close();
  }

  const m = domHtml.match(/<script id="v6-collision-report" type="application\/json">([\s\S]*?)<\/script>/);
  if (!m) {
    console.error("[FAIL] Gate V6: Could not extract #v6-collision-report from rendered DOM.");
    process.exit(1);
  }
  const report = JSON.parse(m[1]);

  const errors = [];
  if (report.heavyWeights.length > 0) {
    errors.push(`Found ${report.heavyWeights.length} text element(s) with font-weight >= 800 (Arial Black risk): ${JSON.stringify(report.heavyWeights.slice(0, 5))}`);
  }

  let pairCount = 0;
  let minGap = Infinity;
  let minGapPair = "";
  let minStressGap = Infinity;
  let minStressPair = "";

  for (const g of report.legendGroups) {
    const clusters = clusterBracketedItems(g.items);
    for (let i = 0; i < clusters.length - 1; i++) {
      const L = clusters[i];
      const R = clusters[i + 1];
      const gap = Number((R.x0 - L.x1).toFixed(2));
      pairCount++;
      if (gap < minGap) {
        minGap = gap;
        minGapPair = `${g.keyId}: "${L.label}" ↔ "${R.label}" (${gap} px)`;
      }

      // Synthetic Windows +25% font width expansion stress check (respecting data-max-w hard lock!)
      const lStressW = L.isText ? (L.maxW ? Math.min(L.w * 1.25, L.maxW) : L.w * 1.25) : L.w;
      const rStressW = R.isText ? (R.maxW ? Math.min(R.w * 1.25, R.maxW) : R.w * 1.25) : R.w;
      const lStressX1 = L.x0 + lStressW;
      const rStressX0 = R.x1 - rStressW;
      const stressGap = Number((rStressX0 - lStressX1).toFixed(2));
      if (stressGap < minStressGap) {
        minStressGap = stressGap;
        minStressPair = `${g.keyId}: "${L.label}" ↔ "${R.label}" (${stressGap} px under +25% font)`;
      }

      if (gap < 1.5) {
        errors.push(`Legend collision/cramping on ${g.keyId}: "${L.label}" ↔ "${R.label}" gap=${gap} px (< 1.5 px)`);
      }
      if (stressGap < 1.2) {
        errors.push(`Windows +25% font stress failure on ${g.keyId}: "${L.label}" ↔ "${R.label}" stressGap=${stressGap} px (< 1.2 px)`);
      }
    }
  }

  let minPad = Infinity;
  let minPadKey = "";
  for (const fp of report.facePadding) {
    const p = Math.min(fp.padLeft, fp.padRight);
    if (p < minPad) {
      minPad = p;
      minPadKey = `${fp.keyId} (L=${fp.padLeft}, R=${fp.padRight})`;
    }
    if (fp.padLeft < 1.5 || fp.padRight < 1.5) {
      errors.push(`Keycap face crowding on ${fp.keyId}: padLeft=${fp.padLeft} px, padRight=${fp.padRight} px (< 1.5 px)`);
    }
  }

  if (errors.length > 0) {
    console.error(`[FAIL] Gate V6 Bounding-Box Collision Audit failed (${errors.length} defect(s)):`);
    for (const e of errors) console.error("  - " + e);
    process.exit(1);
  }

  console.log(
    `[PASS] Gate V6 Collision & Typography Audit: 0 font-weight>=800, ${pairCount} legend pairs checked ` +
    `(min gap=${minGap} px [${minGapPair}]; +25% Windows stress min gap=${minStressGap} px [${minStressPair}]), ` +
    `${report.facePadding.length} key faces checked (min edge pad=${minPad} px [${minPadKey}]).`
  );
}

main().catch((err) => {
  console.error("[FAIL] Gate V6 error:", err);
  process.exit(1);
});
