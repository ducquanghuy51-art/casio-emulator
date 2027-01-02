/**
 * LCD with a smooth SVG status bar and MENU around the dots of the pixel engine
 * (DES-006 / PLAN-006 T4.7). STN Classic and STN Math2D are themes of it.
 */

import { renderDisplayFrame } from "./lcd-renderer.js";
import { normalizePixelDisplayFrame, resolveAtlas } from "./lcd-pixel-engine/dom-canvas-adapter.mjs";
import {
  DOT_HEIGHT, DOT_WIDTH, LcdFramebuffer,
} from "./lcd-pixel-engine/framebuffer.mjs";
import { renderDisplayFrameToFramebuffer } from "./lcd-pixel-engine/index.mjs";
import { themeAtContrast } from "./lcd-pixel-engine/themes.mjs";

const SVG_NS = "http://www.w3.org/2000/svg";
const STYLE_ID = "casio-svg-lcd-style";
const MODE_CODES = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C"];
/** Top of the dot matrix, right below the status bar. */
const BODY_Y = 10.4;

function el(tag, attrs = {}) {
  const node = document.createElementNS(SVG_NS, tag);
  for (const [name, value] of Object.entries(attrs)) node.setAttribute(name, String(value));
  return node;
}

function ensureStyles() {
  if (document.getElementById(STYLE_ID)) return;
  const style = document.createElement("style");
  style.id = STYLE_ID;
  style.textContent = `
    @keyframes casioLcdBlink { 0%, 49% { opacity: 1; } 50%, 100% { opacity: 0; } }
    .lcd-cursor-blink { animation: casioLcdBlink 1.05s steps(1, end) infinite; }
  `;
  document.head.append(style);
}

async function loadLcdAssets({ assets, specBaseUrl } = {}) {
  if (assets?.lcdTokens) return { lcdTokens: assets.lcdTokens, symbolsSvgText: assets.symbolsSvgText ?? "" };
  const specBase = specBaseUrl ?? new URL("../", import.meta.url);
  const [tokens, symbols] = await Promise.all([
    fetch(new URL("02-extracted-blueprint/lcd-layout-tokens.json", specBase)),
    fetch(new URL("03-svg-glyphs/key-symbols.svg", specBase)),
  ]);
  if (!tokens.ok) throw new Error(`Failed to fetch lcd-layout-tokens.json (${tokens.status})`);
  return { lcdTokens: await tokens.json(), symbolsSvgText: symbols.ok ? await symbols.text() : "" };
}

function lcdSymbols(symbolsSvgText) {
  if (!symbolsSvgText) return [];
  const doc = new DOMParser().parseFromString(symbolsSvgText, "image/svg+xml");
  return Array.from(doc.querySelectorAll('symbol[id^="lcd-"]'));
}

/** Path of the dots for which `isInk(x, y)` holds, one rectangle per horizontal run. */
function dotPath(isInk) {
  let d = "";
  for (let y = 0; y < DOT_HEIGHT; y++) {
    for (let x = 0; x < DOT_WIDTH; x++) {
      const start = x;
      while (x < DOT_WIDTH && isInk(x, y)) x += 1;
      if (x > start) d += `M${start} ${y}h${x - start}v1h${start - x}z`;
    }
  }
  return d;
}

function normalizeFrame(frame) {
  if (frame?.screen === "ErrorOverlay") {
    return { ...frame, screen: "ErrorScreen", errorCode: frame.error?.code || frame.errorCode || frame.display || "ERROR" };
  }
  if (frame?.screen === "MainMenu" && Number.isInteger(frame.selectedIndex)) {
    return {
      ...frame,
      modeCode: MODE_CODES[frame.selectedIndex] || frame.modeCode || "1",
      indicators: normalizePixelDisplayFrame(frame).indicators,
    };
  }
  // The pixel engine knows which symbols a menu leaves out; its scroll arrows have names of their own
  const shown = frame && normalizePixelDisplayFrame(frame).indicators;
  // The dot matrix shows where a line continues
  return frame && {
    ...frame,
    indicators: frame.indicators?.filter((id) => id === "IND_SCROLL_V" || (id !== "IND_SCROLL_H" && shown?.includes(id))),
    scroll: { ...frame.scroll, left: false, right: false },
  };
}

