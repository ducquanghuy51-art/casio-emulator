/**
 * Browser DOM / SVG `<lcd-slot>` Canvas Adapter for Casio fx-580VN X Pixel-Exact LCD Engine (DES-005 / PLAN-005 M-LCD-5)
 *
 * Mounts cleanly into EITHER:
 *   - Faceplate SVG `<svg data-lcd-slot="true">` via `<foreignObject x="0" y="0" width="194" height="73">`
 *   - HTML `<div>` host (Presenter / Component Workbench) via self-contained `<svg viewBox="0 0 194 73">`
 *
 * Zero external dependencies. Renders deterministic 582x219 (3x) ImageData onto a pixelated <canvas>
 * for both Light (STN) and Dark (OLED) themes from the exact same 194x73 LcdFramebuffer.
 */

import { loadLcdAtlasFromUrl, compileLcdAtlas } from "./atlas-loader.mjs";
import {
  LcdFramebuffer,
  LCD_LOGICAL_WIDTH,
  LCD_LOGICAL_HEIGHT,
  IMAGE_WIDTH_3X,
  IMAGE_HEIGHT_3X,
} from "./framebuffer.mjs";
import { resolveTheme, themeAtContrast } from "./themes.mjs";
import { inputLineToCells, inputLineToMath2d, modeSymbols, resultToMath2d } from "./linear-math2d.mjs";
import { renderDisplayFrameToFramebuffer } from "./index.mjs";
import { frameFromView } from "./view-frames.mjs";

const SVG_NS = "http://www.w3.org/2000/svg";
const XHTML_NS = "http://www.w3.org/1999/xhtml";

const THEME_ALIASES = Object.freeze({
  "stn-classic": "light-stn",
  "stn": "light-stn",
  "light": "light-stn",
  "light-stn": "light-stn",
  "light-pure-bw": "light-pure-bw",
  "oled-cyan": "dark-oled-cyan",
  "dark-oled-cyan": "dark-oled-cyan",
  "dark": "dark-oled-cyan",
  "oled-amber": "dark-oled-amber",
  "dark-oled-amber": "dark-oled-amber",
  "oled-emerald": "dark-oled-emerald",
  "dark-oled-emerald": "dark-oled-emerald",
  "dark-pure-bw": "dark-pure-bw",
});

function resolveThemeAlias(themeId, fallback) {
  if (typeof themeId === "string" && THEME_ALIASES[themeId]) {
    return THEME_ALIASES[themeId];
  }
  return fallback;
}

function backgroundHex(theme) {
  return `#${theme.bg.map((c) => c.toString(16).padStart(2, "0")).join("")}`;
}

function elSvg(tag, attrs = {}) {
  const n = document.createElementNS(SVG_NS, tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v !== null && v !== undefined) n.setAttribute(k, String(v));
  }
  return n;
}

/**
 * SSOT indicators IND_SCROLL_V / IND_SCROLL_H cover a direction pair, while the glass has separate
 * ▲, ▼ and ◀ electrodes. ▲/▼ follow `scroll`; horizontal overflow is drawn in the dot matrix instead.
 */
function toHardwareIndicators({ indicators, scroll }) {
  if (!Array.isArray(indicators) || !indicators.includes("IND_SCROLL_V")) return indicators;
  const out = indicators.filter((id) => id !== "IND_SCROLL_V");
  if (scroll?.up ?? true) out.push("IND_SCROLL_UP");
  if (scroll?.down ?? !scroll) out.push("IND_SCROLL_DOWN");
  return out;
}

/**
 * Normalizes backend / legacy workbench DisplayFrame objects into pixel-exact engine frames.
 */
