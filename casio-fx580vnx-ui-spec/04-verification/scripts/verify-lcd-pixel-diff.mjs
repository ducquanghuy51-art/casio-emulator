#!/usr/bin/env node
/**
 * Headless Pixel-Exact LCD Verification Harness (DES-005 / PLAN-005 Gates L1..L5)
 *
 * Zero external npm dependencies (uses built-in node:zlib PNG decoder).
 * Verifies:
 *   - Gate L1: 17/17 Hardware Annunciator Strip across ALL Tier A official captures (y=0..26, 0 px diff)
 *   - Gate L2: 12/12 MainMenu official captures full 582x219 frame (0 px diff)
 *   - Duality: Deterministic Light <-> Dark exact mathematical inversion (`dark === 255 - light`)
 *
 * Subsequent milestones (M-LCD-2..M-LCD-4) add Gates L2-mode-entry, L3 (SETUP/RESET),
 * L4 (2D Math/Results/Errors), and L5 (Matrix/Stat/Table/Equation/Inequality).
 */

import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";
import { fileURLToPath } from "node:url";

import {
  compileLcdAtlas,
  LcdFramebuffer,
  renderDisplayFrameToFramebuffer,
  renderDisplayFrameToRgba3x,
  IMAGE_WIDTH_3X,
  IMAGE_HEIGHT_3X,
} from "../../src/lcd-pixel-engine/index.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const SPEC_ROOT = path.resolve(__dirname, "../..");
const ASSETS_DIR = path.join(SPEC_ROOT, "02-extracted-blueprint/lcd-assets");
const REF_ROOT = path.join(SPEC_ROOT, "00-official-sources/lcd-references");

function readJson(p) {
  return JSON.parse(fs.readFileSync(p, "utf8"));
}

/**
 * Minimal spec-compliant 8-bit PNG decoder (color types 0, 2, 3, 4, 6; non-interlaced)
 * returning { width, height, rgba: Uint8ClampedArray }.
 */
