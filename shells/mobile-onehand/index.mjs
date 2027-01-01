/**
 * Plugin: shell/mobile-onehand
 *
 * Model-agnostic Mobile One-Hand shell (DES-004).
 * When all uiFlags switchers are false (single-config app), renders ONLY the pure calculator!
 */

import { CONTRACT_VERSION } from "../../packages/contracts/src/index.mjs";

export const PLUGIN_ID = "shell/mobile-onehand";
export const CONTRACT = CONTRACT_VERSION;

const STYLE_ID = "plugin-style-shell-mobile-onehand";

function ensureStyles() {
  if (typeof document === "undefined" || document.getElementById(STYLE_ID)) return;
  const s = document.createElement("style");
  s.id = STYLE_ID;
  s.textContent = `
    .sh-mob-root {
      display: flex;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      min-height: 100%;
      width: 100%;
      padding: 8px;
      box-sizing: border-box;
      background: #0b1120;
      color: #f8fafc;
      font-family: system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif;
    }
    .sh-mob-stage {
      width: 100%;
      max-width: 420px;
      display: flex;
      justify-content: center;
    }
    .sh-mob-drawer {
      width: 100%;
      max-width: 420px;
      margin-bottom: 8px;
      background: rgba(30, 41, 59, 0.9);
      border: 1px solid rgba(148, 163, 184, 0.28);
      border-radius: 10px;
      padding: 8px 10px;
      box-sizing: border-box;
    }
    .sh-mob-drawer summary {
      cursor: pointer;
      font-size: 12px;
      font-weight: 600;
      color: #cbd5e1;
      user-select: none;
    }
    .sh-mob-controls {
      display: grid;
      grid-template-columns: 1fr 1fr;
      gap: 6px;
      margin-top: 8px;
    }
    .sh-mob-controls select {
      width: 100%;
      background: #0f172a;
      color: #f8fafc;
      border: 1px solid rgba(148, 163, 184, 0.35);
      border-radius: 6px;
      padding: 5px 6px;
      font-size: 11.5px;
    }
  `;
  document.head.appendChild(s);
}

export function mountShell(rootEl, ctx = {}) {
  if (!rootEl) throw new TypeError(`${PLUGIN_ID}: rootEl is required`);
  ensureStyles();

  const { uiFlags = {}, composerApi } = ctx;
  const hasAnySwitcher =
    Boolean(uiFlags.showModelSwitcher) ||
    Boolean(uiFlags.showFaceplateSwitcher) ||
    Boolean(uiFlags.showLcdSwitcher) ||
    Boolean(uiFlags.showShellSwitcher) ||
    Boolean(uiFlags.showBackendSwitcher);

  const root = document.createElement("div");
  root.className = "sh-mob-root";
  root.setAttribute("data-shell-id", PLUGIN_ID);

  let controls = null;
  if (hasAnySwitcher) {
    const drawer = document.createElement("details");
    drawer.className = "sh-mob-drawer";
    const summary = document.createElement("summary");
    summary.textContent = "Customize Calculator";
    controls = document.createElement("div");
    controls.className = "sh-mob-controls";
    drawer.append(summary, controls);
    root.appendChild(drawer);
  }

  const faceplateSlot = document.createElement("div");
  faceplateSlot.className = "sh-mob-stage";
  faceplateSlot.setAttribute("data-faceplate-slot", "true");
  root.appendChild(faceplateSlot);
  rootEl.replaceChildren(root);

  function renderSwitchers(sel, opts) {
    if (!controls || !composerApi || !opts) return;
    controls.replaceChildren();
    const addSel = (items, active, getVal, getLbl, onChange) => {
      if (!items || items.length <= 1) return;
      const s = document.createElement("select");
      for (const it of items) {
        const o = document.createElement("option");
        o.value = getVal(it);
        o.textContent = getLbl(it);
        if (o.value === active) o.selected = true;
        s.appendChild(o);
      }
      s.addEventListener("change", () => onChange(s.value));
      controls.appendChild(s);
    };
    if (uiFlags.showModelSwitcher) addSel(opts.models, sel.model, (m) => m.modelId, (m) => m.displayName, (v) => composerApi.swapModel(v));
    if (uiFlags.showFaceplateSwitcher) addSel(opts.faceplates, sel.faceplate, (p) => p.id, (p) => p.displayName, (v) => composerApi.swapFaceplate(v));
    if (uiFlags.showLcdSwitcher) addSel(opts.lcds, sel.lcd, (p) => p.id, (p) => p.displayName, (v) => composerApi.swapLcd(v));
    if (uiFlags.showShellSwitcher) addSel(opts.shells, sel.shell, (p) => p.id, (p) => p.displayName, (v) => composerApi.swapShell(v));
    if (uiFlags.showBackendSwitcher) addSel(opts.backends, sel.backend, (p) => p.id, (p) => p.displayName, (v) => composerApi.swapBackend(v));
  }

  renderSwitchers(ctx.selection, ctx.availableOptions);

  return {
    id: PLUGIN_ID,
    faceplateSlot,
    presenterLcdSlot: null,
    onSelectionChange({ selection, availableOptions }) {
      renderSwitchers(selection, availableOptions);
    },
    destroy() {
      root.remove();
    },
  };
}

export default mountShell;
