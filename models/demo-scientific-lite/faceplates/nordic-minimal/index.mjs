/**
 * Plugin: demo-scientific-lite/faceplate/nordic-minimal
 * Compact 24-key Nordic Slate faceplate — strictly decoupled from LCD via <lcd-slot> (160×48).
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";

export const PLUGIN_ID = "demo-scientific-lite/faceplate/nordic-minimal";
export const MODEL_ID = "demo-scientific-lite";
export const CONTRACT = CONTRACT_VERSION;

const SVG_NS = "http://www.w3.org/2000/svg";

const KEY_GRID = [
  // Row 0: Scientific utilities
  [
    { id: "LITE_LP", label: "(", kind: "fn" },
    { id: "LITE_RP", label: ")", kind: "fn" },
    { id: "LITE_SQRT", label: "√x", kind: "fn" },
    { id: "LITE_SQ", label: "x²", kind: "fn" },
  ],
  // Row 1: Control + power
  [
    { id: "LITE_POW", label: "xʸ", kind: "fn" },
    { id: "LITE_ANS", label: "Ans", kind: "fn" },
    { id: "LITE_DEL", label: "DEL", kind: "accent" },
    { id: "LITE_AC", label: "AC", kind: "accent" },
  ],
  // Row 2-5: 4x4 numeric + ops
  [
    { id: "LITE_7", label: "7", kind: "num" },
    { id: "LITE_8", label: "8", kind: "num" },
    { id: "LITE_9", label: "9", kind: "num" },
    { id: "LITE_DIV", label: "÷", kind: "op" },
  ],
  [
    { id: "LITE_4", label: "4", kind: "num" },
    { id: "LITE_5", label: "5", kind: "num" },
    { id: "LITE_6", label: "6", kind: "num" },
    { id: "LITE_MUL", label: "×", kind: "op" },
  ],
  [
    { id: "LITE_1", label: "1", kind: "num" },
    { id: "LITE_2", label: "2", kind: "num" },
    { id: "LITE_3", label: "3", kind: "num" },
    { id: "LITE_SUB", label: "−", kind: "op" },
  ],
  [
    { id: "LITE_0", label: "0", kind: "num" },
    { id: "LITE_DOT", label: ".", kind: "num" },
    { id: "LITE_EQ", label: "=", kind: "eq" },
    { id: "LITE_ADD", label: "+", kind: "op" },
  ],
];

const KEY_COLORS = {
  fn: { fill: "#334155", fg: "#E2E8F0" },
  accent: { fill: "#EA580C", fg: "#FFFFFF" },
  num: { fill: "#F8FAFC", fg: "#0F172A" },
  op: { fill: "#475569", fg: "#F8FAFC" },
  eq: { fill: "#0284C7", fg: "#FFFFFF" },
};

function el(tag, attrs = {}, text = null) {
  const n = document.createElementNS(SVG_NS, tag);
  for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, String(v));
  if (text !== null) n.textContent = text;
  return n;
}

export function mountFaceplate(hostEl, ctx = {}) {
  if (!hostEl) throw new TypeError(`${PLUGIN_ID}: hostEl is required`);
  const svg = el("svg", {
    xmlns: SVG_NS,
    viewBox: "0 0 240 410",
    role: "application",
    "aria-label": "Demo Scientific Lite Calculator",
    style: "width:100%;max-width:340px;height:auto;display:block;user-select:none;",
  });

  // Outer Nordic body
  svg.append(
    el("rect", { x: 4, y: 4, width: 232, height: 402, rx: 22, fill: "#1E293B", stroke: "#475569", "stroke-width": 2 }),
    el("text", { x: 20, y: 26, fill: "#F8FAFC", "font-family": "system-ui, sans-serif", "font-size": 11, "font-weight": "700", "letter-spacing": "0.8" }, "OPENCALC"),
    el("text", { x: 220, y: 26, "text-anchor": "end", fill: "#38BDF8", "font-family": "system-ui, sans-serif", "font-size": 9.5, "font-weight": "600" }, "SCI-LITE 24"),
    // Recessed LCD bezel
    el("rect", { x: 16, y: 36, width: 208, height: 70, rx: 10, fill: "#0F172A", stroke: "#334155", "stroke-width": 1.2 })
  );

  // Pure empty <lcd-slot> (160x48)
  const lcdSlot = el("svg", {
    x: 24,
    y: 43,
    width: 192,
    height: 56,
    viewBox: "0 0 160 48",
    preserveAspectRatio: "none",
    "data-lcd-slot": "true",
  });
  svg.append(lcdSlot);

  const keyNodes = new Map();
  const startY = 122;
  const colW = 48;
  const rowH = 40;
  const gapX = 6;
  const gapY = 6;
  const startX = 15;

  KEY_GRID.forEach((row, rIdx) => {
    row.forEach((k, cIdx) => {
      const x = startX + cIdx * (colW + gapX);
      const y = startY + rIdx * (rowH + gapY);
      const pal = KEY_COLORS[k.kind];
      const g = el("g", {
        "data-key-id": k.id,
        role: "button",
        tabindex: "0",
        style: "cursor:pointer;",
      });
      g.append(
        el("rect", { x, y, width: colW, height: rowH, rx: 9, fill: pal.fill, stroke: "rgba(0,0,0,0.22)", "stroke-width": 1 }),
        el(
          "text",
          {
            x: x + colW / 2,
            y: y + rowH / 2 + 5,
            "text-anchor": "middle",
            fill: pal.fg,
            "font-family": "system-ui, sans-serif",
            "font-size": k.label.length > 2 ? 11.5 : 14,
            "font-weight": "700",
          },
          k.label
        )
      );
      g.addEventListener("pointerdown", (e) => {
        e.preventDefault();
        if (ctx.onKeyPress) ctx.onKeyPress(k.id);
      });
      keyNodes.set(k.id, g);
      svg.append(g);
    });
  });

  const wrap = document.createElement("div");
  wrap.style.display = "flex";
  wrap.style.justifyContent = "center";
  wrap.setAttribute("data-faceplate-id", PLUGIN_ID);
  wrap.appendChild(svg);
  hostEl.replaceChildren(wrap);

  return {
    id: PLUGIN_ID,
    modelId: MODEL_ID,
    lcdSlot,
    lcdLogicalSize: { width: 160, height: 48 },
    keyCount: keyNodes.size,
    flashKey(keyId) {
      const n = keyNodes.get(keyId);
      if (!n) return;
      n.style.opacity = "0.72";
      setTimeout(() => (n.style.opacity = "1"), 95);
    },
    destroy() {
      lcdSlot.replaceChildren();
      wrap.remove();
    },
  };
}

export default mountFaceplate;
