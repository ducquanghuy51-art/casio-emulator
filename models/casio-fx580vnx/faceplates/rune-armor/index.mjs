/**
 * Plugin: casio-fx580vnx/faceplate/rune-armor
 *
 * Faceplate #3 for Casio fx-580VN X (DES-006): fantasy "rune armor" skin.
 *  - Artwork is 100% vector, drawn by chassis.mjs / keycaps.mjs / lettering.mjs
 *  - Key ids, legends and ink layers come from the SSOT keycaps-matrix.json
 *  - Strictly DECOUPLED from LCD: exposes an empty <lcd-slot>. The hologram look is an SVG
 *    filter on the glass, so every LcdPlugin is re-tinted without knowing about this skin.
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";
import { renderChassis } from "./chassis.mjs";
import { DPAD, LCD, RECT_KEYS, ROUND_KEYS, VIEW_BOX } from "./geometry.mjs";
import { renderDpad, renderRectKeycap, renderRoundKeycap } from "./keycaps.mjs";
import { renderBrand, renderFace, renderLegends } from "./lettering.mjs";
import { el, SVG_NS } from "./svg-kit.mjs";

export const PLUGIN_ID = "casio-fx580vnx/faceplate/rune-armor";
export const MODEL_ID = "casio-fx580vnx";
export const CONTRACT = CONTRACT_VERSION;

const STYLE_TAG_ID = "plugin-style-fx580vnx-rune-armor";
const FLASH_MS = 120;

function ensureStyles() {
  if (typeof document === "undefined" || document.getElementById(STYLE_TAG_ID)) return;
  const style = document.createElement("style");
  style.id = STYLE_TAG_ID;
  // Light LCDs put dark ink on a pale substrate, dark LCDs the opposite; `:has(canvas)` is needed
  // because a stale data-lcd-theme can outlive the OLED plugin when another LCD takes the slot.
  style.textContent = `
    .fx580-rune-host {
      display: flex;
      align-items: center;
      justify-content: center;
      width: 100%;
      height: 100%;
    }
    .fx580-rune-host > svg {
      width: 100%;
      height: auto;
      max-height: 100%;
      display: block;
      user-select: none;
      -webkit-user-select: none;
      -webkit-tap-highlight-color: transparent;
      touch-action: manipulation;
    }
    .fx580-rune-host .rune-hologram { filter: url(#rune-hologram-light); }
    .fx580-rune-host .rune-hologram:has([data-lcd-theme^="dark"] canvas) { filter: url(#rune-hologram-dark); }
    .fx580-rune-host [data-key-id] {
      cursor: pointer;
      outline: none;
      transition: transform 65ms ease, filter 65ms ease;
      transform-box: fill-box;
      transform-origin: center;
    }
    .fx580-rune-host [data-key-id]:hover { filter: brightness(1.12); }
    .fx580-rune-host [data-key-id]:focus-visible { filter: drop-shadow(0 0 5px #5FF0F2) brightness(1.1); }
    .fx580-rune-host [data-key-id].is-pressed {
      transform: translateY(2.5px) scale(0.965);
      filter: brightness(1.3) saturate(1.15);
    }
    .fx580-rune-host [data-key-id].is-highlighted {
      filter: drop-shadow(0 0 9px #5FF0F2) brightness(1.2);
    }
    @media (prefers-reduced-motion: reduce) {
      .fx580-rune-host [data-key-id] { transition: none; }
    }
  `;
  document.head.appendChild(style);
}

async function loadKeycaps(options = {}) {
  if (options.assets?.keycaps) return options.assets.keycaps;
  const specBase = options.specBaseUrl ?? new URL("../../../../casio-fx580vnx-ui-spec/", import.meta.url);
  const resp = await fetch(new URL("02-extracted-blueprint/keycaps-matrix.json", specBase));
  if (!resp.ok) throw new Error(`Failed to fetch keycaps-matrix.json (${resp.status})`);
  return resp.json();
}

/**
 * Turns LCD contrast into coverage: substrate becomes transparent so the glass shows through,
 * ink becomes cyan light with a soft bloom.
 */
function hologramFilter(id, lumaGain, lumaBias) {
  const [r, g, b] = [0.299, 0.587, 0.114].map((c) => (c * lumaGain).toFixed(4));
  const filter = el("filter", {
    id, x: "-3%", y: "-6%", width: "106%", height: "112%", "color-interpolation-filters": "sRGB",
  });
  filter.innerHTML = `
    <feColorMatrix in="SourceGraphic" type="matrix" result="coverage"
      values="0 0 0 0 0.55  0 0 0 0 0.93  0 0 0 0 0.93  ${r} ${g} ${b} 0 ${lumaBias}"/>
    <feComposite in="coverage" in2="SourceAlpha" operator="in" result="ink"/>
    <feGaussianBlur in="ink" stdDeviation="3.2" result="bloom"/>
    <feComponentTransfer in="bloom" result="softBloom"><feFuncA type="linear" slope="0.5"/></feComponentTransfer>
    <feMerge><feMergeNode in="softBloom"/><feMergeNode in="ink"/></feMerge>`;
  return filter;
}

