/**
 * Plugin: shell/compact-widget
 *
 * Model-agnostic minimal embeddable widget shell (DES-004).
 */

import { CONTRACT_VERSION } from "../../packages/contracts/src/index.mjs";

export const PLUGIN_ID = "shell/compact-widget";
export const CONTRACT = CONTRACT_VERSION;

const STYLE_ID = "plugin-style-shell-compact-widget";

function ensureStyles() {
  if (typeof document === "undefined" || document.getElementById(STYLE_ID)) return;
  const s = document.createElement("style");
  s.id = STYLE_ID;
  s.textContent = `
    .sh-cmp-root {
      display: inline-flex;
      flex-direction: column;
      align-items: center;
      gap: 6px;
      padding: 8px;
      border-radius: 16px;
      background: rgba(15, 23, 42, 0.92);
      border: 1px solid rgba(148, 163, 184, 0.24);
      box-sizing: border-box;
      width: 100%;
      max-width: 310px;
      font-family: system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif;
    }
    .sh-cmp-bar {
      width: 100%;
      display: flex;
      gap: 4px;
      flex-wrap: wrap;
    }
    .sh-cmp-bar select {
      flex: 1 1 90px;
      background: #1e293b;
      color: #f1f5f9;
      border: 1px solid rgba(148, 163, 184, 0.3);
      border-radius: 5px;
      font-size: 10.5px;
      padding: 3px 4px;
    }
    .sh-cmp-stage {
      width: 100%;
    }
  `;
  document.head.appendChild(s);
}

export function mountShell(rootEl, ctx = {}) {
  if (!rootEl) throw new TypeError(`${PLUGIN_ID}: rootEl is required`);
  ensureStyles();

  const { uiFlags = {}, composerApi } = ctx;
  const hasSwitchers =
    Boolean(uiFlags.showModelSwitcher) ||
    Boolean(uiFlags.showFaceplateSwitcher) ||
    Boolean(uiFlags.showLcdSwitcher) ||
    Boolean(uiFlags.showShellSwitcher) ||
    Boolean(uiFlags.showBackendSwitcher);

  const root = document.createElement("div");
  root.className = "sh-cmp-root";
  root.setAttribute("data-shell-id", PLUGIN_ID);

  let bar = null;
  if (hasSwitchers) {
    bar = document.createElement("div");
    bar.className = "sh-cmp-bar";
    root.appendChild(bar);
  }

  const faceplateSlot = document.createElement("div");
  faceplateSlot.className = "sh-cmp-stage";
  faceplateSlot.setAttribute("data-faceplate-slot", "true");
  root.appendChild(faceplateSlot);
  rootEl.replaceChildren(root);

  function renderSwitchers(sel, opts) {
    if (!bar || !composerApi || !opts) return;
    bar.replaceChildren();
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
      bar.appendChild(s);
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
