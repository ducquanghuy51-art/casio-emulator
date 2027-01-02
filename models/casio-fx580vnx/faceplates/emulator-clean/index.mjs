/**
 * Plugin: casio-fx580vnx/faceplate/emulator-clean
 *
 * Faceplate #2 for Casio fx-580VN X (DES-004 / PLAN-004 P3):
 *  - Clean flat matte-slate (#4B4D4A) faceplate matching official PC Emulator visual tone
 *  - Flat satin-silver (#9C9A9D) D-Pad & top-4 keys (no glossy dark carbon weave)
 *  - Preserves 100% SSOT 50-key geometry, 64 OS-independent SVG glyphs, and Gate V6 zero-collision layout
 *  - Strictly DECOUPLED from LCD: exposes empty <lcd-slot> (192x63), zero LCD imports!
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";
import { mountAuthenticFaceplate } from "../../../../casio-fx580vnx-ui-spec/src/faceplate-renderer.js";

export const PLUGIN_ID = "casio-fx580vnx/faceplate/emulator-clean";
export const MODEL_ID = "casio-fx580vnx";
export const CONTRACT = CONTRACT_VERSION;

const STYLE_TAG_ID = "plugin-style-fx580vnx-emulator-clean";

function ensureStyles() {
  if (typeof document === "undefined" || document.getElementById(STYLE_TAG_ID)) return;
  const style = document.createElement("style");
  style.id = STYLE_TAG_ID;
  style.textContent = `
    .fx580-clean-host {
      display: flex;
      align-items: center;
      justify-content: center;
      width: 100%;
      height: 100%;
    }
    .fx580-clean-host > svg {
      width: 100%;
      height: auto;
      max-height: 100%;
      display: block;
      user-select: none;
      -webkit-user-select: none;
      filter: drop-shadow(0 14px 26px rgba(0, 0, 0, 0.34));
    }
    .fx580-clean-host [data-key-id] {
      cursor: pointer;
      transition: transform 60ms ease, filter 60ms ease;
      transform-box: fill-box;
      transform-origin: center;
    }
    .fx580-clean-host [data-key-id]:hover {
      filter: brightness(1.08);
    }
    .fx580-clean-host [data-key-id].is-pressed {
      transform: scale(0.96) translateY(0.75px);
      filter: brightness(0.92);
    }
    .fx580-clean-host [data-key-id].is-highlighted {
      filter: drop-shadow(0 0 3.5px #38BDF8) brightness(1.15);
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
 * Restyles the mounted authentic SVG chassis & metallic gradients into the flat matte
 * official PC Emulator palette (#4B4D4A matte face, #9C9A9D flat silver top-4 & D-Pad)
 * WITHOUT altering a single key coordinate, font size, or legend bounding box (Gate V6 safe!).
 */
function applyEmulatorCleanMaterialFinish(svg) {
  // 1. Replace carbon weave fill rect with clean matte slate #4B4D4A
  for (const rect of svg.querySelectorAll('rect[fill="url(#pattern-carbon-y)"]')) {
    rect.setAttribute("fill", "#4B4D4A");
  }
  // Soften inner dark path border to clean charcoal
  for (const p of svg.querySelectorAll('path[fill="#141518"]')) {
    p.setAttribute("fill", "#3F413E");
    p.setAttribute("stroke", "#2A2C2A");
  }
  // 2. Flatten glossy chrome D-Pad gradients into clean satin-silver #9C9A9D
  const setStops = (gradId, colors) => {
    const g = svg.querySelector(`#${gradId}`);
    if (!g) return;
    const stops = g.querySelectorAll("stop");
    stops.forEach((st, idx) => {
      st.setAttribute("stop-color", colors[Math.min(idx, colors.length - 1)]);
    });
  };
  setStops("dpTopGrad", ["#B5B4B7", "#A4A2A5", "#969497", "#8B898C"]);
  setStops("dpBotGrad", ["#908E91", "#9C9A9D", "#A9A7AA", "#B3B1B4"]);
  setStops("dpLeftGrad", ["#AEACAF", "#9E9C9F", "#939194", "#888689"]);
  setStops("dpRightGrad", ["#8F8D90", "#9B999C", "#A6A4A7", "#949295"]);
  setStops("dpCenterGrad", ["#4B4D4A", "#3B3D3A"]);
  setStops("lcdBezelGrad", ["#2B2D2B", "#1F2120", "#2A2C2A"]);

  // 3. Soften top-4 chrome round keycaps (SHIFT, ALPHA, MENU, ON) to clean satin silver
  for (const id of ["KEY_SHIFT", "KEY_ALPHA", "KEY_MENU", "KEY_ON"]) {
    const node = svg.querySelector(`[data-key-id="${id}"]`);
    if (!node) continue;
    const circles = node.querySelectorAll("circle, ellipse");
    if (circles.length > 0) {
      circles[0].setAttribute("fill", "#A8A6A9");
      circles[0].setAttribute("stroke", "#666568");
    }
    if (circles.length > 1) {
      circles[1].setAttribute("fill", "#B5B3B6");
    }
  }
}

export async function mountFaceplate(hostEl, ctx = {}) {
  if (!hostEl) throw new TypeError(`${PLUGIN_ID}: hostEl is required`);
  ensureStyles();

  const assets = await loadSpecAssets(ctx.options);
  const logicalSize = ctx.model?.lcdLogicalSize ?? { width: 192, height: 63 };

  // Build flat-matte palette clone without mutating caller's palette object
  const cleanPalette = JSON.parse(JSON.stringify(assets.palette));
  cleanPalette.surfaces.outer_shell_white.top_rim_hex = "#EDECEE";
  cleanPalette.surfaces.outer_shell_white.bottom_chin_hex = "#DCDCE0";
  cleanPalette.surfaces.outer_shell_white.bottom_chin_shadow_hex = "#C4C4C8";
  cleanPalette.keycaps.scientific_dark.top_bevel_hex = "#232524";
  cleanPalette.keycaps.scientific_dark.fill_hex = "#141515";
  cleanPalette.keycaps.scientific_dark.bottom_bevel_hex = "#0C0D0D";

  const lcdTokensStub = {
    hardware_matrix: {
      logical_width: logicalSize.width,
      logical_height: logicalSize.height,
    },
  };

  const wrapper = document.createElement("div");
  wrapper.className = "fx580-clean-host";
  wrapper.setAttribute("data-faceplate-id", PLUGIN_ID);
  hostEl.replaceChildren(wrapper);

  const mounted = mountAuthenticFaceplate(wrapper, {
    geometry: assets.geometry,
    palette: cleanPalette,
    keycaps: assets.keycaps,
    lcdTokens: lcdTokensStub,
    symbolsSvgText: assets.symbolsSvgText,
    onKeyPress: ctx.onKeyPress,
  });

  applyEmulatorCleanMaterialFinish(mounted.svg);

  // Expose pure empty <lcd-slot>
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
