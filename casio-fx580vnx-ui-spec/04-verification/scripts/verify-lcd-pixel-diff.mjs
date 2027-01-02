#!/usr/bin/env node
/**
 * Headless Pixel-Exact LCD Verification Harness (DES-005 / PLAN-005 Gates L1..L5)
 *
 * Zero external npm dependencies (uses built-in node:zlib PNG decoder).
 * Currently verifies (M-LCD-1 + M-LCD-2):
 *   - Gate L1:  17/17 Hardware Annunciator Strip across ALL 230 Tier A official PNGs (y=0..26, 0 px diff)
 *   - Gate L2a: 12/12 MainMenu official PNGs full 582x219 frame (0 px diff)
 *   - Gate L2b: 13/14 Mode Entry official PNGs full 582x219 frame (0 px diff; #10 Table f(x)= cursor in M-LCD-3)
 *   - Gate L3a: 35/36 SETUP + RESET + Contrast + Indicator official PNGs full 582x219 frame (0 px diff; #05 1M+ in M-LCD-3)
 *   - Gate L3b: 22/22 Errors (6), OPTN (10), CONST/CONV (5), RECALL (1), RESET Menu (1), Prompts (2) full 582x219 (0 px diff)
 *   - Duality:  Deterministic Light <-> Dark exact mathematical inversion (`dark === 255 - light`) on 100% of frames
 */

import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";
import { fileURLToPath } from "node:url";

import {
  compileLcdAtlas,
  LcdFramebuffer,
  inputLineToMath2d,
  renderDisplayFrameToRgba3x,
  resultToMath2d,
  IMAGE_WIDTH_3X,
  IMAGE_HEIGHT_3X,
} from "../../src/lcd-pixel-engine/index.mjs";

import { normalizePixelDisplayFrame } from "../../src/lcd-pixel-engine/dom-canvas-adapter.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const SPEC_ROOT = path.resolve(__dirname, "../..");
const ASSETS_DIR = path.join(SPEC_ROOT, "02-extracted-blueprint/lcd-assets");
export const REF_ROOT = path.join(SPEC_ROOT, "00-official-sources/lcd-references");

function readJson(p) {
  return JSON.parse(fs.readFileSync(p, "utf8"));
}

/**
 * Minimal spec-compliant 8-bit PNG decoder (color types 0, 2, 3, 4, 6; non-interlaced).
 */
export function decodePngRgba(filePath) {
  const buf = fs.readFileSync(filePath);
  if (buf.subarray(0, 8).toString("hex") !== "89504e470d0a1a0a") {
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
      if (bitDepth !== 8) throw new Error(`Unsupported PNG bitDepth=${bitDepth} in ${filePath}`);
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
        rgba[dst] = recon[s]; rgba[dst + 1] = recon[s + 1]; rgba[dst + 2] = recon[s + 2]; rgba[dst + 3] = recon[s + 3];
      } else if (colorType === 2) {
        const s = rowOff + x * 3;
        rgba[dst] = recon[s]; rgba[dst + 1] = recon[s + 1]; rgba[dst + 2] = recon[s + 2]; rgba[dst + 3] = 255;
      } else if (colorType === 3 && palette) {
        const idx = recon[rowOff + x] * 3;
        rgba[dst] = palette[idx]; rgba[dst + 1] = palette[idx + 1]; rgba[dst + 2] = palette[idx + 2]; rgba[dst + 3] = 255;
      } else if (colorType === 0) {
        const g = recon[rowOff + x];
        rgba[dst] = g; rgba[dst + 1] = g; rgba[dst + 2] = g; rgba[dst + 3] = 255;
      } else if (colorType === 4) {
        const s = rowOff + x * 2;
        const g = recon[s];
        rgba[dst] = g; rgba[dst + 1] = g; rgba[dst + 2] = g; rgba[dst + 3] = recon[s + 1];
      }
    }
  }
  return { width, height, rgba };
}

