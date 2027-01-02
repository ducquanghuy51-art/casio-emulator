/**
 * Plugin: shell/desktop-studio
 *
 * Model-agnostic Desktop/Laptop Studio shell (DES-004).
 * Imports ONLY from @casio/contracts — zero knowledge of any specific calculator model.
 */

import { CONTRACT_VERSION } from "../../packages/contracts/src/index.mjs";

export const PLUGIN_ID = "shell/desktop-studio";
export const CONTRACT = CONTRACT_VERSION;

const STYLE_ID = "plugin-style-shell-desktop-studio";

function ensureStyles() {
  if (typeof document === "undefined" || document.getElementById(STYLE_ID)) return;
  const s = document.createElement("style");
  s.id = STYLE_ID;
  s.textContent = `
    .sh-desk-root {
      display: grid;
      grid-template-rows: auto 1fr;
      min-height: 100%;
      width: 100%;
      background: radial-gradient(circle at 20% 0%, #1e293b 0%, #0f172a 65%, #020617 100%);
      color: #e2e8f0;
      font-family: system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif;
      box-sizing: border-box;
    }
    .sh-desk-bar {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 10px;
      padding: 10px 18px;
      background: rgba(15, 23, 42, 0.86);
      border-bottom: 1px solid rgba(148, 163, 184, 0.2);
    }
    .sh-desk-brand {
      font-weight: 700;
      font-size: 14px;
      color: #f8fafc;
      margin-right: auto;
      letter-spacing: 0.2px;
    }
    .sh-desk-ctrl {
      display: inline-flex;
      align-items: center;
      gap: 6px;
      font-size: 12px;
      color: #94a3b8;
    }
    .sh-desk-ctrl select {
      background: #1e293b;
      color: #f1f5f9;
      border: 1px solid rgba(148, 163, 184, 0.35);
      border-radius: 6px;
      padding: 4px 8px;
      font-size: 12px;
      cursor: pointer;
    }
    .sh-desk-body {
      display: grid;
      grid-template-columns: minmax(300px, 410px) minmax(280px, 1fr);
      gap: 24px;
      padding: 20px 24px;
      align-items: start;
      max-width: 1180px;
      width: 100%;
      margin: 0 auto;
      box-sizing: border-box;
    }
    @media (max-width: 820px) {
      .sh-desk-body { grid-template-columns: 1fr; }
    }
    .sh-desk-stage {
      display: flex;
      justify-content: center;
      align-items: flex-start;
      width: 100%;
    }
    .sh-desk-side {
      display: flex;
      flex-direction: column;
      gap: 16px;
    }
    .sh-desk-card {
      background: rgba(15, 23, 42, 0.72);
      border: 1px solid rgba(148, 163, 184, 0.22);
      border-radius: 12px;
      padding: 14px 16px;
    }
    .sh-desk-card h3 {
      margin: 0 0 10px 0;
      font-size: 12px;
      text-transform: uppercase;
      letter-spacing: 0.08em;
      color: #94a3b8;
    }
    .sh-desk-presenter {
      width: 100%;
      aspect-ratio: var(--lcd-aspect, 192 / 63);
      border-radius: 8px;
      overflow: hidden;
      border: 2px solid #334155;
      background: #0b1120;
    }
    .sh-desk-tape {
      display: flex;
      flex-wrap: wrap;
      gap: 5px;
      min-height: 28px;
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
      font-size: 11px;
    }
    .sh-desk-chip {
      padding: 2px 6px;
      border-radius: 4px;
      background: rgba(56, 189, 248, 0.16);
      color: #bae6fd;
      border: 1px solid rgba(56, 189, 248, 0.35);
    }
    .sh-desk-meta {
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
      font-size: 11.5px;
      color: #cbd5e1;
      line-height: 1.5;
    }
  `;
  document.head.appendChild(s);
}

function buildSelect(labelText, items, activeValue, getValue, getLabel, onChange) {
  const wrap = document.createElement("label");
  wrap.className = "sh-desk-ctrl";
  const span = document.createElement("span");
  span.textContent = labelText;
  const sel = document.createElement("select");
  for (const item of items) {
    const opt = document.createElement("option");
    opt.value = getValue(item);
    opt.textContent = getLabel(item);
    if (opt.value === activeValue) opt.selected = true;
    sel.appendChild(opt);
  }
  sel.addEventListener("change", () => onChange(sel.value));
  wrap.append(span, sel);
  return { wrap, sel };
}