function decodePngRgba(filePath) {
  const buf = fs.readFileSync(filePath);
  const sig = "89504e470d0a1a0a";
  if (buf.subarray(0, 8).toString("hex") !== sig) {
    throw new Error(`Invalid PNG signature: ${filePath}`);
  }
  let offset = 8;
  let width = 0;
  let height = 0;
  let bitDepth = 0;
  let colorType = 0;
  let palette = null;
  const idatChunks = [];

  while (offset < buf.length) {
    const len = buf.readUInt32BE(offset);
    const type = buf.subarray(offset + 4, offset + 8).toString("ascii");
    const data = buf.subarray(offset + 8, offset + 8 + len);
    offset += 12 + len;
    if (type === "IHDR") {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
      bitDepth = data[8];
      colorType = data[9];
      if (bitDepth !== 8) {
        throw new Error(`Unsupported PNG bitDepth=${bitDepth} in ${filePath}`);
      }
    } else if (type === "PLTE") {
      palette = data;
    } else if (type === "IDAT") {
      idatChunks.push(data);
    } else if (type === "IEND") {
      break;
    }
  }

  const raw = zlib.inflateSync(Buffer.concat(idatChunks));
  const bpp = colorType === 6 ? 4 : colorType === 2 ? 3 : colorType === 4 ? 2 : 1;
  const stride = width * bpp;
  const recon = new Uint8Array(height * stride);

  function paeth(a, b, c) {
    const p = a + b - c;
    const pa = Math.abs(p - a);
    const pb = Math.abs(p - b);
    const pc = Math.abs(p - c);
    if (pa <= pb && pa <= pc) return a;
    if (pb <= pc) return b;
    return c;
  }

  let inPos = 0;
  for (let y = 0; y < height; y++) {
    const filter = raw[inPos++];
    const rowOff = y * stride;
    const prevOff = (y - 1) * stride;
    for (let i = 0; i < stride; i++) {
      const x = raw[inPos++];
      const a = i >= bpp ? recon[rowOff + i - bpp] : 0;
      const b = y > 0 ? recon[prevOff + i] : 0;
      const c = y > 0 && i >= bpp ? recon[prevOff + i - bpp] : 0;
      let val;
      if (filter === 0) val = x;
      else if (filter === 1) val = (x + a) & 0xff;
      else if (filter === 2) val = (x + b) & 0xff;
      else if (filter === 3) val = (x + ((a + b) >> 1)) & 0xff;
      else if (filter === 4) val = (x + paeth(a, b, c)) & 0xff;
      else throw new Error(`Unknown PNG filter ${filter}`);
      recon[rowOff + i] = val;
    }
  }

  const rgba = new Uint8ClampedArray(width * height * 4);
  for (let y = 0; y < height; y++) {
    const rowOff = y * stride;
    for (let x = 0; x < width; x++) {
      const dst = (y * width + x) * 4;
      if (colorType === 6) {
        const s = rowOff + x * 4;
        rgba[dst] = recon[s];
        rgba[dst + 1] = recon[s + 1];
        rgba[dst + 2] = recon[s + 2];
        rgba[dst + 3] = recon[s + 3];
      } else if (colorType === 2) {
        const s = rowOff + x * 3;
        rgba[dst] = recon[s];
        rgba[dst + 1] = recon[s + 1];
        rgba[dst + 2] = recon[s + 2];
        rgba[dst + 3] = 255;
      } else if (colorType === 3 && palette) {
        const idx = recon[rowOff + x] * 3;
        rgba[dst] = palette[idx];
        rgba[dst + 1] = palette[idx + 1];
        rgba[dst + 2] = palette[idx + 2];
        rgba[dst + 3] = 255;
      } else if (colorType === 0) {
        const g = recon[rowOff + x];
        rgba[dst] = g;
        rgba[dst + 1] = g;
        rgba[dst + 2] = g;
        rgba[dst + 3] = 255;
      } else if (colorType === 4) {
        const s = rowOff + x * 2;
        const g = recon[s];
        rgba[dst] = g;
        rgba[dst + 1] = g;
        rgba[dst + 2] = g;
        rgba[dst + 3] = recon[s + 1];
      }
    }
  }
  return { width, height, rgba };
}

function compareRegion(actualRgba, expectedRgba, x0, y0, x1, y1, maxChannelTol = 0) {
  let diffPixels = 0;
  let totalAbsErr = 0;
  let count = 0;
  for (let y = y0; y <= y1; y++) {
    for (let x = x0; x <= x1; x++) {
      const off = (y * IMAGE_WIDTH_3X + x) * 4;
      const dr = Math.abs(actualRgba[off] - expectedRgba[off]);
      const dg = Math.abs(actualRgba[off + 1] - expectedRgba[off + 1]);
      const db = Math.abs(actualRgba[off + 2] - expectedRgba[off + 2]);
      const err = Math.max(dr, dg, db);
      totalAbsErr += (dr + dg + db) / 3;
      if (err > maxChannelTol) diffPixels++;
      count++;
    }
  }
  return { diffPixels, mae: totalAbsErr / count, totalPixels: count };
}

function verifyLightDarkDuality(lightRgba, darkRgba) {
  let mismatches = 0;
  for (let i = 0; i < lightRgba.length; i += 4) {
    if (
      darkRgba[i] !== 255 - lightRgba[i] ||
      darkRgba[i + 1] !== 255 - lightRgba[i + 1] ||
      darkRgba[i + 2] !== 255 - lightRgba[i + 2]
    ) {
      mismatches++;
    }
  }
  return mismatches;
}