export function normalizePixelDisplayFrame(backendFrame) {
  const rawFrame =
    backendFrame && typeof backendFrame === "object"
      ? { ...backendFrame, indicators: toHardwareIndicators(backendFrame) }
      : backendFrame;
  if (!rawFrame || typeof rawFrame !== "object") {
    return { screen: "ModeIdle", indicators: ["IND_MATH", "IND_DEG"] };
  }

  const mapped = frameFromView(rawFrame);
  if (mapped) return mapped;

  const screen = rawFrame.screen || "NormalInput";

  if (screen === "ErrorOverlay" || screen === "ErrorScreen") {
    return {
      ...rawFrame,
      screen: "ErrorScreen",
      errorCode: rawFrame.error?.code || rawFrame.errorCode || rawFrame.display || "Math ERROR",
    };
  }

  if (screen === "MainMenu") {
    const order = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C"];
    const modeCode =
      rawFrame.modeCode ||
      (Number.isInteger(rawFrame.selectedIndex) ? order[rawFrame.selectedIndex] : "1") ||
      "1";
    return {
      ...rawFrame,
      screen: "MainMenu",
      modeCode,
      indicators: Array.isArray(rawFrame.indicators) ? rawFrame.indicators : [],
    };
  }

  if (screen === "NormalInput" || screen === "CalcScreen" || rawFrame.view?.kind === "input") {
    let inputLine = rawFrame.inputLine ?? "";
    let display = rawFrame.display ?? null;
    inputLine = modeSymbols(inputLine, rawFrame.mode);
    if (typeof display === "string") display = modeSymbols(display, rawFrame.mode);
    // 73-verify-result-true.png
    if (rawFrame.mode === "Verify") display = { TRUE: "True", FALSE: "False" }[display] ?? display;
    // Fixed text before the expression (`f(𝑥)=`) moves the cursor of a LineI line
    const prefix = rawFrame.view?.prefix ?? "";
    const isBaseN = rawFrame.mode === "Base-N";
    let cursorIndex = rawFrame.cursorIndex ?? Array.from(String(inputLine)).length;
    if (isBaseN) {
      // "1010and1100", bold digits A–F: manual, pp. 96–98
      cursorIndex -= inputLine.slice(0, cursorIndex).split(" ").length - 1;
      inputLine = inputLine.replaceAll(" ", "");
      if (rawFrame.baseNRadix === "HEX") {
        inputLine = inputLine.replace(/[A-F](?!ns)/g, (digit) => HEX_LETTERS[digit]);
      }
    }
    return {
      ...rawFrame,
      screen: isBaseN ? "BaseN" : "NormalInput",
      inputLine: prefix + inputLine,
      cursorIndex: cursorIndex + Array.from(prefix).length,
      display,
      autoScroll: true,
      modeLabel: rawFrame.view?.modeLabel,
      ...(isBaseN ? baseNFields(rawFrame) : {}),
      ...(rawFrame.indicators?.includes("IND_MATH")
        ? buildMath2dFields(rawFrame, inputLine, display, prefix)
        : isBaseN ? {} : buildLinearFields(rawFrame, inputLine, display, prefix)),
    };
  }

  return rawFrame;
}

/** Digits of a 32-bit value. */
const BASE_N_WIDTH = { HEX: 8, OCT: 11 };
const HEX_LETTERS = { A: "𝗔", B: "𝗕", C: "𝗖", D: "𝗗", E: "𝗘", F: "𝗙" };

/**
 * Base-N writes the active base above the input, hexadecimal and octal values with leading zeros
 * and binary values as 32 digits in groups of four.
 */
function baseNFields({ baseNRadix, display, showingResult }) {
  const radix = String(baseNRadix || "DEC");
  const fields = { baseTag: `[${radix[0]}${radix.slice(1).toLowerCase()}]` };
  if (showingResult && radix === "BIN" && /^[01]{1,32}$/.test(display ?? "")) {
    const nibbles = display.padStart(32, "0").match(/.{4}/g);
    fields.binRows = [nibbles.slice(0, 4), nibbles.slice(4)];
  } else if (showingResult && BASE_N_WIDTH[radix] && /^[0-9A-F]+$/.test(display ?? "")) {
    fields.display = display.padStart(BASE_N_WIDTH[radix], "0").replace(/[A-F]/g, (d) => HEX_LETTERS[d]);
  }
  return fields;
}

/** `r=5, θ=53.1` and `3, R=2` are written without the space: 12-result-pol-3-4.png, 10-result-div-remainder.png */
const resultText = (frame, display) => {
  const text = display ?? frame.outputLines?.[0] ?? "";
  if (!frame.showingResult) return "";
  // The names of a pair are in the letters of the variables: 28-result-rec-2-60.png
  return String(text).replaceAll(", ", ",").replace(/^x=(.*),y=/, "𝑥=$1,𝑦=");
};

