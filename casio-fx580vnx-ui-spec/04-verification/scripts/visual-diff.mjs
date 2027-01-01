#!/usr/bin/env node
/**
 * Phase 4 Automated Full-Chassis Visual Diff (`04-verification/scripts/visual-diff.mjs`)
 *
 * Renders the REAL production `casio-fx580vnx-ui-spec/src/index.html?verify=1`
 * at exact ground-truth pixel dimensions (268x569 native + 1072x2276 4x) and compares
 * against `00-official-sources/faceplate/faceplate-ortho-raw.png`.
 *
 * Uses Playwright if installed, otherwise falls back cleanly to system headless Chrome
 * (`/usr/bin/google-chrome` / `chromium`) with zero external npm dependencies.
 */

import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { execFile, execFileSync } from "node:child_process";
import { promisify } from "node:util";
import { fileURLToPath } from "node:url";

const execFileAsync = promisify(execFile);

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../../..");
const SPEC_ROOT = path.resolve(__dirname, "../..");
const OUT_DIR = path.join(SPEC_ROOT, "04-verification");
const GT_PATH = path.join(SPEC_ROOT, "00-official-sources/faceplate/faceplate-ortho-raw.png");

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".mjs": "application/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".wasm": "application/wasm",
};

function startStaticServer(rootDir) {
  return new Promise((resolve, reject) => {
    const server = http.createServer((req, res) => {
      const urlPath = decodeURIComponent((req.url || "/").split("?")[0]);
      const safePath = path.normalize(urlPath).replace(/^(\.\.(\/|\\|$))+/, "");
      const filePath = path.join(rootDir, safePath);
      if (!filePath.startsWith(rootDir)) {
        res.writeHead(403);
        res.end("Forbidden");
        return;
      }
      fs.readFile(filePath, (err, data) => {
        if (err) {
          res.writeHead(404);
          res.end("Not found: " + urlPath);
          return;
        }
        const ext = path.extname(filePath).toLowerCase();
        res.writeHead(200, { "Content-Type": MIME[ext] || "application/octet-stream" });
        res.end(data);
      });
    });
    server.on("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const addr = server.address();
      resolve({ server, port: addr.port });
    });
  });
}

function findChromeBinary() {
  for (const candidate of ["/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser"]) {
    if (fs.existsSync(candidate)) return candidate;
  }
  throw new Error("No Playwright or Chrome/Chromium binary found.");
}

async function captureScreenshots(url) {
  const out1x = path.join(OUT_DIR, "rendered-output.png");
  const out4x = path.join(OUT_DIR, "rendered-output-4x.png");

  // Try Playwright first if installed in the environment
  try {
    const pw = await import("playwright");
    const browser = await pw.chromium.launch();
    try {
      for (const [w, h, outPath] of [[268, 569, out1x], [1072, 2276, out4x]]) {
        const page = await browser.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: 1 });
        await page.goto(url, { waitUntil: "networkidle" });
        await page.waitForFunction(() => window.__CASIO_VERIFY_READY__ === true, { timeout: 10000 });
        await page.screenshot({ path: outPath });
        await page.close();
      }
    } finally {
      await browser.close();
    }
    return { engine: "playwright", out1x, out4x };
  } catch {
    // Fallback to native headless Chrome (offline zero-dependency)
    const chrome = findChromeBinary();
    for (const [w, h, outPath] of [[268, 569, out1x], [1072, 2276, out4x]]) {
      await execFileAsync(
        chrome,
        [
          "--headless=new",
          "--no-sandbox",
          "--disable-gpu",
          "--disable-dev-shm-usage",
          "--hide-scrollbars",
          "--force-device-scale-factor=1",
          "--virtual-time-budget=2000",
          `--window-size=${w},${h}`,
          `--screenshot=${outPath}`,
          url,
        ],
        { timeout: 25000 }
      );
    }
    return { engine: chrome, out1x, out4x };
  }
}

