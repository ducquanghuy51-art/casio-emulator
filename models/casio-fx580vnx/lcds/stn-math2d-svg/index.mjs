/**
 * Plugin: casio-fx580vnx/lcd/stn-math2d-svg
 *
 * LCD #2 for Casio fx-580VN X (DES-004 / PLAN-004 P3):
 *  - Renders genuine 2D Natural-V.P.A.M. stacked fractions (num/den), radicals with
 *    continuous top vinculum (√(expr)), and real raised superscripts (x^2, 10^n) in SVG!
 *  - Completely independent of Faceplate and Backend (imports ONLY @casio/contracts + lcd-renderer.js).
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";
import { renderDisplayFrame } from "../../../../casio-fx580vnx-ui-spec/src/lcd-renderer.js";

export const PLUGIN_ID = "casio-fx580vnx/lcd/stn-math2d-svg";
export const MODEL_ID = "casio-fx580vnx";
export const CONTRACT = CONTRACT_VERSION;

const SVG_NS = "http://www.w3.org/2000/svg";
const STYLE_ID = "plugin-style-fx580vnx-lcd-math2d";

const THEMES = {
  "stn-classic": { bg: "#D6E4D5", ink: "#050A06", grid: "#BFD1BE" },
  "stn-paper": { bg: "#ECEEE6", ink: "#111612", grid: "#D6DBD0" },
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

/**
 * Lightweight 2D math tokenizer turning text like "sin(30)+1/4", "√(2)+3^2", "-3/4"
 * into visual 2D SVG tokens (fraction, radical, power, plain text).
 */
function parseMath2dTokens(raw) {
  const tokens = [];
  const s = String(raw || "");
  let i = 0;

  const pushText = (t) => {
    if (!t) return;
    if (tokens.length > 0 && tokens[tokens.length - 1].kind === "text") {
      tokens[tokens.length - 1].value += t;
    } else {
      tokens.push({ kind: "text", value: t });
    }
  };

  while (i < s.length) {
    // 1. Radical √(inner) or √digits
    if (s[i] === "√") {
      if (s[i + 1] === "(") {
        let depth = 1;
        let j = i + 2;
        while (j < s.length && depth > 0) {
          if (s[j] === "(") depth += 1;
          else if (s[j] === ")") depth -= 1;
          j += 1;
        }
        const closed = depth === 0;
        const inner = closed ? s.slice(i + 2, j - 1) : s.slice(i + 2);
        tokens.push({ kind: "sqrt", inner: inner || "□" });
        i = j;
        continue;
      }
      const m = s.slice(i + 1).match(/^([0-9]+(?:\.[0-9]+)?|[a-zA-Zπ])/);
      if (m) {
        tokens.push({ kind: "sqrt", inner: m[1] });
        i += 1 + m[1].length;
        continue;
      }
    }

    // 2. Simple stacked fraction: digits/ident "/" digits/ident (e.g. 1/4, 3/4, π/2)
    const fracMatch = s.slice(i).match(/^([0-9]+|π)\/([0-9]+)/);
    if (fracMatch) {
      tokens.push({ kind: "frac", num: fracMatch[1], den: fracMatch[2] });
      i += fracMatch[0].length;
      continue;
    }

    // 3. Superscript power: "^(expr)" or "^digits" or unicode "²"/"³"
    if (s[i] === "^") {
      if (s[i + 1] === "(") {
        let depth = 1;
        let j = i + 2;
        while (j < s.length && depth > 0) {
          if (s[j] === "(") depth += 1;
          else if (s[j] === ")") depth -= 1;
          j += 1;
        }
        const exp = depth === 0 ? s.slice(i + 2, j - 1) : s.slice(i + 2);
        tokens.push({ kind: "sup", value: exp || "□" });
        i = j;
        continue;
      }
      const m = s.slice(i + 1).match(/^(-?[0-9]+|[a-zA-Z])/);
      if (m) {
        tokens.push({ kind: "sup", value: m[1] });
        i += 1 + m[1].length;
        continue;
      }
    }
    if (s[i] === "²" || s[i] === "³") {
      tokens.push({ kind: "sup", value: s[i] === "²" ? "2" : "3" });
      i += 1;
      continue;
    }

    pushText(s[i]);
    i += 1;
  }
  return tokens;
}