export function compareRegion(actualRgba, expectedRgba, x0, y0, x1, y1, maxChannelTol = 0) {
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

/**
 * Full-screen golden test cases for Gate L2b (Mode Entry) and Gate L3 (SETUP, RESET, Dialogs, Errors, OPTN).
 */
const GATE_L2B_MODE_ENTRY = [
  ["mode-entry/01-mode-1-calculate.png", { screen: "ModeIdle", indicators: ["IND_MATH", "IND_DEG"] }],
  ["mode-entry/02-mode-2-complex.png", { screen: "ModeIdle", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG", "IND_COMPLEX_RECT"] }],
  ["mode-entry/03-mode-3-base-n.png", { screen: "ModeIdle", baseNRadix: "Dec", indicators: [] }],
  ["mode-entry/04-mode-4-matrix.png", {
    screen: "ListMenu",
    rows: ["Define Matrix", { left: "1:MatA", right: "2:MatB" }, { left: "3:MatC", right: "4:MatD" }],
  }],
  ["mode-entry/05-mode-5-vector.png", {
    screen: "ListMenu",
    rows: ["Define Vector", { left: "1:VctA", right: "2:VctB" }, { left: "3:VctC", right: "4:VctD" }],
  }],
  ["mode-entry/06-mode-6-statistics-p1.png", {
    screen: "ListMenu", pageIndex: 0, totalPages: 2,
    rows: ["1:1-Variable", "2:y=a+bx", "3:y=a+bx+cx²", "4:y=a+b·ln(x)"],
  }],
  ["mode-entry/07-mode-6-statistics-p2.png", {
    screen: "ListMenu", pageIndex: 1, totalPages: 2,
    rows: ["1:y=a·𝑒^(bx)", "2:y=a·b^x", "3:y=a·x^b", "4:y=a+b/x"],
  }],
  ["mode-entry/08-mode-7-distribution-p1.png", {
    screen: "ListMenu", pageIndex: 0, totalPages: 2,
    rows: ["1:Normal PD", "2:Normal CD", "3:Inverse Normal", "4:Binomial PD"],
  }],
  ["mode-entry/09-mode-7-distribution-p2.png", {
    screen: "ListMenu", pageIndex: 1, totalPages: 2,
    rows: ["1:Binomial CD", "2:Poisson PD", "3:Poisson CD"],
  }],
  ["mode-entry/11-mode-9-equation-func.png", {
    screen: "ListMenu",
    rows: ["1:Simul Equation", "2:Polynomial"],
  }],
  ["mode-entry/12-mode-a-inequality.png", {
    screen: "ListMenu",
    rows: ["Polynomial", "Degree?"],
    inlinePrompt: "Select 2~4",
  }],
  ["mode-entry/13-mode-b-verify.png", {
    screen: "ModeIdle", modeLabelBottomRight: "Verify", indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["mode-entry/14-mode-c-ratio.png", {
    screen: "ListMenu",
    rows: ["1:A:B=X:D", "2:A:B=C:X"],
  }],
];

const GATE_L3A_SETUP_AND_RESET = [
  ["setup-and-indicators/01-setup-p1.png", {
    screen: "SetupMenu", pageIndex: 0, totalPages: 4,
    rows: ["1:Input/Output", "2:Angle Unit", "3:Number Format", "4:Engineer Symbol"],
  }],
  ["setup-and-indicators/02-setup-p2.png", {
    screen: "SetupMenu", pageIndex: 1, totalPages: 4,
    rows: ["1:Fraction Result", "2:Complex", "3:Statistics", "4:Equation/Func"],
  }],
  ["setup-and-indicators/03-setup-p3.png", {
    screen: "SetupMenu", pageIndex: 2, totalPages: 4,
    rows: ["1:Table", "2:Recurring Dec", "3:Decimal Mark", "4:Digit Separator"],
  }],
  ["setup-and-indicators/04-setup-p4.png", {
    screen: "SetupMenu", pageIndex: 3, totalPages: 4,
    rows: ["1:Language", "2:Contrast"],
  }],
  ["setup-and-indicators/06-setup-input-output.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["1:MathI/MathO", "2:MathI/DecimalO", "3:LineI/LineO", "4:LineI/DecimalO"],
  }],
  ["setup-and-indicators/07-setup-angle-unit.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["1:Degree", "2:Radian", "3:Gradian"],
  }],
  ["setup-and-indicators/08-ind-mem-rad.png", { screen: "ModeIdle", cursorVisible: true, indicators: ["IND_MEM", "IND_MATH", "IND_RAD"] }],
  ["setup-and-indicators/09-ind-mem-gra.png", { screen: "ModeIdle", cursorVisible: true, indicators: ["IND_MEM", "IND_MATH", "IND_GRA"] }],
  ["setup-and-indicators/10-ind-mem-deg.png", { screen: "ModeIdle", cursorVisible: true, indicators: ["IND_MEM", "IND_MATH", "IND_DEG"] }],
  ["setup-and-indicators/11-ind-mem-deg-complex-i.png", { screen: "ModeIdle", indicators: ["IND_MEM", "IND_MATH", "IND_DEG", "IND_COMPLEX_RECT"] }],
  ["setup-and-indicators/12-setup-number-format.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["1:Fix", "2:Sci", "3:Norm"],
  }],
  ["setup-and-indicators/13-setup-number-format-fix.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["1:Fix", "2:Sci", "3:Norm"],
    inlinePrompt: "Fix:Select 0~9",
  }],
  ["setup-and-indicators/14-ind-mem-deg-fix-i.png", { screen: "ModeIdle", indicators: ["IND_MEM", "IND_MATH", "IND_DEG", "IND_FIX", "IND_COMPLEX_RECT"] }],
  ["setup-and-indicators/15-setup-number-format-sci.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["1:Fix", "2:Sci", "3:Norm"],
    inlinePrompt: "Sci:Select 0~9",
  }],
  ["setup-and-indicators/16-ind-mem-deg-sci-i.png", { screen: "ModeIdle", indicators: ["IND_MEM", "IND_MATH", "IND_DEG", "IND_SCI", "IND_COMPLEX_RECT"] }],
  ["setup-and-indicators/17-setup-number-format-norm.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["1:Fix", "2:Sci", "3:Norm"],
    inlinePrompt: "Norm:Select 1~2",
  }],
  ["setup-and-indicators/18-ind-mem-deg-polar.png", { screen: "ModeIdle", indicators: ["IND_MEM", "IND_MATH", "IND_DEG", "IND_COMPLEX_POLAR"] }],
  ["setup-and-indicators/19-setup-complex-format.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["1:a+b𝑖", "2:r∠θ"],
  }],
  ["setup-and-indicators/20-setup-engineer-symbol.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["Engineer Symbol?", "1:On", "2:Off"],
  }],
  ["setup-and-indicators/21-ind-mem-deg-eng-polar.png", { screen: "ModeIdle", cursorVisible: true, indicators: ["IND_MEM", "IND_MATH", "IND_DEG", "IND_ENG_SYM", "IND_COMPLEX_POLAR"] }],
  ["setup-and-indicators/22-setup-fraction-result.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["1:ab/c", "2:d/c"],
  }],
  ["setup-and-indicators/23-setup-statistics-freq.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["Frequency?", "1:On", "2:Off"],
  }],
  ["setup-and-indicators/24-setup-equation-complex-result.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["Complex Result?", "1:On", "2:Off"],
  }],
  ["setup-and-indicators/25-setup-table-funcs.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["1:f(𝑥)", "2:f(𝑥),g(𝑥)"],
  }],
  ["setup-and-indicators/26-setup-recurring-dec.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["Recurring Dec?", "1:On", "2:Off"],
  }],
  ["setup-and-indicators/27-setup-decimal-mark.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["1:Dot", "2:Comma"],
  }],
  ["setup-and-indicators/28-setup-digit-separator.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["Digit Separator?", "1:On", "2:Off"],
  }],
  ["setup-and-indicators/29-setup-language.png", {
    screen: "SetupMenu", canGoBack: true,
    rows: ["1:English", "2:Tiếng Việt"],
  }],
  ["setup-and-indicators/30-setup-contrast.png", { screen: "Contrast" }],
  ["setup-and-indicators/31-reset-confirm-setup.png", { screen: "ResetConfirm", resetTarget: "Setup Data" }],
  ["setup-and-indicators/32-reset-done-setup.png", { screen: "ResetDone", resetTarget: "Setup Data" }],
  ["setup-and-indicators/33-reset-confirm-memory.png", { screen: "ResetConfirm", resetTarget: "Memory" }],
  ["setup-and-indicators/34-reset-done-memory.png", { screen: "ResetDone", resetTarget: "Memory" }],
  ["setup-and-indicators/35-reset-confirm-init-all.png", { screen: "ResetConfirm", resetTarget: "Initialize All" }],
  ["setup-and-indicators/36-reset-done-init-all.png", { screen: "ResetDone", resetTarget: "Initialize All" }],
];