/** LineI writes the line as text, 17 characters to a row, and the results below it. */
function buildLinearFields(frame, inputLine, display, prefix) {
  const line = inputLineToCells(prefix + inputLine, {
    cursorIndex: frame.cursorIndex === undefined ? null : frame.cursorIndex + Array.from(prefix).length,
  });
  const showCursor = frame.cursorVisible ?? !frame.showingResult;
  // A line of statements has a result for each: manual, p. 39
  const before = frame.showingResult ? (frame.outputLines ?? []).slice(0, -1) : [];
  return {
    linear: {
      cells: line.cells,
      cursor: showCursor ? line.cursor ?? line.cells.length : null,
      overwrite: Boolean(frame.overwrite),
      lineNearlyFull: Boolean(frame.lineNearlyFull),
      results: [...before.map((text) => modeSymbols(text, frame.mode)), resultText(frame, display)].flatMap(resultRows),
      // Statistics, manual, p. 130: the calculations before this one
      transcript: (frame.view?.transcript ?? []).map(([expression, result]) => ({
        cells: inputLineToCells(expression).cells,
        results: resultRows(result),
      })),
    },
  };
}

/** `r=` and `θ=` take a row each, with the value on the right: manual, pp. 43, 68–69 */
function resultRows(text) {
  const pair = text.match(/^([r𝑥])=(.*),([θ𝑦])=(.*)$/u) ?? text.match(/^()(\d+),(R)=(.+)$/);
  if (!pair) return text === "" ? [] : [{ label: "", value: text }];
  return [[pair[1], pair[2]], [pair[3], pair[4]]].map(([label, value]) => ({
    label: label && `${label}=`, value,
  }));
}

/** MathI/MathO content arrives as linear text; supply the 2D trees unless the backend already did. */
function buildMath2dFields(frame, inputLine, display, prefix) {
  const result = resultText(frame, display);
  const input =
    frame.math2d ??
    inputLineToMath2d(inputLine, {
      cursorIndex: frame.showingResult ? null : frame.cursorIndex ?? Array.from(String(inputLine)).length,
      overwrite: Boolean(frame.overwrite),
      lineNearlyFull: Boolean(frame.lineNearlyFull),
      hidden: frame.cursorVisible === false,
    });
  return {
    math2d: prefix ? { type: "row", items: [prefix, input] } : input,
    resultMath2d:
      frame.resultMath2d ??
      (result === "" ? undefined : resultToMath2d(result)),
  };
}

const atlasCache = new Map();

export async function resolveAtlas(options = {}) {
  if (options.assets?.compiledAtlas) return options.assets.compiledAtlas;
  if (options.assets?.annunciatorsJson) {
    return compileLcdAtlas(options.assets);
  }
  const specBase = options.specBaseUrl
    ? new URL(options.specBaseUrl, import.meta.url)
    : new URL("../../", import.meta.url);
  const assetsUrl = new URL("02-extracted-blueprint/lcd-assets/", specBase);
  const key = assetsUrl.href;
  if (!atlasCache.has(key)) {
    atlasCache.set(key, loadLcdAtlasFromUrl(assetsUrl));
  }
  return atlasCache.get(key);
}

/**
 * Mounts a pixel-exact Casio fx-580VN X LCD instance into `lcdSlotEl`.
 */
