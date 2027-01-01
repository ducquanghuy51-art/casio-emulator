/**
 * Plugin: casio-fx580vnx/lcd/stn-classic-192x63
 *
 * Strictly DECOUPLED LCD plugin (DES-004):
 *  - Consumes ONLY DisplayFrame JSON + lcd-layout-tokens.json + LCD SVG symbol defs.
 *  - NEVER imports any faceplate code or knows what shell/bezel surrounds it.
 *  - Mounts cleanly into EITHER an <svg> lcdSlot (inside a Faceplate) OR an HTML <div> (Presenter / Workbench).
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";
import { renderDisplayFrame } from "../../../../casio-fx580vnx-ui-spec/src/lcd-renderer.js";

export const PLUGIN_ID = "casio-fx580vnx/lcd/stn-classic-192x63";
export const MODEL_ID = "casio-fx580vnx";
export const CONTRACT = CONTRACT_VERSION;

const SVG_NS = "http://www.w3.org/2000/svg";
const STYLE_TAG_ID = "plugin-style-fx580vnx-lcd-stn-classic";

const LCD_THEMES = {
  "stn-classic": { bg: "#D7E3D7", ink: "#000100" },
  "stn-mint": { bg: "#CFE6D8", ink: "#051911" },
  "stn-amber": { bg: "#E7DFC5", ink: "#241B08" },
};

function ensureLcdStyles() {
  if (typeof document === "undefined" || document.getElementById(STYLE_TAG_ID)) return;
  const style = document.createElement("style");
  style.id = STYLE_TAG_ID;
  style.textContent = `
    @keyframes casioLcdBlink {
      0%, 49% { opacity: 1; }
      50%, 100% { opacity: 0; }
    }
    .lcd-cursor-blink {
      animation: casioLcdBlink 1.05s steps(1, end) infinite;
    }
  `;
  document.head.appendChild(style);
}

function svgEl(tag, attrs = {}) {
  const n = document.createElementNS(SVG_NS, tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v !== null && v !== undefined) n.setAttribute(k, String(v));
  }
  return n;
}

function extractLcdSymbols(symbolsSvgText) {
  if (!symbolsSvgText || typeof DOMParser === "undefined") return [];
  const doc = new DOMParser().parseFromString(symbolsSvgText, "image/svg+xml");
  return Array.from(doc.querySelectorAll('symbol[id^="lcd-"]'));
}

async function loadLcdAssets(options = {}) {
  if (options.assets?.lcdTokens) {
    return {
      lcdTokens: options.assets.lcdTokens,
      symbolsSvgText: options.assets.symbolsSvgText ?? "",
    };
  }
  const specBase = options.specBaseUrl ?? new URL("../../../../casio-fx580vnx-ui-spec/", import.meta.url);
  const [tokensResp, symResp] = await Promise.all([
    fetch(new URL("02-extracted-blueprint/lcd-layout-tokens.json", specBase)),
    fetch(new URL("03-svg-glyphs/key-symbols.svg", specBase)),
  ]);
  if (!tokensResp.ok) throw new Error(`Failed to fetch lcd-layout-tokens.json (${tokensResp.status})`);
  const lcdTokens = await tokensResp.json();
  const symbolsSvgText = symResp.ok ? await symResp.text() : "";
  return { lcdTokens, symbolsSvgText };
}

function normalizeFrameForClassic(frame) {
  if (!frame) return frame;
  if (frame.screen === "ErrorOverlay") {
    return {
      ...frame,
      screen: "ErrorScreen",
      errorCode: frame.error?.code || frame.errorCode || frame.display || "ERROR",
    };
  }
  if (frame.screen === "MainMenu" && Number.isInteger(frame.selectedIndex)) {
    const order = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C"];
    return {
      ...frame,
      modeCode: order[frame.selectedIndex] || frame.modeCode || "1",
    };
  }
  return frame;
}

/**
 * Factory implementing the @casio/contracts LcdPlugin interface.
 */
export async function mountLcd(lcdSlotEl, ctx = {}) {
  if (!lcdSlotEl) throw new TypeError(`${PLUGIN_ID}: lcdSlotEl is required`);
  ensureLcdStyles();

  const { lcdTokens, symbolsSvgText } = await loadLcdAssets(ctx.options);
  const w = ctx.logicalSize?.width ?? lcdTokens.hardware_matrix.logical_width ?? 192;
  const h = ctx.logicalSize?.height ?? lcdTokens.hardware_matrix.logical_height ?? 63;

  const isSvgSlot = lcdSlotEl.namespaceURI === SVG_NS && lcdSlotEl.tagName.toLowerCase() === "svg";
  let targetSvg;
  let ownsSvg = false;

  if (isSvgSlot) {
    targetSvg = lcdSlotEl;
    targetSvg.setAttribute("viewBox", `0 0 ${w} ${h}`);
    targetSvg.replaceChildren();
  } else {
    targetSvg = svgEl("svg", {
      xmlns: SVG_NS,
      viewBox: `0 0 ${w} ${h}`,
      preserveAspectRatio: "xMidYMid meet",
      "data-lcd-id": PLUGIN_ID,
      style: "width:100%;height:100%;display:block;",
    });
    lcdSlotEl.replaceChildren(targetSvg);
    ownsSvg = true;
  }

  // Self-contained LCD symbols (<defs>) so this LCD works with ZERO faceplate loaded!
  const defs = svgEl("defs");
  for (const sym of extractLcdSymbols(symbolsSvgText)) {
    defs.append(document.importNode(sym, true));
  }

  let currentThemeId = ctx.options?.theme || "stn-classic";
  const getTheme = () => LCD_THEMES[currentThemeId] || LCD_THEMES["stn-classic"];

  const bgRect = svgEl("rect", {
    x: 0,
    y: 0,
    width: w,
    height: h,
    fill: getTheme().bg,
    class: "lcd-substrate-bg",
  });
  const contentLayer = svgEl("g", { class: "lcd-content-layer" });

  targetSvg.append(defs, bgRect, contentLayer);

  let lastFrame = null;
  let lastOpts = {};

  function paint(frame, opts = {}) {
    lastFrame = frame;
    lastOpts = opts;
    const theme = getTheme();
    bgRect.setAttribute("fill", theme.bg);
    const themedTokens = {
      ...lcdTokens,
      hardware_matrix: {
        ...lcdTokens.hardware_matrix,
        pixel_ink_hex: theme.ink,
        background_hex: theme.bg,
      },
    };
    renderDisplayFrame(contentLayer, normalizeFrameForClassic(frame), themedTokens, opts);
  }

  return {
    id: PLUGIN_ID,
    modelId: MODEL_ID,
    render(frame, opts = {}) {
      paint(frame, opts);
    },
    setTheme(themeId) {
      if (LCD_THEMES[themeId]) {
        currentThemeId = themeId;
        if (lastFrame) paint(lastFrame, lastOpts);
      }
    },
    destroy() {
      if (ownsSvg) {
        targetSvg.remove();
      } else {
        targetSvg.replaceChildren();
      }
    },
  };
}

export default mountLcd;
