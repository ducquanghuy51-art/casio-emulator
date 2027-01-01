/**
 * Plugin: demo-scientific-lite/lcd/mono-amber-160x48
 * Warm retro amber monochrome LCD plugin for demo-scientific-lite (100% isolated).
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";

export const PLUGIN_ID = "demo-scientific-lite/lcd/mono-amber-160x48";
export const MODEL_ID = "demo-scientific-lite";
export const CONTRACT = CONTRACT_VERSION;

const SVG_NS = "http://www.w3.org/2000/svg";

function el(tag, attrs = {}, text = null) {
  const n = document.createElementNS(SVG_NS, tag);
  for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, String(v));
  if (text !== null) n.textContent = text;
  return n;
}

export function mountLcd(lcdSlotEl, ctx = {}) {
  if (!lcdSlotEl) throw new TypeError(`${PLUGIN_ID}: lcdSlotEl is required`);
  const w = ctx.logicalSize?.width ?? 160;
  const h = ctx.logicalSize?.height ?? 48;

  const isSvg = lcdSlotEl.namespaceURI === SVG_NS && lcdSlotEl.tagName.toLowerCase() === "svg";
  let svg;
  let ownsSvg = false;
  if (isSvg) {
    svg = lcdSlotEl;
    svg.setAttribute("viewBox", `0 0 ${w} ${h}`);
    svg.replaceChildren();
  } else {
    svg = el("svg", {
      xmlns: SVG_NS,
      viewBox: `0 0 ${w} ${h}`,
      preserveAspectRatio: "xMidYMid meet",
      "data-lcd-id": PLUGIN_ID,
      style: "width:100%;height:100%;display:block;",
    });
    lcdSlotEl.replaceChildren(svg);
    ownsSvg = true;
  }

  return {
    id: PLUGIN_ID,
    modelId: MODEL_ID,
    render(frame) {
      svg.replaceChildren();
      svg.append(
        el("rect", { x: 0, y: 0, width: w, height: h, fill: "#291D0B" }),
        el("text", { x: 5, y: 9.5, fill: "#F59E0B", "font-family": "ui-monospace, Menlo, monospace", "font-size": 6.5, "font-weight": "700" }, "LITE · DEG"),
        el("line", { x1: 3, y1: 12, x2: w - 3, y2: 12, stroke: "#F59E0B", "stroke-width": 0.5, opacity: "0.45" })
      );
      if (frame?.screen === "ErrorScreen") {
        svg.append(
          el("rect", { x: 14, y: 17, width: w - 28, height: 18, rx: 2, fill: "#F59E0B" }),
          el("text", { x: w / 2, y: 29, "text-anchor": "middle", fill: "#1C1206", "font-family": "ui-monospace, Menlo, monospace", "font-size": 9.5, "font-weight": "700" }, frame.errorCode || "ERROR")
        );
        return;
      }
      svg.append(
        el("text", { x: 5, y: 24, fill: "#FDE68A", "font-family": "ui-monospace, Menlo, monospace", "font-size": 9.5, "font-weight": "600" }, (frame?.inputLine || "").slice(-22)),
        el("text", { x: w - 5, y: 42, "text-anchor": "end", fill: "#FBBF24", "font-family": "ui-monospace, Menlo, monospace", "font-size": 14, "font-weight": "700" }, String(frame?.display ?? "0").slice(0, 16))
      );
    },
    destroy() {
      if (ownsSvg) svg.remove();
      else svg.replaceChildren();
    },
  };
}

export default mountLcd;