const GATE_L3B_ERRORS_OPTN_DIALOGS = [
  // All 6 Tier A Error Screens
  ["calc-results-and-errors/13-error-math-error.png", { screen: "ErrorScreen", errorCode: "Math ERROR", indicators: ["IND_MATH", "IND_DEG"] }],
  ["calc-results-and-errors/15-error-syntax-error.png", { screen: "ErrorScreen", errorCode: "Syntax ERROR", indicators: ["IND_MATH", "IND_DEG"] }],
  ["calc-results-and-errors/20-error-dimension-error.png", { screen: "ErrorScreen", errorCode: "Dimension ERROR", indicators: ["IND_DEG"] }],
  ["calc-results-and-errors/21-error-variable-error.png", { screen: "ErrorScreen", errorCode: "Variable ERROR", indicators: ["IND_MATH", "IND_DEG"] }],
  ["calc-results-and-errors/22-error-cannot-solve.png", { screen: "ErrorScreen", errorCode: "Cannot Solve", indicators: ["IND_MATH", "IND_DEG"] }],
  ["calc-results-and-errors/23-error-range-error.png", { screen: "ErrorScreen", errorCode: "Range ERROR", indicators: ["IND_MATH", "IND_DEG"] }],

  // RECALL table & RESET menu & CONST/CONV category menus
  ["shift-keys/14-shift-recall-vars.png", { screen: "RecallTable", indicators: [] }],
  ["shift-keys/22-shift-reset-menu.png", {
    screen: "ListMenu",
    rows: ["Reset?", "1:Setup Data", "2:Memory", "3:Initialize All"],
  }],
  ["shift-keys/17-shift-const-p1.png", {
    screen: "ListMenu", pageIndex: 0, totalPages: 2,
    rows: ["1:Universal", "2:Electromagnetic", "3:Atomic&Nuclear", "4:Physico-Chem"],
  }],
  ["shift-keys/18-shift-const-p2.png", {
    screen: "ListMenu", pageIndex: 1, totalPages: 2,
    rows: ["1:Adopted Values", "2:Other"],
  }],
  ["shift-keys/19-shift-conv-p1.png", {
    screen: "ListMenu", pageIndex: 0, totalPages: 3,
    rows: ["1:Length", "2:Area", "3:Volume", "4:Mass"],
  }],
  ["shift-keys/20-shift-conv-p2.png", {
    screen: "ListMenu", pageIndex: 1, totalPages: 3,
    rows: ["1:Velocity", "2:Pressure", "3:Energy", "4:Power"],
  }],
  ["shift-keys/21-shift-conv-p3.png", {
    screen: "ListMenu", pageIndex: 2, totalPages: 3,
    rows: ["1:Temperature"],
  }],
  ["shift-keys/31-shift-conv-energy.png", {
    screen: "ListMenu", font: "compact", canGoBack: true,
    rows: [{ left: "1:kgf·m▸J", right: "2:J▸kgf·m" }, { left: "3:J▸cal", right: "4:cal▸J" }],
  }],
  ["shift-keys/32-shift-conv-power.png", {
    screen: "ListMenu", font: "compact", canGoBack: true,
    rows: [{ left: "1:hp▸kW", right: "2:kW▸hp" }],
  }],

  // OPTN menus across Calculate, Complex, Base-N, Matrix, Vector, Statistics + prompts/idles
  ["primary-keys/01-primary-optn-calc.png", {
    screen: "ListMenu",
    rows: ["1:Hyperbolic Func", "2:Angle Unit", "3:Engineer Symbol"],
  }],
  ["modes-and-editors/04-matrix-calc-idle.png", {
    screen: "ModeIdle", modeLabelBottomRight: "Matrix", indicators: ["IND_DEG"],
  }],
  ["modes-and-editors/05-matrix-optn-p1.png", {
    screen: "ListMenu", pageIndex: 0, totalPages: 3,
    rows: ["1:Define Matrix", "2:Edit Matrix", { left: "3:MatA", right: "4:MatB" }, { left: "5:MatC", right: "6:MatD" }],
  }],
  ["modes-and-editors/06-matrix-optn-p2.png", {
    screen: "ListMenu", pageIndex: 1, totalPages: 3,
    rows: ["1:MatAns", "2:Determinant", "3:Transposition", "4:Identity"],
  }],
  ["modes-and-editors/07-matrix-optn-p3.png", {
    screen: "ListMenu", pageIndex: 2, totalPages: 3,
    rows: ["1:Hyperbolic Func", "2:Angle Unit", "3:Engineer Symbol"],
  }],
  ["modes-and-editors/23-eqn-simul-unknowns-prompt.png", {
    screen: "ListMenu", canGoBack: true,
    rows: ["Simul Equation", "Number of", { x: 55, text: "Unknowns?" }],
    inlinePrompt: "Select 2~4",
  }],
  ["modes-and-editors/36-eqn-poly-degree-prompt.png", {
    screen: "ListMenu", canGoBack: true,
    rows: ["Polynomial", "Degree?"],
    inlinePrompt: "Select 2~4",
  }],
  ["modes-and-editors/64-complex-optn-p1.png", {
    screen: "ListMenu", pageIndex: 0, totalPages: 3,
    rows: ["1:Argument", "2:Conjugate", "3:Real Part", "4:Imaginary Part"],
  }],
  ["modes-and-editors/65-complex-optn-p2.png", {
    screen: "ListMenu", pageIndex: 1, totalPages: 3,
    rows: ["1:▸r∠θ", "2:▸a+b𝑖"],
  }],
  ["modes-and-editors/67-stat-1var-optn-norm-dist.png", {
    screen: "ListMenu", canGoBack: true,
    rows: [{ left: "1:P(", right: "2:Q(" }, { left: "3:R(", right: "4:▸t" }],
  }],
  ["modes-and-editors/68-basen-optn-p1.png", {
    screen: "ListMenu", pageIndex: 0, totalPages: 2,
    rows: [{ left: "1:Neg", right: "2:Not" }, { left: "3:and", right: "4:or" }, { left: "5:xor", right: "6:xnor" }],
  }],
  ["modes-and-editors/69-basen-optn-p2.png", {
    screen: "ListMenu", pageIndex: 1, totalPages: 2,
    rows: [{ left: "1:d", right: "2:h" }, { left: "3:b", right: "4:o" }],
  }],
  ["modes-and-editors/70-vector-optn-p1.png", {
    screen: "ListMenu", pageIndex: 0, totalPages: 3,
    rows: ["1:Define Vector", "2:Edit Vector", { left: "3:VctA", right: "4:VctB" }, { left: "5:VctC", right: "6:VctD" }],
  }],
  ["modes-and-editors/71-vector-optn-p2.png", {
    screen: "ListMenu", pageIndex: 1, totalPages: 3,
    rows: ["1:VctAns", "2:Dot Product", "3:Angle", "4:Unit Vector"],
  }],
];