export function mountShell(rootEl, ctx = {}) {
  if (!rootEl) throw new TypeError(`${PLUGIN_ID}: rootEl is required`);
  ensureStyles();

  const { targetConfig, uiFlags = {}, composerApi } = ctx;
  const root = document.createElement("div");
  root.className = "sh-desk-root";
  root.setAttribute("data-shell-id", PLUGIN_ID);

  const bar = document.createElement("header");
  bar.className = "sh-desk-bar";
  const brand = document.createElement("div");
  brand.className = "sh-desk-brand";
  brand.textContent = targetConfig?.appName || "Calculator Desktop Studio";
  const switcherHost = document.createElement("div");
  switcherHost.style.display = "flex";
  switcherHost.style.flexWrap = "wrap";
  switcherHost.style.gap = "10px";
  bar.append(brand, switcherHost);

  const body = document.createElement("main");
  body.className = "sh-desk-body";

  const faceplateSlot = document.createElement("section");
  faceplateSlot.className = "sh-desk-stage";
  faceplateSlot.setAttribute("data-faceplate-slot", "true");

  const side = document.createElement("aside");
  side.className = "sh-desk-side";

  const presenterCard = document.createElement("div");
  presenterCard.className = "sh-desk-card";
  const pHead = document.createElement("h3");
  pHead.textContent = "Presenter LCD (Live Mirror)";
  const presenterLcdSlot = document.createElement("div");
  presenterLcdSlot.className = "sh-desk-presenter";
  presenterLcdSlot.setAttribute("data-presenter-lcd-slot", "true");
  presenterCard.append(pHead, presenterLcdSlot);

  const tapeCard = document.createElement("div");
  tapeCard.className = "sh-desk-card";
  const tHead = document.createElement("h3");
  tHead.textContent = "Keystroke Tape";
  const tape = document.createElement("div");
  tape.className = "sh-desk-tape";
  tapeCard.append(tHead, tape);

  const stateCard = document.createElement("div");
  stateCard.className = "sh-desk-card";
  const sHead = document.createElement("h3");
  sHead.textContent = "Active Frame State";
  const meta = document.createElement("div");
  meta.className = "sh-desk-meta";
  meta.textContent = "Ready";
  stateCard.append(sHead, meta);

  side.append(presenterCard, tapeCard, stateCard);
  body.append(faceplateSlot, side);
  root.append(bar, body);
  rootEl.replaceChildren(root);

  function renderSwitchers(selection, opts) {
    switcherHost.replaceChildren();
    if (!composerApi || !opts) return;
    if (uiFlags.showModelSwitcher && opts.models?.length > 1) {
      switcherHost.append(
        buildSelect("Model", opts.models, selection.model, (m) => m.modelId, (m) => m.displayName, (v) => composerApi.swapModel(v)).wrap
      );
    }
    if (uiFlags.showFaceplateSwitcher && opts.faceplates?.length > 1) {
      switcherHost.append(
        buildSelect("Faceplate", opts.faceplates, selection.faceplate, (p) => p.id, (p) => p.displayName, (v) => composerApi.swapFaceplate(v)).wrap
      );
    }
    if (uiFlags.showLcdSwitcher && opts.lcds?.length > 1) {
      switcherHost.append(
        buildSelect("LCD", opts.lcds, selection.lcd, (p) => p.id, (p) => p.displayName, (v) => composerApi.swapLcd(v)).wrap
      );
    }
    if (uiFlags.showShellSwitcher && opts.shells?.length > 1) {
      switcherHost.append(
        buildSelect("Device", opts.shells, selection.shell, (p) => p.id, (p) => p.displayName, (v) => composerApi.swapShell(v)).wrap
      );
    }
    if (uiFlags.showBackendSwitcher && opts.backends?.length > 1) {
      switcherHost.append(
        buildSelect("Backend", opts.backends, selection.backend, (p) => p.id, (p) => p.displayName, (v) => composerApi.swapBackend(v)).wrap
      );
    }
  }

  renderSwitchers(ctx.selection, ctx.availableOptions);

  const keyHistory = [];

  return {
    id: PLUGIN_ID,
    faceplateSlot,
    presenterLcdSlot,
    onFrame(frame) {
      meta.textContent = `screen=${frame.screen} | mode=${frame.mode} | display=${frame.display ?? "—"} | indicators=[${(frame.indicators || []).join(", ")}]`;
    },
    onKeyEvent(keyId) {
      keyHistory.push(keyId.replace(/^KEY_/, ""));
      if (keyHistory.length > 24) keyHistory.shift();
      tape.replaceChildren();
      for (const k of keyHistory) {
        const chip = document.createElement("span");
        chip.className = "sh-desk-chip";
        chip.textContent = k;
        tape.appendChild(chip);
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