function runDiffAndMetrics(out1x, out4x) {
  const py = `
import json, pathlib
from PIL import Image, ImageChops

gt_path = pathlib.Path(${JSON.stringify(GT_PATH)})
rd1_path = pathlib.Path(${JSON.stringify(out1x)})
rd4_path = pathlib.Path(${JSON.stringify(out4x)})
out_dir = pathlib.Path(${JSON.stringify(OUT_DIR)})

gt1 = Image.open(gt_path).convert("RGB")
rd1 = Image.open(rd1_path).convert("RGB")
rd4 = Image.open(rd4_path).convert("RGB")

# Ensure exact dimensions (crop if headless chrome adds tiny OS window padding)
if rd1.size != gt1.size:
    rd1 = rd1.crop((0, 0, gt1.size[0], gt1.size[1]))
    rd1.save(rd1_path)

target4 = (gt1.size[0] * 4, gt1.size[1] * 4)
if rd4.size != target4:
    rd4 = rd4.crop((0, 0, target4[0], target4[1]))
    rd4.save(rd4_path)

gt4 = gt1.resize(target4, Image.Resampling.BICUBIC)

# 1. Native 268x569 comparison artifacts (required by Phase 4 spec)
Image.blend(gt1, rd1, 0.5).save(out_dir / "overlay-diff-50pct.png")
sbs1 = Image.new("RGB", (gt1.size[0] * 2, gt1.size[1]), (255, 255, 255))
sbs1.paste(gt1, (0, 0))
sbs1.paste(rd1, (gt1.size[0], 0))
sbs1.save(out_dir / "side-by-side.png")

# 2. High-res 4x (1072x2276) comparison artifacts for human visual audit
Image.blend(gt4, rd4, 0.5).save(out_dir / "overlay-diff-50pct-4x.png")
sbs4 = Image.new("RGB", (target4[0] * 2, target4[1]), (255, 255, 255))
sbs4.paste(gt4, (0, 0))
sbs4.paste(rd4, (target4[0], 0))
sbs4.save(out_dir / "side-by-side-4x.png")

diff4 = ImageChops.difference(gt4, rd4).point(lambda p: min(255, p * 3))
diff4.save(out_dir / "diff-heatmap-3x.png")

# 3. Compute exact global & per-zone MAE on native 268x569 and 4x 1072x2276
zones = [
    ("Z1", "Header & Top Bezel", 0, 76),
    ("Z2", "LCD Frame & 192x63 Display", 76, 188),
    ("Z3", "Top Cluster & D-Pad", 188, 281),
    ("Z4", "Scientific Function Pad (6x3)", 281, 378),
    ("Z5", "Numeric & Arithmetic Pad (5x4)", 378, 569),
]

def mae_region(im_a, im_b, y0, y1):
    w = im_a.size[0]
    pa, pb = im_a.load(), im_b.load()
    tot = 0.0
    cnt = 0
    for y in range(y0, y1):
        for x in range(w):
            ar, ag, ab = pa[x, y]
            br, bg, bb = pb[x, y]
            tot += (abs(ar - br) + abs(ag - bg) + abs(ab - bb)) / 3.0
            cnt += 1
    return round(tot / cnt, 2)

metrics = {
    "native_dimensions": list(gt1.size),
    "hires_dimensions": list(target4),
    "global_mae_1x": mae_region(gt1, rd1, 0, gt1.size[1]),
    "global_mae_4x": mae_region(gt4, rd4, 0, target4[1]),
    "zones": {},
}
for zid, label, y0, y1 in zones:
    metrics["zones"][zid] = {
        "label": label,
        "y_range_px": [y0, y1],
        "mae_1x": mae_region(gt1, rd1, y0, y1),
        "mae_4x": mae_region(gt4, rd4, y0 * 4, y1 * 4),
    }

(out_dir / "visual-diff-metrics.json").write_text(json.dumps(metrics, indent=2), encoding="utf-8")
print(json.dumps(metrics, indent=2))
`;
  return execFileSync("python3", ["-c", py], { encoding: "utf-8" });
}

async function main() {
  const { server, port } = await startStaticServer(REPO_ROOT);
  const url = `http://127.0.0.1:${port}/casio-fx580vnx-ui-spec/src/index.html?verify=1`;
  try {
    const cap = await captureScreenshots(url);
    console.log(`[visual-diff] Captured using: ${cap.engine}`);
    const out = runDiffAndMetrics(cap.out1x, cap.out4x);
    console.log("[visual-diff] Metrics:\n" + out);
  } finally {
    server.close();
  }
}

main().catch((err) => {
  console.error("[visual-diff] FAILED:", err);
  process.exit(1);
});
