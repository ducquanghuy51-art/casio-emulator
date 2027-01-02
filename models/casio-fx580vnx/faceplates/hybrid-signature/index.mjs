/**
 * Plugin: casio-fx580vnx/faceplate/hybrid-signature
 *
 * Strictly DECOUPLED Faceplate plugin (DES-004):
 *  - Renders ONLY shell, carbon texture, chrome D-Pad, 50 physical keys, and empty recessed Z2 LCD bezel.
 *  - NEVER imports any LCD renderer or draws LCD pixels.
 *  - Exposes `{ lcdSlot, lcdLogicalSize: { width: 192, height: 63 }, flashKey, setHighlight, destroy }`
 *    so CalcComposer (or Component Workbench) can mount ANY compatible LcdPlugin into `lcdSlot`.
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";
import { mountAuthenticFaceplate } from "../../../../casio-fx580vnx-ui-spec/src/faceplate-renderer.js";

export const PLUGIN_ID = "casio-fx580vnx/faceplate/hybrid-signature";
export const MODEL_ID = "casio-fx580vnx";
export const CONTRACT = CONTRACT_VERSION;

const STYLE_TAG_ID = "plugin-style-fx580vnx-hybrid-signature";

function ensureFaceplateStyles() {
  if (typeof document === "undefined" || document.getElementById(STYLE_TAG_ID)) return;
  const style = document.createElement("style");
  style.id = STYLE_TAG_ID;
  style.textContent = `
    .fx580-hybrid-host {
      display: flex;
      align-items: center;
      justify-content: center;
      width: 100%;
      height: 100%;
    }
    .fx580-hybrid-host > svg {
      width: 100%;
      height: auto;
      max-height: 100%;
      display: block;
      user-select: none;
      -webkit-user-select: none;
      filter: drop-shadow(0 18px 34px rgba(0, 0, 0, 0.42));
    }
    .fx580-hybrid-host [data-key-id] {
      cursor: pointer;
      transition: transform 65ms ease, filter 65ms ease;
      transform-box: fill-box;
      transform-origin: center;
    }
    .fx580-hybrid-host [data-key-id]:hover {
      filter: brightness(1.09);
    }
    .fx580-hybrid-host [data-key-id].is-pressed {
      transform: scale(0.955) translateY(0.85px);
      filter: brightness(0.9);
    }
    .fx580-hybrid-host [data-key-id].is-highlighted {
      filter: drop-shadow(0 0 3.5px #38BDF8) brightness(1.16);
    }
  `;
  document.head.appendChild(style);
}

async function loadSpecAssets(options = {}) {
  if (options.assets?.geometry && options.assets?.palette && options.assets?.keycaps && options.assets?.symbolsSvgText) {
    return options.assets;
  }
  const specBase = options.specBaseUrl ?? new URL("../../../../casio-fx580vnx-ui-spec/", import.meta.url);
  const fetchJson = async (rel) => {
    const r = await fetch(new URL(rel, specBase));
    if (!r.ok) throw new Error(`Failed to fetch ${rel} (${r.status})`);
    return r.json();
  };
  const fetchText = async (rel) => {
    const r = await fetch(new URL(rel, specBase));
    if (!r.ok) throw new Error(`Failed to fetch ${rel} (${r.status})`);
    return r.text();
  };

  const [geometry, palette, keycaps, symbolsSvgText] = await Promise.all([
    fetchJson("02-extracted-blueprint/geometry.json"),
    fetchJson("02-extracted-blueprint/palette-and-materials.json"),
    fetchJson("02-extracted-blueprint/keycaps-matrix.json"),
    fetchText("03-svg-glyphs/key-symbols.svg"),
  ]);
  return { geometry, palette, keycaps, symbolsSvgText };
}

/**
 * Factory implementing the @casio/contracts FaceplatePlugin interface.
 */
export async function mountFaceplate(hostEl, ctx = {}) {
  if (!hostEl) throw new TypeError(`${PLUGIN_ID}: hostEl is required`);
  ensureFaceplateStyles();

  const assets = await loadSpecAssets(ctx.options);
  const logicalSize = ctx.model?.lcdLogicalSize ?? { width: 192, height: 63 };

  // Minimal logical dimensions stub for the empty <lcd-slot> viewport ONLY (zero LCD rendering!)
  const lcdTokensStub = {
    hardware_matrix: {
      logical_width: logicalSize.width,
      logical_height: logicalSize.height,
    },
  };

  const wrapper = document.createElement("div");
  wrapper.className = "fx580-hybrid-host";
  wrapper.setAttribute("data-faceplate-id", PLUGIN_ID);
  hostEl.replaceChildren(wrapper);

  const mounted = mountAuthenticFaceplate(wrapper, {
    geometry: assets.geometry,
    palette: assets.palette,
    keycaps: assets.keycaps,
    lcdTokens: lcdTokensStub,
    symbolsSvgText: assets.symbolsSvgText,
    onKeyPress: ctx.onKeyPress,
  });

  // Expose pure empty <lcd-slot> to CalcComposer / Workbench
  mounted.lcdSvg.setAttribute("data-lcd-slot", "true");
  mounted.lcdSvg.replaceChildren();

  return {
    id: PLUGIN_ID,
    modelId: MODEL_ID,
    lcdSlot: mounted.lcdSvg,
    lcdLogicalSize: { width: logicalSize.width, height: logicalSize.height },
    svg: mounted.svg,
    keyCount: mounted.keyCount,

    setLcdBackground(hex) {
      mounted.setLcdBackground(hex);
    },

    flashKey(keyId) {
      mounted.flashKey(keyId);
    },

    setHighlight(keyId, active) {
      const el = mounted.svg.querySelector(`[data-key-id="${keyId}"]`);
      if (el) el.classList.toggle("is-highlighted", Boolean(active));
    },

    destroy() {
      mounted.lcdSvg.replaceChildren();
      wrapper.remove();
    },
  };
}

export default mountFaceplate;