export async function mountPixelExactLcd(lcdSlotEl, ctx = {}, {
  pluginId,
  modelId = "casio-fx580vnx",
  defaultTheme = "light-stn",
  allowedThemes = null,
} = {}) {
  if (!lcdSlotEl) throw new TypeError(`${pluginId}: lcdSlotEl is required`);

  const atlas = await resolveAtlas(ctx.options);
  let themeId = resolveThemeAlias(ctx.options?.theme, defaultTheme);
  if (allowedThemes && !allowedThemes.includes(themeId)) {
    themeId = defaultTheme;
  }

  const isSvgSlot = lcdSlotEl.namespaceURI === SVG_NS && lcdSlotEl.tagName.toLowerCase() === "svg";
  let targetSvg;
  let ownsSvg = false;
  if (isSvgSlot) {
    targetSvg = lcdSlotEl;
    targetSvg.setAttribute("viewBox", `0 0 ${LCD_LOGICAL_WIDTH} ${LCD_LOGICAL_HEIGHT}`);
    targetSvg.setAttribute("data-lcd-id", pluginId);
    targetSvg.setAttribute("data-pixel-exact", "true");
    targetSvg.replaceChildren();
  } else {
    targetSvg = elSvg("svg", {
      xmlns: SVG_NS,
      viewBox: `0 0 ${LCD_LOGICAL_WIDTH} ${LCD_LOGICAL_HEIGHT}`,
      preserveAspectRatio: "xMidYMid meet",
      "data-lcd-id": pluginId,
      "data-pixel-exact": "true",
      style: "width:100%;height:100%;display:block;",
    });
    lcdSlotEl.replaceChildren(targetSvg);
    // The glass is 194x73 (annunciator strip + dot matrix): let the host frame match it, without side bars
    lcdSlotEl.style.setProperty("--lcd-aspect", `${LCD_LOGICAL_WIDTH} / ${LCD_LOGICAL_HEIGHT}`);
    ownsSvg = true;
  }

  const bgRect = elSvg("rect", {
    x: 0,
    y: 0,
    width: LCD_LOGICAL_WIDTH,
    height: LCD_LOGICAL_HEIGHT,
    fill: backgroundHex(resolveTheme(themeId)),
  });

  const fo = elSvg("foreignObject", {
    x: 0,
    y: 0,
    width: LCD_LOGICAL_WIDTH,
    height: LCD_LOGICAL_HEIGHT,
  });

  const canvas = document.createElementNS(XHTML_NS, "canvas");
  canvas.width = IMAGE_WIDTH_3X;
  canvas.height = IMAGE_HEIGHT_3X;
  canvas.setAttribute("data-lcd-canvas", "true");
  canvas.style.cssText =
    "width:100%;height:100%;display:block;image-rendering:pixelated;image-rendering:crisp-edges;";
  fo.appendChild(canvas);
  targetSvg.append(bgRect, fo);

  const ctx2d = canvas.getContext("2d", { alpha: false });
  const fb = new LcdFramebuffer();
  let lastOpts = {};
  let contrast;
  let reportedThemeId = null;

  function compositeToCanvas(opts = {}) {
    const theme = resolveTheme(themeId);
    bgRect.setAttribute("fill", backgroundHex(theme));
    targetSvg.setAttribute("data-lcd-theme", theme.id);
    if (theme.id !== reportedThemeId) {
      reportedThemeId = theme.id;
      // The glass around the dots does not follow the contrast
      ctx.onBackgroundChange?.(backgroundHex(theme));
    }
    if (!ctx2d) return;
    const rgba = fb.compositeRgba3x(atlas, themeAtContrast(theme, contrast), {
      exactMode: Boolean(opts.exactMode),
      subpixelGrid: opts.subpixelGrid !== false && !opts.exactMode,
    });
    const imgData = new ImageData(rgba, IMAGE_WIDTH_3X, IMAGE_HEIGHT_3X);
    ctx2d.putImageData(imgData, 0, 0);
  }

  function paint(rawFrame, opts = {}) {
    lastOpts = opts;
    contrast = rawFrame?.contrast;
    const normalized = normalizePixelDisplayFrame(rawFrame);
    renderDisplayFrameToFramebuffer(fb, normalized, atlas);
    compositeToCanvas(opts);
  }

  // Initial clear frame so canvas is never uninitialized
  fb.clear();
  compositeToCanvas({});

  return {
    id: pluginId,
    modelId,
    render(frame, opts = {}) {
      paint(frame, opts);
    },
    setTheme(nextThemeId) {
      const resolved = resolveThemeAlias(nextThemeId, null);
      if (!resolved) return;
      if (allowedThemes && !allowedThemes.includes(resolved)) return;
      themeId = resolved;
      compositeToCanvas(lastOpts);
    },
    getTheme() {
      return themeId;
    },
    getFramebuffer() {
      return fb;
    },
    destroy() {
      if (ownsSvg) {
        targetSvg.remove();
        lcdSlotEl.style.removeProperty("--lcd-aspect");
      }
      else targetSvg.replaceChildren();
    },
  };
}