const toRgb = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
const toHex = (rgb) => `#${rgb.map((c) => c.toString(16).padStart(2, "0")).join("")}`;

/** `{ bg, ink }` of a theme at the contrast of a frame. */
function colorsAt(theme, contrast) {
  if (!contrast) return theme;
  const { bg, ink } = themeAtContrast({ bg: toRgb(theme.bg), ink: toRgb(theme.ink) }, contrast);
  return { bg: toHex(bg), ink: toHex(ink) };
}

/** Implements the LcdPlugin interface of @casio/contracts. `themes` maps ids to `{ bg, ink }`. */
export async function mountSvgLcd(lcdSlotEl, ctx = {}, { pluginId, modelId, themes, defaultTheme }) {
  if (!lcdSlotEl) throw new TypeError(`${pluginId}: lcdSlotEl is required`);
  ensureStyles();
  const [{ lcdTokens, symbolsSvgText }, atlas] = await Promise.all([
    loadLcdAssets(ctx.options),
    resolveAtlas(ctx.options),
  ]);
  const matrix = lcdTokens.hardware_matrix;
  const width = ctx.logicalSize?.width ?? matrix.logical_width ?? 192;
  const height = ctx.logicalSize?.height ?? matrix.logical_height ?? 63;

  const ownsSvg = !(lcdSlotEl.namespaceURI === SVG_NS && lcdSlotEl.tagName.toLowerCase() === "svg");
  const svg = ownsSvg
    ? el("svg", {
        preserveAspectRatio: "xMidYMid meet",
        "data-lcd-id": pluginId,
        style: "width:100%;height:100%;display:block;",
      })
    : lcdSlotEl;
  svg.setAttribute("viewBox", `0 0 ${width} ${height}`);
  if (ownsSvg) lcdSlotEl.replaceChildren(svg);

  const defs = el("defs");
  for (const symbol of lcdSymbols(symbolsSvgText)) defs.append(document.importNode(symbol, true));
  const background = el("rect", { x: 0, y: 0, width, height, class: "lcd-substrate-bg" });
  const content = el("g", { class: "lcd-content-layer" });
  svg.replaceChildren(defs, background, content);

  let themeId = themes[ctx.options?.theme] ? ctx.options.theme : defaultTheme;
  let lastFrame = null;
  let lastOpts = {};

  function dots(frame) {
    const fb = new LcdFramebuffer();
    renderDisplayFrameToFramebuffer(fb, normalizePixelDisplayFrame(frame), atlas);
    return (x, y) => fb.getPixel(x, y) === 1;
  }

  function renderBody(container, frame, ink) {
    const steady = dots({ ...frame, cursorVisible: false });
    const shown = dots(frame);
    const scale = `scale(${width / DOT_WIDTH} ${(height - BODY_Y) / DOT_HEIGHT})`;
    const body = el("g", { class: "lcd-dot-matrix", transform: `translate(0 ${BODY_Y}) ${scale}`, fill: ink });
    body.append(
      el("path", { d: dotPath((x, y) => shown(x, y) && steady(x, y)) }),
      el("path", { class: "lcd-cursor-blink", d: dotPath((x, y) => shown(x, y) && !steady(x, y)) }),
    );
    container.append(body);
  }

  function paint(frame, opts = {}) {
    lastFrame = frame;
    lastOpts = opts;
    const { bg, ink } = colorsAt(themes[themeId], frame?.contrast);
    background.setAttribute("fill", bg);
    const tokens = { ...lcdTokens, hardware_matrix: { ...matrix, pixel_ink_hex: ink, background_hex: bg } };
    renderDisplayFrame(content, normalizeFrame(frame), tokens, { ...opts, renderBody });
  }
  background.setAttribute("fill", themes[themeId].bg);

  return {
    id: pluginId,
    modelId,
    render: paint,
    setTheme(nextThemeId) {
      if (!themes[nextThemeId]) return;
      themeId = nextThemeId;
      if (lastFrame) paint(lastFrame, lastOpts);
    },
    destroy() {
      if (ownsSvg) svg.remove();
      else svg.replaceChildren();
    },
  };
}