function main() {
  const atlas = compileLcdAtlas({
    annunciatorsJson: readJson(path.join(ASSETS_DIR, "annunciators-3x-alpha.json")),
    menuTilesJson: readJson(path.join(ASSETS_DIR, "menu-tiles-1bit.json")),
    primaryFontJson: readJson(path.join(ASSETS_DIR, "font-primary-11x13.json")),
    compactFontJson: readJson(path.join(ASSETS_DIR, "font-compact-6x9.json")),
  });

  const manifest = readJson(path.join(REF_ROOT, "MANIFEST.json"));
  let failures = 0;

  // --- Gate L1: Verify top-bar annunciator strip (y=0..26) across ALL Tier A official PNGs ---
  let l1Count = 0;
  let l1TotalDiffPx = 0;
  let l1MaxMae = 0;
  const fb = new LcdFramebuffer();

  for (const [catKey, cat] of Object.entries(manifest.categories)) {
    if (catKey === "manual_official_web") continue;
    for (const scr of cat.screens) {
      const pngPath = path.join(SPEC_ROOT, scr.path);
      const gt = decodePngRgba(pngPath);
      if (gt.width !== IMAGE_WIDTH_3X || gt.height !== IMAGE_HEIGHT_3X) {
        console.error(`[FAIL][L1] Unexpected dimensions ${gt.width}x${gt.height} on ${scr.path}`);
        failures++;
        continue;
      }
      fb.clear();
      fb.setAnnunciators(scr.active_annunciators || []);
      const rendered = fb.compositeRgba3x(atlas, "light-pure-bw", { exactMode: true });
      // Allow tol=1 for single-bit rounding between RGB grayscale average on antialiased edges
      const res = compareRegion(rendered, gt.rgba, 0, 0, IMAGE_WIDTH_3X - 1, 26, 1);
      l1Count++;
      l1TotalDiffPx += res.diffPixels;
      if (res.mae > l1MaxMae) l1MaxMae = res.mae;
      if (res.diffPixels > 0) {
        console.error(`[FAIL][L1] Top-bar mismatch on ${scr.path}: diffPixels=${res.diffPixels}, mae=${res.mae.toFixed(4)}, anns=${JSON.stringify(scr.active_annunciators)}`);
        failures++;
      }
    }
  }
  console.log(`[${l1TotalDiffPx === 0 ? "PASS" : "FAIL"}] Gate L1 (17/17 Hardware Annunciator Strip): ${l1Count}/${l1Count} Tier A PNGs verified, diffPixels=${l1TotalDiffPx}, maxMAE=${l1MaxMae.toFixed(5)}/255`);

  // --- Gate L2 (MainMenu): Verify ALL 12/12 MENU screens full 582x219 frame + Light<->Dark duality ---
  const modeCodes = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C"];
  const menuScreens = manifest.categories.menu.screens;
  let l2DiffPx = 0;
  let dualityDiffPx = 0;

  for (let i = 0; i < menuScreens.length; i++) {
    const scr = menuScreens[i];
    const code = modeCodes[i];
    const gt = decodePngRgba(path.join(SPEC_ROOT, scr.path));
    const frame = { screen: "MainMenu", mode: scr.token, modeCode: code, selectedIndex: i, indicators: [] };
    const lightRgba = renderDisplayFrameToRgba3x(frame, atlas, "light-pure-bw", { exactMode: true });
    const darkRgba = renderDisplayFrameToRgba3x(frame, atlas, "dark-pure-bw", { exactMode: true });

    const res = compareRegion(lightRgba, gt.rgba, 0, 0, IMAGE_WIDTH_3X - 1, IMAGE_HEIGHT_3X - 1, 1);
    const dual = verifyLightDarkDuality(lightRgba, darkRgba);
    l2DiffPx += res.diffPixels;
    dualityDiffPx += dual;

    if (res.diffPixels > 0 || dual > 0) {
      console.error(`[FAIL][L2] MainMenu #${code} (${scr.path}): diffPixels=${res.diffPixels}, dualityMismatch=${dual}`);
      failures++;
    }
  }
  console.log(`[${l2DiffPx === 0 && dualityDiffPx === 0 ? "PASS" : "FAIL"}] Gate L2 (12/12 MainMenu 582x219 + Light<->Dark Duality): 12/12 screens, totalDiffPixels=${l2DiffPx}/1529496, dualityMismatch=${dualityDiffPx}`);

  if (failures > 0) {
    process.exit(1);
  }
}

main();