const GATE_L4_CALC_AND_2D_MATH = [
  // Completes 14/14 Mode Entry and 36/36 SETUP/Indicators
  ["mode-entry/10-mode-8-table.png", {
    screen: "NormalInput", inputLine: "f(𝑥)=", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["setup-and-indicators/05-ind-mem-1mplus.png", {
    screen: "NormalInput", inputLine: "1M+", showingResult: true, display: "1",
    indicators: ["IND_MEM", "IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
  }],

  // Chars & Modifiers (normal, SHIFT, ALPHA) + ALPHA vars
  ["chars-and-modifiers/01-digits-ops-normal.png", {
    screen: "NormalInput", inputLine: "0123456789×÷-+.", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["chars-and-modifiers/02-digits-ops-shift.png", {
    screen: "NormalInput", inputLine: "0123456789×÷-+.", cursorVisible: true, indicators: ["IND_SHIFT", "IND_MATH", "IND_DEG"],
  }],
  ["chars-and-modifiers/03-digits-ops-alpha.png", {
    screen: "NormalInput", inputLine: "0123456789×÷-+.", cursorVisible: false, indicators: ["IND_ALPHA", "IND_MATH", "IND_DEG"],
  }],
  ["alpha-keys/01-alpha-vars-abcdefmxyz.png", {
    screen: "NormalInput", inputLine: "ABCDEFM𝑥𝑦𝑧", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],

  // Primary & SHIFT token inputs & 2D Templates (Fraction, Sqrt, Square, Power, Reciprocal, Abs)
  ["primary-keys/04-primary-fraction-2d.png", {
    screen: "NormalInput", indicators: ["IND_MATH", "IND_DEG"],
    math2d: { type: "frac", num: { type: "placeholder", active: true }, den: { type: "placeholder", active: false } },
  }],
  ["primary-keys/05-primary-sqrt-2d.png", {
    screen: "NormalInput", indicators: ["IND_MATH", "IND_DEG"],
    math2d: { type: "sqrt", inner: { type: "placeholder", active: true } },
  }],
  ["primary-keys/06-primary-square-2d.png", {
    screen: "NormalInput", indicators: ["IND_MATH", "IND_DEG"],
    math2d: { type: "sup", base: { type: "placeholder", active: true }, exp: "2" },
  }],
  ["primary-keys/07-primary-power-2d.png", {
    screen: "NormalInput", indicators: ["IND_MATH", "IND_DEG"],
    math2d: { type: "sup", base: { type: "placeholder", active: false }, exp: { type: "placeholder", active: false, compact: true } },
  }],
  ["primary-keys/09-primary-ln.png", {
    screen: "NormalInput", inputLine: "ln(", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["primary-keys/10-primary-negation.png", {
    screen: "NormalInput", inputLine: "−", cursorVisible: false, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["primary-keys/11-primary-dms-deg.png", {
    screen: "NormalInput", inputLine: "◦", cursorVisible: false, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["primary-keys/12-primary-reciprocal-2d.png", {
    screen: "NormalInput", indicators: ["IND_MATH", "IND_DEG"],
    math2d: { type: "sup", base: { type: "placeholder", active: false }, exp: "-1" },
  }],
  ["primary-keys/13-primary-sin.png", {
    screen: "NormalInput", inputLine: "sin(", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["primary-keys/14-primary-cos.png", {
    screen: "NormalInput", inputLine: "cos(", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["primary-keys/15-primary-tan.png", {
    screen: "NormalInput", inputLine: "tan(", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["primary-keys/16-primary-sto.png", {
    screen: "NormalInput", inputLine: "", cursorVisible: false, indicators: ["IND_STO", "IND_MATH", "IND_DEG"],
  }],
  ["primary-keys/17-primary-lparen.png", {
    screen: "NormalInput", inputLine: "(", cursorVisible: false, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["primary-keys/18-primary-rparen.png", {
    screen: "NormalInput", inputLine: ")", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["primary-keys/20-primary-ans.png", {
    screen: "NormalInput", inputLine: "Ans", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["shift-keys/09-shift-log10.png", {
    screen: "NormalInput", inputLine: "log(", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["shift-keys/15-shift-abs-2d.png", {
    screen: "NormalInput", indicators: ["IND_MATH", "IND_DEG"],
    math2d: { type: "abs", inner: { type: "placeholder", active: true } },
  }],
  ["shift-keys/16-shift-comma.png", {
    screen: "NormalInput", inputLine: ",", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["shift-keys/25-shift-pol.png", {
    screen: "NormalInput", inputLine: "Pol(", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["shift-keys/26-shift-rec.png", {
    screen: "NormalInput", inputLine: "Rec(", cursorVisible: false, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["shift-keys/27-shift-rnd.png", {
    screen: "NormalInput", inputLine: "Rnd(", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["shift-keys/28-shift-ran.png", {
    screen: "NormalInput", inputLine: "Ran#", cursorVisible: false, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["shift-keys/29-shift-pi.png", {
    screen: "NormalInput", inputLine: "π", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["shift-keys/30-shift-percent.png", {
    screen: "NormalInput", inputLine: "%", cursorVisible: true, indicators: ["IND_MATH", "IND_DEG"],
  }],

  // Horizontal overflow arrows (◀, ▶) + Insert/Overwrite cursors + LineI underscore cursor
  ["calc-results-and-errors/01-overflow-both-arrows-insert.png", {
    screen: "NormalInput", inputLine: "885500178886677555555",
    cursorVisible: true, cursorIndex: 16,
    inputScrollX: 8, inputOverflowLeft: true, inputOverflowRight: true,
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
  }],
  ["calc-results-and-errors/02-overflow-right-arrow-only.png", {
    screen: "NormalInput", inputLine: "885500178886677555555",
    cursorVisible: false,
    inputScrollX: 0, inputOverflowLeft: false, inputOverflowRight: true,
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
  }],
  ["calc-results-and-errors/03-overflow-left-arrow-only.png", {
    screen: "NormalInput", inputLine: "885500178886677555555",
    cursorVisible: false,
    inputScrollX: 56, inputOverflowLeft: true, inputOverflowRight: false,
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
  }],
  ["calc-results-and-errors/04-overflow-both-arrows-overwrite.png", {
    screen: "NormalInput", inputLine: "885500178886677555555",
    cursorVisible: true, cursorIndex: 16, overwrite: true,
    inputScrollX: 8, inputOverflowLeft: true, inputOverflowRight: true,
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
  }],
  ["calc-results-and-errors/05-lineio-1div2-underscore-cursor.png", {
    screen: "NormalInput", inputLine: "1÷2", ioFormat: "LineI/LineO", cursorVisible: true, indicators: ["IND_DEG"],
  }],

  // Recurring, Scientific Notation, Nested 2D Radicals+Fractions, ÷R, Prime FACT, Pol, Rec, Disp, DMS, Mixed Fraction, Eng Symbol, SOLVE, CALC
  ["calc-results-and-errors/06-result-recurring-1div7.png", {
    screen: "NormalInput", inputLine: "1÷7", showingResult: true, display: "0.₍142857₎",
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
  }],
  ["calc-results-and-errors/07-result-scientific-2pow50.png", {
    screen: "NormalInput", showingResult: true,
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
    math2d: { type: "sup", base: "2", exp: "50" },
    resultMath2d: { type: "sci_exp", mantissa: "1.125899907", exponent: "15" },
  }],
  ["calc-results-and-errors/08-result-2d-nested-sqrt-frac.png", {
    screen: "NormalInput", showingResult: true,
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
    math2d: { type: "sqrt", inner: { type: "row", items: ["2+", { type: "frac", num: "1", den: "2" }] } },
    resultMath2d: { type: "frac", marginL: 0, num: { type: "sqrt", inner: "10" }, den: "2" },
  }],
  ["calc-results-and-errors/09-result-2d-sqrt-plus-frac.png", {
    screen: "NormalInput", showingResult: true,
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
    math2d: { type: "row", items: [{ type: "sqrt", inner: "2" }, "+", { type: "frac", num: "1", den: "2" }] },
    resultMath2d: { type: "frac", marginL: 0, num: { type: "row", items: ["1+2", { type: "sqrt", inner: "2" }] }, den: "2" },
  }],
  ["calc-results-and-errors/10-result-div-remainder.png", {
    screen: "NormalInput", inputLine: "17÷R5", showingResult: true, display: "3,R=2",
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
  }],
  ["calc-results-and-errors/11-result-prime-fact-360.png", {
    screen: "NormalInput", inputLine: "360", showingResult: true,
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
    resultMath2d: {
      type: "row",
      items: [
        { type: "sup", base: "2", exp: "3" },
        "×",
        { type: "sup", base: "3", exp: "2" },
        "×5",
      ],
    },
  }],
  ["calc-results-and-errors/12-result-pol-3-4.png", {
    screen: "NormalInput", inputLine: "Pol(3,4)", showingResult: true, display: "r=5,θ=53.13010235",
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
  }],
  ["calc-results-and-errors/14-ind-disp-multistatement-1colon2.png", {
    screen: "NormalInput", inputLine: "1", showingResult: true, display: "1",
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP", "IND_DISP"],
  }],
  ["calc-results-and-errors/16-solve-equation-input.png", {
    screen: "NormalInput", indicators: ["IND_MATH", "IND_DEG"],
    math2d: {
      type: "row",
      items: [{ type: "sup", base: "𝑥", exp: "2" }, "-𝑥=0", { type: "cursor", style: "insert" }],
    },
  }],
  ["calc-results-and-errors/17-solve-initial-value-prompt.png", {
    screen: "SolvePrompt", indicators: ["IND_MATH", "IND_DEG"],
    math2d: { type: "row", items: [{ type: "sup", base: "𝑥", exp: "2" }, "-𝑥=0"] },
    solvePrompt: { varName: "𝑥", value: "5" },
  }],
  ["calc-results-and-errors/18-solve-result-lr-zero.png", {
    screen: "SolveResult", indicators: ["IND_MATH", "IND_DEG"],
    math2d: { type: "row", items: [{ type: "sup", base: "𝑥", exp: "2" }, "-𝑥=0"] },
    solveResult: { varName: "𝑥", value: "1", residual: "0" },
  }],
  ["calc-results-and-errors/19-calc-result-with-scroll-up.png", {
    screen: "NormalInput", showingResult: true, display: "30",
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
    math2d: { type: "row", items: [{ type: "sup", base: "𝑥", exp: "2" }, "-𝑥"] },
  }],
  ["calc-results-and-errors/24-frac-2d-num-1-cursor.png", {
    screen: "NormalInput", indicators: ["IND_MATH", "IND_DEG"],
    math2d: {
      type: "frac",
      num: { type: "row", items: ["1", { type: "cursor", style: "insert" }] },
      den: { type: "placeholder", active: false },
    },
  }],
  ["calc-results-and-errors/25-calc-var-prompt-x.png", {
    screen: "CalcPrompt", inputLine: "𝑥+𝑦",
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_DOWN"],
    calcPrompt: { varName: "𝑥", value: "0" },
  }],
  ["calc-results-and-errors/26-result-mixed-fraction-2-1-3.png", {
    screen: "NormalInput", inputLine: "7÷3", showingResult: true,
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
    resultMath2d: { type: "mixed_frac", whole: "2", num: "1", den: "3" },
  }],
  ["calc-results-and-errors/27-result-dms-1-30-0.png", {
    screen: "NormalInput", inputLine: "1.5", showingResult: true, display: "1°30′0″",
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
  }],
  ["calc-results-and-errors/28-result-rec-2-60.png", {
    screen: "NormalInput", inputLine: "Rec(2,60)", showingResult: true, display: "𝑥=1,𝑦=1.732050808",
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
  }],
  ["calc-results-and-errors/29-calc-idle-with-history-up.png", {
    screen: "ModeIdle", indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
  }],
  ["calc-results-and-errors/30-result-eng-symbol-1200-comma.png", {
    screen: "NormalInput", inputLine: "1200", showingResult: true, display: "1,2𝐤",
    indicators: ["IND_MATH", "IND_DEG", "IND_ENG_SYM", "IND_SCROLL_UP"],
  }],
  ["modes-and-editors/66-complex-conjg-input.png", {
    screen: "NormalInput", inputLine: "Conjg(", cursorVisible: false,
    indicators: ["IND_MATH", "IND_DEG", "IND_COMPLEX_RECT"],
  }],
  ["modes-and-editors/14-table-fx-prompt-blank.png", {
    screen: "NormalInput", inputLine: "f(𝑥)=", cursorVisible: false,
    indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["modes-and-editors/15-table-fx-input-x-plus-6.png", {
    screen: "NormalInput", inputLine: "f(𝑥)=𝑥+6", cursorVisible: true,
    indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["modes-and-editors/16-table-gx-prompt.png", {
    screen: "NormalInput", inputLine: "g(𝑥)=", cursorVisible: true,
    indicators: ["IND_MATH", "IND_DEG"],
  }],
  ["modes-and-editors/17-table-gx-input-x2-minus-x.png", {
    screen: "NormalInput", indicators: ["IND_MATH", "IND_DEG"],
    math2d: { type: "row", items: ["g(𝑥)=", { type: "sup", base: "𝑥", exp: "2" }, "-𝑥", { type: "cursor", style: "insert" }] },
  }],
];

/**
 * Gate L6: the same official screens, fed exactly what a backend sends (linear text, character
 * cursor, IND_SCROLL_V + scroll flags) instead of a hand-written math2d tree.
 */
const SCROLL_UP = { up: true, down: false, left: false, right: false };
const typed = (inputLine, cursorIndex, extra = {}) => ({
  screen: "NormalInput", inputLine, cursorIndex, showingResult: false, display: "0", outputLines: [],
  indicators: ["IND_DEG", "IND_MATH"], ...extra,
});
const answered = (inputLine, display, extra = {}) => ({
  screen: "NormalInput", inputLine, cursorIndex: 0, showingResult: true, display, outputLines: [display],
  indicators: ["IND_DEG", "IND_MATH", "IND_SCROLL_V"], scroll: SCROLL_UP, ...extra,
});
const withHistory = { indicators: ["IND_DEG", "IND_MATH", "IND_SCROLL_V", "IND_SCROLL_H"], scroll: SCROLL_UP };

const BACKEND_FRAME_CASES = [
  ["primary-keys/04-primary-fraction-2d.png", typed("()/()", 1)],
  ["primary-keys/05-primary-sqrt-2d.png", typed("√()", 2)],
  ["primary-keys/09-primary-ln.png", typed("ln(", 3)],
  ["shift-keys/15-shift-abs-2d.png", typed("Abs()", 4)],
  ["calc-results-and-errors/24-frac-2d-num-1-cursor.png", typed("(1)/()", 2)],
  ["calc-results-and-errors/16-solve-equation-input.png", typed("x²-x=0", 6)],
  ["calc-results-and-errors/01-overflow-both-arrows-insert.png", typed("885500178886677555555", 16, withHistory)],
  ["calc-results-and-errors/04-overflow-both-arrows-overwrite.png", typed("885500178886677555555", 16, { ...withHistory, overwrite: true })],
  ["calc-results-and-errors/02-overflow-right-arrow-only.png", typed("885500178886677555555", 0, { ...withHistory, cursorVisible: false })],
  ["calc-results-and-errors/06-result-recurring-1div7.png", answered("1÷7", "0.(142857)")],
  ["calc-results-and-errors/07-result-scientific-2pow50.png", answered("2^(50)", "1.125899907×10^15")],
  ["calc-results-and-errors/08-result-2d-nested-sqrt-frac.png", answered("√(2+1/2)", "√10/2")],
  ["calc-results-and-errors/09-result-2d-sqrt-plus-frac.png", answered("√(2)+1/2", "(1+2√2)/2")],
  ["calc-results-and-errors/11-result-prime-fact-360.png", answered("360", "2^3×3^2×5")],
  ["calc-results-and-errors/12-result-pol-3-4.png", answered("Pol(3,4)", "r=5,θ=53.13010235")],
  ["calc-results-and-errors/19-calc-result-with-scroll-up.png", answered("x²-x", "30")],
  ["calc-results-and-errors/26-result-mixed-fraction-2-1-3.png", answered("7÷3", "2 1/3")],
].map(([ref, frame]) => [ref, normalizePixelDisplayFrame(frame)]);

/** Operand binding and cursor slots that no official capture covers. */
function runLinearMath2dChecks() {
  const show = (n) => {
    if (typeof n === "string") return n;
    switch (n.type) {
      case "row": return n.items.map(show).join("");
      case "text": return n.value;
      case "cursor": return n.style === "overwrite" ? `▸${n.char}` : "|";
      case "placeholder": return n.active ? "■" : "□";
      case "frac": return `{${show(n.num)}/${show(n.den)}}`;
      case "mixed_frac": return `${show(n.whole)}{${show(n.num)}/${show(n.den)}}`;
      case "sqrt": return `√[${show(n.inner)}]`;
      case "sup": return `${show(n.base)}^[${show(n.exp)}]`;
      case "abs": return `abs[${show(n.inner)}]`;
      case "paren": return `(${show(n.inner)}${n.closed ? ")" : ""}`;
      case "sci_exp": return `${n.mantissa}e${n.exponent}`;
      default: throw new Error(`Unexpected node ${n.type}`);
    }
  };
  const input = (line, cursorIndex, overwrite) => show(inputLineToMath2d(line, { cursorIndex, overwrite }));
  const result = (text) => show(resultToMath2d(text));
  const checks = [
    // The sign of a result is the short "−" of 38-eqn-poly2-root-x1.png, not the "-" between terms
    [input("1/2+1/3"), "{1/2}+{1/3}"],
    [input("2π/3"), "2{π/3}"],
    [input("sin(30)/2"), "{sin(30)/2}"],
    [input("sin⁻¹(1)/2"), "{sin^[-1](1)/2}"],
    [input("Asin(30)"), "Asin(30)"],
    [input("2^(5)/3²"), "{2^[5]/3^[2]}"],
    [input("1/2/3"), "{{1/2}/3}"],
    [input("(1+2)/(3)"), "{1+2/3}"],
    [input("(1/2)^(2)"), "({1/2})^[2]"],
    [input("5!/2"), "{5!/2}"],
    [input("-1/2"), "-{1/2}"],
    [input("1E5+1"), "1E5+1"],
    [input("sin(3"), "sin(3"],
    [input("4⁻¹"), "4^[-1]"],
    [input("", 0), "|"],
    [input("1/", 2), "{1/■}"],
    [input("1/2", 3), "{1/2|}"],
    [input("1/2+", 4), "{1/2}+|"],
    [input("1/2", 1), "{1|/2}"],
    [input("1/2", 0), "|{1/2}"],
    [input("(1)/(2)", 7), "{1/2}|"],
    [input("(1)/(2)", 6), "{1/2|}"],
    [input("2^()", 3), "2^[■]"],
    [input("√(2)", 4), "√[2]|"],
    [input("√(2)", 3), "√[2|]"],
    [input("123", 1, true), "1▸23"],
    [result("5/6"), "{5/6}"],
    [result("-3√2/2"), "−{3√[2]/2}"],
    [result("(√6-√2)/4"), "{√[6]-√[2]/4}"],
    [result("(1/2)π"), "{1/2}π"],
    [result("-2 1/3"), "−2{1/3}"],
    [result("1+√2"), "1+√[2]"],
    [result("-1.5×10^-12"), "−1.5e-12"],
  ];
  const bad = checks.filter(([got, want]) => got !== want);
  for (const [got, want] of bad) console.error(`[FAIL][L6] linear math: got ${got}, want ${want}`);
  console.log(`[${bad.length ? "FAIL" : "PASS"}] Gate L6b (operand binding & cursor slots): ${checks.length - bad.length}/${checks.length}`);
  return bad.length;
}

function runFullFrameSuite(gateLabel, cases, atlas, { maxAllowedDiffPct = 0 } = {}) {
  let diffTotal = 0;
  let dualityTotal = 0;
  let failed = 0;
  const pxPerFrame = IMAGE_WIDTH_3X * IMAGE_HEIGHT_3X;
  for (const [relPath, frame] of cases) {
    const gt = decodePngRgba(path.join(REF_ROOT, relPath));
    const light = renderDisplayFrameToRgba3x(frame, atlas, "light-pure-bw", { exactMode: true });
    const dark = renderDisplayFrameToRgba3x(frame, atlas, "dark-pure-bw", { exactMode: true });
    const res = compareRegion(light, gt.rgba, 0, 0, IMAGE_WIDTH_3X - 1, IMAGE_HEIGHT_3X - 1, 1);
    const dual = verifyLightDarkDuality(light, dark);
    const diffPct = (res.diffPixels / pxPerFrame) * 100;
    diffTotal += res.diffPixels;
    dualityTotal += dual;
    if (diffPct > maxAllowedDiffPct || dual > 0) {
      console.error(`[FAIL][${gateLabel}] ${relPath}: diffPixels=${res.diffPixels} (${diffPct.toFixed(3)}%), dualityMismatch=${dual}`);
      failed++;
    }
  }
  const totalPx = cases.length * pxPerFrame;
  const totalPct = (diffTotal / totalPx) * 100;
  console.log(
    `[${failed === 0 ? "PASS" : "FAIL"}] ${gateLabel}: ${cases.length - failed}/${cases.length} screens, totalDiffPixels=${diffTotal}/${totalPx} (${totalPct.toFixed(4)}%), dualityMismatch=${dualityTotal}`
  );
  return failed;
}

const GATE_L5_MODES_AND_GRIDS = [
  // Matrix (Mode 4)
  ["modes-and-editors/01-matrix-rows-prompt.png", {
    screen: "ListMenu", canGoBack: true,
    rows: ["MatA", "Number of Rows?", "", "Select 1~4"],
  }],
  ["modes-and-editors/02-matrix-cols-prompt.png", {
    screen: "ListMenu", canGoBack: true,
    rows: ["MatA", "Number of", { text: "Columns?", x: 55 }, "Select 1~4"],
  }],
  ["modes-and-editors/03-matrix-editor-2x2.png", {
    screen: "MatrixEditor", title: "MatA=", indicators: ["IND_DEG"],
    cells: [["0", "0"], ["0", "0"]], activeRow: 0, activeCol: 0, activeValue: "0",
  }],
  ["modes-and-editors/04-matrix-calc-idle.png", {
    screen: "ModeIdle", indicators: ["IND_DEG"], modeLabelBottomRight: "Matrix",
  }],

  // Vector (Mode 5)
  ["modes-and-editors/83-vector-dimension-prompt.png", {
    screen: "ListMenu", canGoBack: true,
    rows: ["VctA", "Dimension?", "", "Select 2~3"],
  }],
  ["modes-and-editors/84-vector-editor-vcta-3d.png", {
    screen: "VectorEditor", title: "VctA=", indicators: ["IND_DEG"],
    cells: [["0"], ["0"], ["0"]], activeRow: 0, activeCol: 0, activeValue: "0",
  }],
  ["modes-and-editors/85-vector-result-vctans-3d.png", {
    screen: "VectorAns", title: "VctAns=", indicators: ["IND_DEG"],
    cells: [["2"], ["4"], ["6"]], activeRow: 0, activeCol: 0, activeValue: "2",
  }],

  // Statistics 1-Var (Mode 6)
  ["modes-and-editors/08-stat-1var-table-empty.png", {
    screen: "StatTable", indicators: ["IND_DEG"], headers: ["x"],
    rows: [[""], [""], [""], [""]], activeRow: 0, activeCol: 0, activeValue: "",
  }],
  ["modes-and-editors/10-stat-1var-table-row1-eq-2.png", {
    screen: "StatTable", indicators: ["IND_DEG"], headers: ["x"],
    rows: [["2"], [""], [""], [""]], activeRow: 1, activeCol: 0, activeValue: "",
  }],
  ["modes-and-editors/11-stat-1var-calc-idle.png", {
    screen: "ModeIdle", indicators: ["IND_DEG"], cursorVisible: true,
    modeLabelBottomRight: ["Statistics", "1-Variable"],
  }],
  ["modes-and-editors/13-stat-1var-calc-results-p1.png", {
    screen: "StatCalcResults", indicators: ["IND_SCROLL_LEFT"],
    pageIndex: 0, totalPages: 3,
    rows: [
      { label: "ẋ", value: "2.5" },
      { label: "Σx", value: "5" },
      { label: "Σx²", value: "13" },
      { label: "σ²x", value: "0.25" },
      { label: "σx", value: "0.5" },
      { label: "s²x", value: "0.5" },
    ],
  }],

  // Distribution (Mode 7)
  ["modes-and-editors/86-dist-normal-pd-input.png", {
    screen: "ParamForm", indicators: ["IND_DEG"], title: "Normal PD",
    fields: [" x    :2", " σ    :3", " μ    :4"], activeIndex: 2,
  }],
  ["modes-and-editors/87-dist-normal-pd-result.png", {
    screen: "NormalInput", inputLine: "p=", showingResult: true, display: "0.1064826685",
    indicators: ["IND_DEG"],
  }],

  // Table (Mode 8)
  ["modes-and-editors/18-table-range-dialog.png", {
    screen: "ParamForm", indicators: ["IND_MATH", "IND_DEG"], title: "Table Range",
    fields: [" Start:1", " End  :5", " Step :1"], activeIndex: 0,
  }],
  ["modes-and-editors/19-table-output-3col-grid.png", {
    screen: "TableGrid", indicators: ["IND_MATH", "IND_DEG"],
    headers: ["𝑥", "f(𝑥)", "g(𝑥)"],
    rows: [["1", "7", "0"], ["2", "8", "2"], ["3", "9", "6"], ["4", "10", "12"]],
    activeRow: 0, activeCol: 0, activeValue: "1",
  }],

  // Complex 2D Results (Mode 2)
  ["modes-and-editors/77-complex-result-rect-2d.png", {
    screen: "NormalInput", inputLine: "(1+𝑖)÷2", showingResult: true,
    indicators: ["IND_MATH", "IND_DEG", "IND_COMPLEX_RECT", "IND_SCROLL_UP"],
    resultMath2d: {
      type: "row",
      items: [
        { type: "frac", marginL: 0, marginR: 0, num: "1", den: "2" },
        "+",
        { type: "frac", marginL: 1, marginR: 0, num: "1", den: "2" },
        "𝑖",
      ],
    },
  }],
  ["modes-and-editors/78-complex-result-polar-2d.png", {
    screen: "NormalInput", inputLine: "Ans▸r∠θ", showingResult: true,
    indicators: ["IND_MATH", "IND_DEG", "IND_COMPLEX_RECT", "IND_SCROLL_UP"],
    resultMath2d: {
      type: "row",
      items: [
        { type: "frac", marginL: 0, num: { type: "sqrt", inner: "2" }, den: "2" },
        "∠45",
      ],
    },
  }],

  // Base-N [Dec]/[Hex]/[Bin] 32-bit/[Oct] (Mode 3)
  ["modes-and-editors/79-basen-result-dec-255.png", {
    screen: "BaseN", baseTag: "[Dec]", inputLine: "255", display: "255",
    indicators: ["IND_SCROLL_UP"],
  }],
  ["modes-and-editors/80-basen-result-hex-ff.png", {
    screen: "BaseN", baseTag: "[Hex]", inputLine: "255", display: "000000𝐅𝐅",
    indicators: ["IND_SCROLL_UP"],
  }],
  ["modes-and-editors/81-basen-result-bin-32bit.png", {
    screen: "BaseN", baseTag: "[Bin]", inputLine: "255",
    binRows: [["0000", "0000", "0000", "0000"], ["0000", "0000", "1111", "1111"]],
    indicators: ["IND_SCROLL_UP"],
  }],
  ["modes-and-editors/82-basen-result-oct-377.png", {
    screen: "BaseN", baseTag: "[Oct]", inputLine: "255", display: "00000000377",
    indicators: ["IND_SCROLL_UP"],
  }],

  // Verify (Mode B)
  ["modes-and-editors/72-verify-optn-p1.png", {
    screen: "ListMenu", pageIndex: 0, totalPages: 2, rightColX: 88,
    rows: [{ left: "1:=", right: "2:≠" }, { left: "3:>", right: "4:<" }, { left: "5:≥", right: "6:≤" }],
  }],
  ["modes-and-editors/73-verify-result-true.png", {
    screen: "NormalInput", inputLine: "2+3=5", showingResult: true, display: "True",
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
  }],
  ["modes-and-editors/74-verify-result-false.png", {
    screen: "NormalInput", inputLine: "2+3=6", showingResult: true, display: "False",
    indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
  }],

  // Ratio (Mode C)
  ["modes-and-editors/75-ratio-editor-active-d.png", {
    screen: "RatioEditor", indicators: ["IND_MATH", "IND_DEG"],
    variant: "A:B=X:D", cells: ["2", "3", "6"], activeIndex: 2, activeValue: "6",
  }],
  ["modes-and-editors/76-ratio-editor-active-a.png", {
    screen: "RatioEditor", indicators: ["IND_MATH", "IND_DEG"],
    variant: "A:B=X:D", cells: ["0", "0", "0"], activeIndex: 0, activeValue: "0",
  }],

  // Equation/Func: Simul 2-3 unknowns + Polynomial deg 2-3 + Roots + Extrema (Mode 9)
  ["modes-and-editors/23-eqn-simul-unknowns-prompt.png", {
    screen: "ListMenu", canGoBack: true,
    rows: ["Simul Equation", "Number of", { text: "Unknowns?", x: 55 }, "Select 2~4"],
  }],
  ["modes-and-editors/24-eqn-simul2-grid-init.png", {
    screen: "SimulGrid", indicators: ["IND_MATH", "IND_DEG"],
    activeRow: 0, activeCol: 0, activeValue: "0",
    rows: [
      [
        { value: "0", suffix: [{ x: 52, text: "x" }, { x: 65, text: "+" }] },
        { value: "0", suffix: [{ x: 113, text: "y" }, { x: 121, text: "=" }] },
        { value: "0" },
      ],
      [
        { value: "0", suffix: [{ x: 52, text: "x" }, { x: 65, text: "+" }] },
        { value: "0", suffix: [{ x: 113, text: "y" }, { x: 121, text: "=" }] },
        { value: "0" },
      ],
    ],
  }],
  ["modes-and-editors/29-eqn-simul2-root-x.png", {
    screen: "EquationResult", indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_DOWN"],
    headerLines: [{ text: "x=", x: 0, y: 0 }], display: "−1",
  }],
  ["modes-and-editors/30-eqn-simul2-root-y.png", {
    screen: "EquationResult", indicators: ["IND_MATH", "IND_DEG", "IND_SCROLL_UP"],
    headerLines: [{ text: "y=", x: 0, y: 0 }], display: "2",
  }],
  ["modes-and-editors/31-eqn-simul3-grid-left.png", {
    screen: "SimulGrid", indicators: ["IND_MATH", "IND_DEG"],
    activeRow: 0, activeCol: 0, activeValue: "0",
    rows: [
      [
        { value: "0", suffix: [{ x: 52, text: "x" }, { x: 65, text: "+" }] },
        { value: "0", suffix: [{ x: 113, text: "y" }, { x: 127, text: "+" }] },
        { value: "0", suffix: [{ x: 175, text: "z" }] },
      ],
      [
        { value: "0", suffix: [{ x: 52, text: "x" }, { x: 65, text: "+" }] },
        { value: "0", suffix: [{ x: 113, text: "y" }, { x: 127, text: "+" }] },
        { value: "0", suffix: [{ x: 175, text: "z" }] },
      ],
      [
        { value: "0", suffix: [{ x: 52, text: "x" }, { x: 65, text: "+" }] },
        { value: "0", suffix: [{ x: 113, text: "y" }, { x: 127, text: "+" }] },
        { value: "0", suffix: [{ x: 175, text: "z" }] },
      ],
    ],
  }],
  ["modes-and-editors/36-eqn-poly-degree-prompt.png", {
    screen: "ListMenu", canGoBack: true,
    rows: ["Polynomial", "Degree?", "", "Select 2~4"],
  }],
  ["modes-and-editors/37-eqn-poly2-editor-init.png", {
    screen: "PolyEditor", indicators: ["IND_MATH", "IND_DEG", "IND_COMPLEX_RECT"],
    template: "ax²+bx+c", activeRow: 0, activeCol: 0, activeValue: "0",
    coeffRows: [
      {
        cols: [
          { value: "0", suffix: "x²+" },
          { value: "0", suffix: "x +" },
          { value: "0" },
        ],
      },
    ],
  }],
  ["modes-and-editors/38-eqn-poly2-root-x1.png", {
    screen: "EquationResult", indicators: ["IND_MATH", "IND_DEG", "IND_COMPLEX_RECT", "IND_SCROLL_DOWN"],
    headerLines: ["ax²+bx+c=0", "x₁="], display: "−1",
  }],
  ["modes-and-editors/39-eqn-poly2-root-x2.png", {
    screen: "EquationResult", indicators: ["IND_MATH", "IND_DEG", "IND_COMPLEX_RECT", "IND_SCROLL_DOWN", "IND_SCROLL_UP"],
    headerLines: ["ax²+bx+c=0", "x₂="], display: "−2",
  }],
  ["modes-and-editors/40-eqn-poly2-min-x.png", {
    screen: "EquationResult", indicators: ["IND_MATH", "IND_DEG", "IND_COMPLEX_RECT", "IND_SCROLL_DOWN", "IND_SCROLL_UP"],
    headerLines: ["Min of y=ax²+bx+c", "x="],
    resultMath2d: { type: "row", items: ["−", { type: "frac", marginL: 1, num: "3", den: "2" }] },
  }],
  ["modes-and-editors/41-eqn-poly2-min-y.png", {
    screen: "EquationResult", indicators: ["IND_MATH", "IND_DEG", "IND_COMPLEX_RECT", "IND_SCROLL_UP"],
    headerLines: ["Min of y=ax²+bx+c", "y="],
    resultMath2d: { type: "row", items: ["−", { type: "frac", marginL: 1, num: "1", den: "4" }] },
  }],
  ["modes-and-editors/42-eqn-poly3-editor-init.png", {
    screen: "PolyEditor", indicators: ["IND_MATH", "IND_DEG", "IND_COMPLEX_RECT"],
    template: "ax³+bx²+cx+d", activeRow: 0, activeCol: 0, activeValue: "0",
    coeffRows: [
      {
        cols: [
          { value: "0", suffix: "x³+" },
          { value: "0", suffix: "x²+" },
          { value: "0", suffix: "x" },
        ],
      },
      { prefix: "+", cols: [{ value: "0" }] },
    ],
  }],
  ["modes-and-editors/47-eqn-poly3-local-max-x.png", {
    screen: "EquationResult", indicators: ["IND_MATH", "IND_DEG", "IND_COMPLEX_RECT", "IND_SCROLL_DOWN", "IND_SCROLL_UP"],
    headerLines: ["Local Max of", "y=ax³+bx²+cx+d", "x="],
    resultMath2d: {
      type: "frac", marginL: 0,
      num: { type: "row", items: ["−3-", { type: "sqrt", inner: "3" }] },
      den: "3",
    },
  }],

  // Inequality deg 2-4 (Mode A)
  ["modes-and-editors/51-ineq-deg2-sign-select.png", {
    screen: "ListMenu", canGoBack: true,
    rows: ["1:ax²+bx+c>0", "2:ax²+bx+c<0", "3:ax²+bx+c≥0", "4:ax²+bx+c≤0"],
  }],
  ["modes-and-editors/52-ineq-deg2-gt-editor-empty.png", {
    screen: "IneqEditor", indicators: ["IND_MATH", "IND_DEG"],
    template: "ax²+bx+c>0", activeRow: 0, activeCol: 0, activeValue: "0",
    coeffRows: [
      {
        cols: [
          { value: "0", suffix: "x²+" },
          { value: "0", suffix: "x +" },
          { value: "0", suffix: [{ x: 178, text: ">" }, { x: 186, text: "0" }] },
        ],
      },
    ],
  }],
  ["modes-and-editors/53-ineq-solution-all-real.png", {
    screen: "EquationResult", indicators: ["IND_MATH", "IND_DEG"],
    headerLines: [], display: "All Real Numbers",
  }],
  ["modes-and-editors/54-ineq-deg2-gt-solution.png", {
    screen: "EquationResult", indicators: ["IND_MATH", "IND_DEG"],
    headerLines: ["x<a,b<x"], display: "x<1,5<x",
  }],
  ["modes-and-editors/60-ineq-deg4-sign-select.png", {
    screen: "ListMenu", canGoBack: true,
    rows: ["1:ax⁴+bx³+•••+e>0", "2:ax⁴+bx³+•••+e<0", "3:ax⁴+bx³+•••+e≥0", "4:ax⁴+bx³+•••+e≤0"],
  }],
  ["modes-and-editors/88-ratio-result-x-4.png", {
    screen: "EquationResult", indicators: ["IND_MATH", "IND_DEG"],
    headerLines: [{ text: "X=", x: 0, y: 0 }], display: "4",
  }],
  ["modes-and-editors/89-matrix-result-matans-2x2.png", {
    screen: "MatrixAns", title: "MatAns=", indicators: ["IND_DEG"],
    cells: [["2", "4"], ["6", "8"]], activeRow: 0, activeCol: 0, activeValue: "2",
  }],
];

/** Font, annunciator and menu-tile atlas extracted from the official captures. */
export function loadLcdAtlas() {
  return compileLcdAtlas({
    annunciatorsJson: readJson(path.join(ASSETS_DIR, "annunciators-3x-alpha.json")),
    menuTilesJson: readJson(path.join(ASSETS_DIR, "menu-tiles-1bit.json")),
    primaryFontJson: readJson(path.join(ASSETS_DIR, "font-primary-11x13.json")),
    compactFontJson: readJson(path.join(ASSETS_DIR, "font-compact-6x9.json")),
    miniFontJson: readJson(path.join(ASSETS_DIR, "font-mini-6x7.json")),
  });
}

function main() {
  const atlas = loadLcdAtlas();

  const manifest = readJson(path.join(REF_ROOT, "MANIFEST.json"));
  let failures = 0;

  // --- Gate L1: Top-bar annunciator strip (y=0..26) across ALL Tier A PNGs ---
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
      const res = compareRegion(rendered, gt.rgba, 0, 0, IMAGE_WIDTH_3X - 1, 26, 1);
      l1Count++;
      l1TotalDiffPx += res.diffPixels;
      if (res.mae > l1MaxMae) l1MaxMae = res.mae;
      if (res.diffPixels > 0) {
        console.error(`[FAIL][L1] Top-bar mismatch on ${scr.path}: diffPixels=${res.diffPixels}, anns=${JSON.stringify(scr.active_annunciators)}`);
        failures++;
      }
    }
  }
  console.log(`[${l1TotalDiffPx === 0 ? "PASS" : "FAIL"}] Gate L1 (17/17 Hardware Annunciator Strip): ${l1Count}/${l1Count} Tier A PNGs verified, diffPixels=${l1TotalDiffPx}, maxMAE=${l1MaxMae.toFixed(5)}/255`);

  // --- Gate L2a: 12/12 MainMenu ---
  const modeCodes = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C"];
  const menuCases = manifest.categories.menu.screens.map((scr, i) => [
    scr.path.replace(/^00-official-sources\/lcd-references\//, ""),
    { screen: "MainMenu", mode: scr.token, modeCode: modeCodes[i], selectedIndex: i, indicators: [] },
  ]);
  failures += runFullFrameSuite("Gate L2a (12/12 MainMenu 582x219)", menuCases, atlas);

  // --- Gate L2b: 13/14 Mode Entry ---
  failures += runFullFrameSuite("Gate L2b (13/14 Mode Entry 582x219)", GATE_L2B_MODE_ENTRY, atlas);

  // --- Gate L3a: 35/36 SETUP + RESET + Contrast + Indicators ---
  failures += runFullFrameSuite("Gate L3a (35/36 SETUP/RESET/Contrast 582x219)", GATE_L3A_SETUP_AND_RESET, atlas);

  // --- Gate L3b: 29/29 Errors, OPTN, CONST/CONV, RECALL, Prompts ---
  failures += runFullFrameSuite("Gate L3b (29/29 Errors/OPTN/CONST/CONV/RECALL 582x219)", GATE_L3B_ERRORS_OPTN_DIALOGS, atlas);

  // --- Gate L4: 59 Calc, 2D Math, Overflow, Cursors, SOLVE/CALC, DMS, Mixed Frac, Eng Symbol ---
  failures += runFullFrameSuite("Gate L4 (59/59 Calc/2D Math/Overflow/Cursors/SOLVE/CALC 582x219)", GATE_L4_CALC_AND_2D_MATH, atlas);

  // --- Gate L5: 46 Grids, Matrix/MatAns, Vector/VctAns, Stat, Table, Ratio, Dist, Base-N, Verify, Complex, Simul, Poly, Ineq ---
  failures += runFullFrameSuite("Gate L5 (46/46 All 12 Modes Grids/Tables/Eqn/Ineq 582x219)", GATE_L5_MODES_AND_GRIDS, atlas);

  // Gate L6: official screens driven by backend-format frames
  failures += runFullFrameSuite("Gate L6a (Backend text frames -> 2D Math 582x219)", BACKEND_FRAME_CASES, atlas);
  failures += runLinearMath2dChecks();

  const totalFullFrames =
    menuCases.length +
    GATE_L2B_MODE_ENTRY.length +
    GATE_L3A_SETUP_AND_RESET.length +
    GATE_L3B_ERRORS_OPTN_DIALOGS.length +
    GATE_L4_CALC_AND_2D_MATH.length +
    GATE_L5_MODES_AND_GRIDS.length;
  console.log(`[${failures === 0 ? "PASS" : "FAIL"}] TOTAL LCD PIXEL-EXACT COVERAGE: ${totalFullFrames} full 582x219 screens + ${l1Count} top-bars verified (failures=${failures})`);

  if (failures > 0) process.exit(1);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
