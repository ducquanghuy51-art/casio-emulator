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
import { resolveTheme } from "./themes.mjs";
import { inputLineToMath2d, resultToMath2d } from "./linear-math2d.mjs";
import { renderDisplayFrameToFramebuffer } from "./index.mjs";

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

  if ((screen === "SetupMenu" || screen === "ListMenu") && !Array.isArray(rawFrame.rows)) {
    const lines = Array.isArray(rawFrame.outputLines) ? rawFrame.outputLines : [];
    const rows = lines.map((l) => String(l).slice(0, 17));
    let pageIndex = rawFrame.pageIndex ?? 0;
    let totalPages = rawFrame.totalPages ?? (rawFrame.scroll?.down || rawFrame.scroll?.up ? 4 : 1);
    const m = String(rawFrame.inputLine || "").match(/\((\d+)\/(\d+)\)/);
    if (m) {
      pageIndex = Math.max(0, Number(m[1]) - 1);
      totalPages = Math.max(1, Number(m[2]));
    }
    return {
      ...rawFrame,
      screen: "ListMenu",
      rows,
      pageIndex,
      totalPages,
    };
  }

  if (screen === "MatrixEdit" && !Array.isArray(rawFrame.cells)) {
    const lines = Array.isArray(rawFrame.outputLines) ? rawFrame.outputLines : [];
    const cells = [];
    for (const line of lines) {
      const m = String(line).match(/^\s*\[\s*(.*?)\s*\]\s*$/);
      if (m) {
        cells.push(m[1].split(/\s+/).filter(Boolean));
      }
    }
    const titleMatch = String(rawFrame.inputLine || "MatA").match(/^(Mat[A-D]|MatAns|Vct[A-D]|VctAns)/);
    const title = `${titleMatch ? titleMatch[1] : "MatA"}=`;
    return {
      ...rawFrame,
      screen: "MatrixEditor",
      title,
      cells: cells.length > 0 ? cells : [["0", "0"], ["0", "0"]],
      activeRow: rawFrame.activeRow ?? 0,
      activeCol: rawFrame.activeCol ?? 0,
    };
  }

  if (screen === "NormalInput" || screen === "CalcScreen") {
    let inputLine = rawFrame.inputLine ?? "";
    let display = rawFrame.display ?? null;
    if (rawFrame.mode === "Complex") {
      inputLine = String(inputLine).replace(/\bi\b/g, "𝑖").replace(/([0-9+−\-×÷(])i\b/g, "$1𝑖");
      if (typeof display === "string") {
        display = display.replace(/\bi\b/g, "𝑖").replace(/([0-9+−\-×÷(])i\b/g, "$1𝑖");
      }
    }
    return {
      ...rawFrame,
      screen: "NormalInput",
      inputLine,
      display,
      autoScroll: true,
      ...(rawFrame.indicators?.includes("IND_MATH") ? buildMath2dFields(rawFrame, inputLine, display) : {}),
    };
  }

  return rawFrame;
}

/** MathI/MathO content arrives as linear text; supply the 2D trees unless the backend already did. */
function buildMath2dFields(frame, inputLine, display) {
  const showCursor = frame.cursorVisible ?? !frame.showingResult;
  const result = display ?? frame.outputLines?.[0] ?? null;
  return {
    math2d:
      frame.math2d ??
      inputLineToMath2d(inputLine, {
        cursorIndex: showCursor ? frame.cursorIndex ?? Array.from(String(inputLine)).length : null,
        overwrite: Boolean(frame.overwrite),
      }),
    resultMath2d:
      frame.resultMath2d ??
      (frame.showingResult && result !== null && result !== "" ? resultToMath2d(result) : undefined),
  };
}

const atlasCache = new Map();

async function resolveAtlas(options = {}) {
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
  let reportedThemeId = null;

  function compositeToCanvas(opts = {}) {
    const theme = resolveTheme(themeId);
    bgRect.setAttribute("fill", backgroundHex(theme));
    targetSvg.setAttribute("data-lcd-theme", theme.id);
    if (theme.id !== reportedThemeId) {
      reportedThemeId = theme.id;
      ctx.onBackgroundChange?.(backgroundHex(theme));
    }
    if (!ctx2d) return;
    const rgba = fb.compositeRgba3x(atlas, theme, {
      exactMode: Boolean(opts.exactMode),
      subpixelGrid: opts.subpixelGrid !== false && !opts.exactMode,
    });
    const imgData = new ImageData(rgba, IMAGE_WIDTH_3X, IMAGE_HEIGHT_3X);
    ctx2d.putImageData(imgData, 0, 0);
  }

  function paint(rawFrame, opts = {}) {
    lastOpts = opts;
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