/**
 * Renders 2D math tokens into a <g> and returns its measured logical width.
 */
function buildMath2dGroup(raw, { fontSize = 11.2, ink = "#050A06", showCursor = false } = {}) {
  const tokens = parseMath2dTokens(raw);
  const g = el("g", { class: "lcd-math2d-expr" });
  let x = 0;
  const charW = fontSize * 0.57;

  for (const tok of tokens) {
    if (tok.kind === "text") {
      g.append(
        el(
          "text",
          {
            x: x.toFixed(2),
            y: 0,
            fill: ink,
            "font-family": "ui-monospace, 'Cascadia Mono', 'SFMono-Regular', Menlo, monospace",
            "font-size": fontSize.toFixed(1),
            "font-weight": "700",
          },
          tok.value
        )
      );
      x += tok.value.length * charW;
    } else if (tok.kind === "frac") {
      const subFont = Math.max(6.8, fontSize * 0.68);
      const numW = tok.num.length * subFont * 0.6;
      const denW = tok.den.length * subFont * 0.6;
      const boxW = Math.max(numW, denW, subFont * 1.15) + 3.2;
      const midX = x + boxW / 2;
      const barY = -fontSize * 0.34;
      g.append(
        el(
          "text",
          {
            x: midX.toFixed(2),
            y: (barY - 2.2).toFixed(2),
            "text-anchor": "middle",
            fill: ink,
            "font-family": "ui-monospace, Menlo, monospace",
            "font-size": subFont.toFixed(1),
            "font-weight": "700",
          },
          tok.num
        ),
        el("line", {
          x1: (x + 0.8).toFixed(2),
          y1: barY.toFixed(2),
          x2: (x + boxW - 0.8).toFixed(2),
          y2: barY.toFixed(2),
          stroke: ink,
          "stroke-width": "1.05",
        }),
        el(
          "text",
          {
            x: midX.toFixed(2),
            y: (barY + subFont * 0.98).toFixed(2),
            "text-anchor": "middle",
            fill: ink,
            "font-family": "ui-monospace, Menlo, monospace",
            "font-size": subFont.toFixed(1),
            "font-weight": "700",
          },
          tok.den
        )
      );
      x += boxW + 1.2;
    } else if (tok.kind === "sqrt") {
      const innerW = Math.max(tok.inner.length * charW, charW) + 3.0;
      const hookW = fontSize * 0.62;
      const topY = -fontSize * 0.88;
      const botY = 0.6;
      const d = `M ${x.toFixed(2)},${(-fontSize * 0.38).toFixed(2)} L ${(x + hookW * 0.32).toFixed(2)},${botY.toFixed(2)} L ${(x + hookW).toFixed(2)},${topY.toFixed(2)} H ${(x + hookW + innerW).toFixed(2)}`;
      g.append(
        el("path", {
          d,
          fill: "none",
          stroke: ink,
          "stroke-width": "1.1",
          "stroke-linejoin": "round",
          "stroke-linecap": "round",
        }),
        el(
          "text",
          {
            x: (x + hookW + 1.4).toFixed(2),
            y: 0,
            fill: ink,
            "font-family": "ui-monospace, Menlo, monospace",
            "font-size": (fontSize * 0.92).toFixed(1),
            "font-weight": "700",
          },
          tok.inner
        )
      );
      x += hookW + innerW + 1.5;
    } else if (tok.kind === "sup") {
      const supFont = Math.max(6.4, fontSize * 0.64);
      g.append(
        el(
          "text",
          {
            x: (x + 0.4).toFixed(2),
            y: (-fontSize * 0.44).toFixed(2),
            fill: ink,
            "font-family": "ui-monospace, Menlo, monospace",
            "font-size": supFont.toFixed(1),
            "font-weight": "700",
          },
          tok.value
        )
      );
      x += tok.value.length * supFont * 0.6 + 1.2;
    }
  }

  if (showCursor) {
    g.append(
      el("rect", {
        class: "lcd-cursor-blink",
        x: (x + 0.8).toFixed(2),
        y: (-fontSize * 0.85).toFixed(2),
        width: "1.4",
        height: (fontSize * 0.95).toFixed(2),
        fill: ink,
      })
    );
    x += 3;
  }

  return { group: g, width: x };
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

  let currentTheme = ctx.options?.theme || "stn-classic";
  const getTheme = () => THEMES[currentTheme] || THEMES["stn-classic"];

  const bgRect = el("rect", { x: 0, y: 0, width: w, height: h, fill: getTheme().bg });
  const contentLayer = el("g", { class: "lcd-math2d-layer" });
  targetSvg.append(defs, bgRect, contentLayer);

  let lastFrame = null;
  let lastOpts = {};

  function paint(rawFrame, opts = {}) {
    lastFrame = rawFrame;
    lastOpts = opts;
    const frame = normalizeFrame(rawFrame);
    const t = getTheme();
    bgRect.setAttribute("fill", t.bg);

    const themedTokens = {
      ...lcdTokens,
      hardware_matrix: { ...lcdTokens.hardware_matrix, pixel_ink_hex: t.ink, background_hex: t.bg },
    };

    // Delegate non-NormalInput screens (MainMenu, ErrorScreen, Setup, Matrix) to classic status+screen renderer
    if (!frame || frame.screen !== "NormalInput") {
      renderDisplayFrame(contentLayer, frame, themedTokens, opts);
      return;
    }

    // Draw status bar cleanly via renderDisplayFrame with empty NormalInput, then replace body with 2D Math SVG!
    renderDisplayFrame(
      contentLayer,
      { ...frame, inputLine: "", showingResult: true, display: "" },
      themedTokens,
      opts
    );

    // Subtle "2D" watermark badge in top-right status gutter
    contentLayer.append(
      el(
        "text",
        {
          x: 189.5,
          y: 7.7,
          "text-anchor": "end",
          fill: t.ink,
          opacity: "0.55",
          "font-family": "Arial, sans-serif",
          "font-size": "6.2",
          "font-weight": "700",
        },
        "2D"
      )
    );

    // 1. 2D Input Expression (top-left)
    const inputStr = frame.inputLine || "";
    const inSize = inputStr.length > 16 ? 9.4 : 11.2;
    const { group: inGroup, width: inW } = buildMath2dGroup(inputStr, {
      fontSize: inSize,
      ink: t.ink,
      showCursor: !frame.showingResult,
    });
    const inScale = inW > 180 ? 180 / inW : 1;
    inGroup.setAttribute("transform", `translate(4, 27.5) scale(${inScale.toFixed(3)})`);
    contentLayer.append(inGroup);

    // 2. 2D Result Line (bottom-right, supports stacked fractions like 3/4 or √2!)
    const outStr = frame.showingResult
      ? (frame.display ?? frame.outputLines?.[0] ?? "0")
      : (inputStr.length === 0 ? "0" : "");
    if (outStr !== "") {
      const isFrac = /^(-?[0-9]+|π)\/[0-9]+$/.test(outStr);
      const outSize = isFrac ? 14.5 : outStr.length > 14 ? 11.5 : 15.6;
      const { group: outGroup, width: outW } = buildMath2dGroup(outStr, {
        fontSize: outSize,
        ink: t.ink,
        showCursor: false,
      });
      const outScale = outW > 178 ? 178 / outW : 1;
      const tx = Math.max(4, 189 - outW * outScale);
      const ty = isFrac ? 53.5 : 57.5;
      outGroup.setAttribute("transform", `translate(${tx.toFixed(2)}, ${ty.toFixed(2)}) scale(${outScale.toFixed(3)})`);
      contentLayer.append(outGroup);
    }
  }

  return {
    id: PLUGIN_ID,
    modelId: MODEL_ID,
    render(frame, opts = {}) {
      paint(frame, opts);
    },
    setTheme(themeId) {
      if (THEMES[themeId]) {
        currentTheme = themeId;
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
