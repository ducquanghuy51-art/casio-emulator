/**
 * Plugin: shell/tablet-split
 *
 * Model-agnostic Tablet split-screen shell (DES-004).
 */

import { CONTRACT_VERSION } from "../../packages/contracts/src/index.mjs";

export const PLUGIN_ID = "shell/tablet-split";
export const CONTRACT = CONTRACT_VERSION;

const STYLE_ID = "plugin-style-shell-tablet-split";

function ensureStyles() {
  if (typeof document === "undefined" || document.getElementById(STYLE_ID)) return;
  const s = document.createElement("style");
  s.id = STYLE_ID;
  s.textContent = `
    .sh-tab-root {
      display: flex;
      flex-direction: column;
      min-height: 100%;
      width: 100%;
      background: linear-gradient(160deg, #0f172a 0%, #1e293b 100%);
      color: #f1f5f9;
      font-family: system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif;
    }
    .sh-tab-bar {
      display: flex;
      flex-wrap: wrap;
      gap: 8px;
      align-items: center;
      padding: 8px 14px;
      border-bottom: 1px solid rgba(148, 163, 184, 0.2);
      background: rgba(15, 23, 42, 0.8);
    }
    .sh-tab-bar select {
      background: #1e293b;
      color: #f8fafc;
      border: 1px solid rgba(148, 163, 184, 0.35);
      border-radius: 6px;
      padding: 4px 7px;
      font-size: 12px;
    }
    .sh-tab-grid {
      display: grid;
      grid-template-columns: minmax(260px, 360px) 1fr;
      gap: 16px;
      padding: 16px;
      max-width: 960px;
      width: 100%;
      margin: 0 auto;
      box-sizing: border-box;
      align-items: start;
    }
    @media (max-width: 680px) {
      .sh-tab-grid { grid-template-columns: 1fr; }
    }
    .sh-tab-panel {
      display: flex;
      flex-direction: column;
      gap: 12px;
      background: rgba(15, 23, 42, 0.65);
      border: 1px solid rgba(148, 163, 184, 0.22);
      border-radius: 12px;
      padding: 12px;
    }
    .sh-tab-presenter {
      width: 100%;
      aspect-ratio: var(--lcd-aspect, 192 / 63);
      border-radius: 6px;
      overflow: hidden;
      border: 1.5px solid #475569;
    }
    .sh-tab-hist {
      margin: 0;
      padding: 0;
      list-style: none;
      display: flex;
      flex-direction: column;
      gap: 6px;
      font-family: ui-monospace, Menlo, monospace;
      font-size: 12px;
    }
    .sh-tab-hist li {
      display: flex;
      justify-content: space-between;
      padding: 5px 8px;
      background: rgba(30, 41, 59, 0.8);
      border-radius: 6px;
    }
  `;
  document.head.appendChild(s);
}

export function mountShell(rootEl, ctx = {}) {
  if (!rootEl) throw new TypeError(`${PLUGIN_ID}: rootEl is required`);
  ensureStyles();

  const { targetConfig, uiFlags = {}, composerApi } = ctx;
  const root = document.createElement("div");
  root.className = "sh-tab-root";
  root.setAttribute("data-shell-id", PLUGIN_ID);

  const bar = document.createElement("header");
  bar.className = "sh-tab-bar";
  const title = document.createElement("strong");
  title.style.fontSize = "13px";
  title.style.marginRight = "auto";
  title.textContent = targetConfig?.appName || "Tablet Calculator";
  const controls = document.createElement("div");
  controls.style.display = "flex";
  controls.style.flexWrap = "wrap";
  controls.style.gap = "8px";
  bar.append(title, controls);

  const grid = document.createElement("div");
  grid.className = "sh-tab-grid";

  const faceplateSlot = document.createElement("div");
  faceplateSlot.setAttribute("data-faceplate-slot", "true");

  const panel = document.createElement("div");
  panel.className = "sh-tab-panel";
  const presenterLcdSlot = document.createElement("div");
  presenterLcdSlot.className = "sh-tab-presenter";
  presenterLcdSlot.setAttribute("data-presenter-lcd-slot", "true");

  const histList = document.createElement("ul");
  histList.className = "sh-tab-hist";
  panel.append(presenterLcdSlot, histList);

  grid.append(faceplateSlot, panel);
  root.append(bar, grid);
  rootEl.replaceChildren(root);

  function addSel(items, active, getVal, getLbl, onChange) {
    const sel = document.createElement("select");
    for (const it of items) {
      const o = document.createElement("option");
      o.value = getVal(it);
      o.textContent = getLbl(it);
      if (o.value === active) o.selected = true;
      sel.appendChild(o);
    }
    sel.addEventListener("change", () => onChange(sel.value));
    controls.appendChild(sel);
  }

  function renderSwitchers(sel, opts) {
    controls.replaceChildren();
    if (!composerApi || !opts) return;
    if (uiFlags.showModelSwitcher && opts.models?.length > 1) {
      addSel(opts.models, sel.model, (m) => m.modelId, (m) => m.displayName, (v) => composerApi.swapModel(v));
    }
    if (uiFlags.showFaceplateSwitcher && opts.faceplates?.length > 1) {
      addSel(opts.faceplates, sel.faceplate, (p) => p.id, (p) => p.displayName, (v) => composerApi.swapFaceplate(v));
    }
    if (uiFlags.showLcdSwitcher && opts.lcds?.length > 1) {
      addSel(opts.lcds, sel.lcd, (p) => p.id, (p) => p.displayName, (v) => composerApi.swapLcd(v));
    }
    if (uiFlags.showShellSwitcher && opts.shells?.length > 1) {
      addSel(opts.shells, sel.shell, (p) => p.id, (p) => p.displayName, (v) => composerApi.swapShell(v));
    }
    if (uiFlags.showBackendSwitcher && opts.backends?.length > 1) {
      addSel(opts.backends, sel.backend, (p) => p.id, (p) => p.displayName, (v) => composerApi.swapBackend(v));
    }
  }

  renderSwitchers(ctx.selection, ctx.availableOptions);
  const history = [];

  return {
    id: PLUGIN_ID,
    faceplateSlot,
    presenterLcdSlot,
    onFrame(frame) {
      if (frame.showingResult && frame.inputLine && frame.display) {
        const entry = `${frame.inputLine} = ${frame.display}`;
        if (history[0] !== entry) {
          history.unshift(entry);
          if (history.length > 8) history.pop();
          histList.replaceChildren();
          for (const row of history) {
            const li = document.createElement("li");
            li.textContent = row;
            histList.appendChild(li);
          }
        }
      }
    },
    onSelectionChange({ selection, availableOptions }) {
      renderSwitchers(selection, availableOptions);
    },
    destroy() {
      root.remove();
    },
  };
}

export default mountShell;