export async function mountFaceplate(hostEl, ctx = {}) {
  if (!hostEl) throw new TypeError(`${PLUGIN_ID}: hostEl is required`);
  ensureStyles();

  const keycaps = await loadKeycaps(ctx.options);
  const logicalSize = ctx.model?.lcdLogicalSize ?? { width: 192, height: 63 };

  const wrapper = document.createElement("div");
  wrapper.className = "fx580-rune-host";
  wrapper.setAttribute("data-faceplate-id", PLUGIN_ID);

  const svg = el("svg", {
    xmlns: SVG_NS,
    viewBox: `${VIEW_BOX.x} ${VIEW_BOX.y} ${VIEW_BOX.width} ${VIEW_BOX.height}`,
    role: "application",
    "aria-label": "Casio fx-580VN X — Rune Armor",
  });
  const defs = el("defs", {}, hologramFilter("rune-hologram-light", -1.42, 1.08), hologramFilter("rune-hologram-dark", 1.15, -0.06));

  const chassis = renderChassis(defs);
  const lcdSlot = el("svg", {
    x: LCD.slot.x,
    y: LCD.slot.y,
    width: LCD.slot.w,
    height: LCD.slot.h,
    viewBox: `0 0 ${logicalSize.width} ${logicalSize.height}`,
    preserveAspectRatio: "none",
    "data-lcd-slot": "true",
  });
  // Resampled LCD canvases blend to black in their outermost pixel, which the filter would read
  // as ink, so trim a hairline off the slot before filtering.
  const trim = 1;
  defs.append(
    el("clipPath", { id: "rune-lcd-trim" }, el("rect", {
      x: LCD.slot.x + trim, y: LCD.slot.y + trim, width: LCD.slot.w - 2 * trim, height: LCD.slot.h - 2 * trim,
    }))
  );
  const hologram = el("g", { class: "rune-hologram" }, el("g", { "clip-path": "url(#rune-lcd-trim)" }, lcdSlot));
  const keyLayer = el("g", { class: "rune-keys" });
  svg.append(defs, chassis.under, renderBrand(defs) ?? "", hologram, chassis.over, keyLayer);

  const keyElements = new Map();
  const timers = new Set();

  function bindKey(node, keyId) {
    node.setAttribute("data-key-id", keyId);
    node.setAttribute("tabindex", "0");
    node.setAttribute("role", "button");
    node.setAttribute("aria-label", keyId.replace("KEY_", ""));
    keyElements.set(keyId, node);

    node.addEventListener("pointerdown", (e) => {
      e.preventDefault();
      node.classList.add("is-pressed");
      ctx.onKeyPress?.(keyId);
    });
    for (const type of ["pointerup", "pointerleave", "pointercancel"]) {
      node.addEventListener(type, () => node.classList.remove("is-pressed"));
    }
    node.addEventListener("keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        ctx.onKeyPress?.(keyId);
      }
    });
    return node;
  }

  const dpad = renderDpad(defs);
  const petalLayer = el("g", { class: "rune-dpad" }, dpad.well);

  for (const meta of keycaps.keys) {
    const keyId = meta.key_id;
    // Printed legends stay on the body, outside the pressable group.
    const legends = renderLegends(defs, meta);
    if (legends) keyLayer.append(legends);

    if (DPAD.keys.includes(keyId)) {
      petalLayer.append(bindKey(el("g", {}, dpad.petals[keyId]), keyId));
      continue;
    }
    const { well, cap } = RECT_KEYS[keyId]
      ? renderRectKeycap(defs, keyId, RECT_KEYS[keyId])
      : renderRoundKeycap(defs, keyId, ROUND_KEYS[keyId]);
    keyLayer.append(el("g", {}, well, bindKey(el("g", {}, cap, renderFace(defs, meta)), keyId)));
  }
  petalLayer.append(dpad.gem ?? "");
  keyLayer.prepend(petalLayer);

  wrapper.append(svg);
  hostEl.replaceChildren(wrapper);

  return {
    id: PLUGIN_ID,
    modelId: MODEL_ID,
    lcdSlot,
    lcdLogicalSize: { width: logicalSize.width, height: logicalSize.height },
    svg,
    keyCount: keyElements.size,

    flashKey(keyId) {
      const node = keyElements.get(keyId);
      if (!node) return;
      node.classList.add("is-pressed");
      const timer = setTimeout(() => {
        timers.delete(timer);
        node.classList.remove("is-pressed");
      }, FLASH_MS);
      timers.add(timer);
    },

    setHighlight(keyId, active) {
      keyElements.get(keyId)?.classList.toggle("is-highlighted", Boolean(active));
    },

    destroy() {
      for (const timer of timers) clearTimeout(timer);
      lcdSlot.replaceChildren();
      wrapper.remove();
    },
  };
}

export default mountFaceplate;
