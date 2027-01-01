/**
 * Plugin: casio-fx580vnx/lcd/high-contrast-oled
 *
 * LCD #3 for Casio fx-580VN X (DES-004 / PLAN-004 P3):
 *  - High-contrast dark OLED display (#060A10 substrate, #F0F9FF crisp white input,
 *    #38BDF8 luminous cyan result, #FB7185 error banner) for dark environments & accessibility.
 *  - 100% standalone: imports ONLY @casio/contracts + casio-fx580vnx-ui-spec/src/lcd-renderer.js.
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";
import { renderDisplayFrame } from "../../../../casio-fx580vnx-ui-spec/src/lcd-renderer.js";

export const PLUGIN_ID = "casio-fx580vnx/lcd/high-contrast-oled";
export const MODEL_ID = "casio-fx580vnx";
export const CONTRACT = CONTRACT_VERSION;

const SVG_NS = "http://www.w3.org/2000/svg";
const STYLE_ID = "plugin-style-fx580vnx-lcd-oled";

const OLED_PALETTES = {
  "oled-cyan": { bg: "#060A10", ink: "#E2F5FF", accent: "#38BDF8", errBg: "#9F1239", errFg: "#FFF1F2" },
  "oled-amber": { bg: "#0B0804", ink: "#FEF3C7", accent: "#FBBF24", errBg: "#991B1B", errFg: "#FEF2F2" },
  "oled-emerald": { bg: "#040D09", ink: "#D1FAE5", accent: "#34D399", errBg: "#9F1239", errFg: "#FFF1F2" },
};

function ensureStyles() {
  if (typeof document === "undefined" || document.getElementById(STYLE_ID)) return;
  const s = document.createElement("style");
  s.id = STYLE_ID;
  s.textContent = `
    @keyframes casioLcdBlink { 0%, 49% { opacity: 1; } 50%, 100% { opacity: 0; } }
    .lcd-cursor-blink { animation: casioLcdBlink 1.05s steps(1, end) infinite; }
  `;
  document.head.appendChild(s);
}

function el(tag, attrs = {}, text = null) {
  const n = document.createElementNS(SVG_NS, tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v !== null && v !== undefined) n.setAttribute(k, String(v));
  }
  if (text !== null) n.textContent = text;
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
  const lcdTokens = await tokensResp.json();
  const symbolsSvgText = symResp.ok ? await symResp.text() : "";
  return { lcdTokens, symbolsSvgText };
}

function normalizeFrame(frame) {
  if (!frame) return frame;
  if (frame.screen === "ErrorOverlay") {
    return { ...frame, screen: "ErrorScreen", errorCode: frame.error?.code || frame.errorCode || "ERROR" };
  }
  if (frame.screen === "MainMenu" && Number.isInteger(frame.selectedIndex)) {
    const order = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C"];
    return { ...frame, modeCode: order[frame.selectedIndex] || frame.modeCode || "1" };
  }
  return frame;
}

export async function mountLcd(lcdSlotEl, ctx = {}) {
  if (!lcdSlotEl) throw new TypeError(`${PLUGIN_ID}: lcdSlotEl is required`);
  ensureStyles();

  const { lcdTokens, symbolsSvgText } = await loadLcdAssets(ctx.options);
  const w = ctx.logicalSize?.width ?? 192;
  const h = ctx.logicalSize?.height ?? 63;

  const isSvgSlot = lcdSlotEl.namespaceURI === SVG_NS && lcdSlotEl.tagName.toLowerCase() === "svg";
  let targetSvg;
  let ownsSvg = false;
  if (isSvgSlot) {
    targetSvg = lcdSlotEl;
    targetSvg.setAttribute("viewBox", `0 0 ${w} ${h}`);
    targetSvg.replaceChildren();
  } else {
    targetSvg = el("svg", {
      xmlns: SVG_NS,
      viewBox: `0 0 ${w} ${h}`,
      preserveAspectRatio: "xMidYMid meet",
      "data-lcd-id": PLUGIN_ID,
      style: "width:100%;height:100%;display:block;",
    });
    lcdSlotEl.replaceChildren(targetSvg);
    ownsSvg = true;
  }

  const defs = el("defs");
  for (const sym of extractLcdSymbols(symbolsSvgText)) {
    defs.append(document.importNode(sym, true));
  }

  let paletteId = ctx.options?.theme || "oled-cyan";
  const getPalette = () => OLED_PALETTES[paletteId] || OLED_PALETTES["oled-cyan"];

  const bgRect = el("rect", { x: 0, y: 0, width: w, height: h, fill: getPalette().bg });
  const contentLayer = el("g", { class: "lcd-oled-layer" });
  targetSvg.append(defs, bgRect, contentLayer);

  let lastFrame = null;
  let lastOpts = {};

  function paint(rawFrame, opts = {}) {
    lastFrame = rawFrame;
    lastOpts = opts;
    const frame = normalizeFrame(rawFrame);
    const pal = getPalette();
    bgRect.setAttribute("fill", pal.bg);

    const themedTokens = {
      ...lcdTokens,
      hardware_matrix: { ...lcdTokens.hardware_matrix, pixel_ink_hex: pal.ink, background_hex: pal.bg },
    };

    renderDisplayFrame(contentLayer, frame, themedTokens, opts);

    // Accent highlights for OLED readability
    if (frame?.screen === "NormalInput") {
      // Highlight primary result text (bottom-right) in luminous OLED accent color
      const texts = contentLayer.querySelectorAll('text[text-anchor="end"]');
      if (texts.length > 0) {
        texts[texts.length - 1].setAttribute("fill", pal.accent);
      }
      // Accent separator line
      for (const line of contentLayer.querySelectorAll("line")) {
        line.setAttribute("stroke", pal.accent);
        line.setAttribute("opacity", "0.35");
      }
    } else if (frame?.screen === "ErrorScreen") {
      const banner = contentLayer.querySelector('rect[width="160"]');
      if (banner) banner.setAttribute("fill", pal.errBg);
      const errTxt = contentLayer.querySelector('text[text-anchor="middle"]');
      if (errTxt) errTxt.setAttribute("fill", pal.errFg);
    }
  }

  return {
    id: PLUGIN_ID,
    modelId: MODEL_ID,
    render(frame, opts = {}) {
      paint(frame, opts);
    },
    setTheme(themeId) {
      if (OLED_PALETTES[themeId]) {
        paletteId = themeId;
        if (lastFrame) paint(lastFrame, lastOpts);
      }
    },
    destroy() {
      if (ownsSvg) targetSvg.remove();
      else targetSvg.replaceChildren();
    },
  };
}

export default mountLcd;
