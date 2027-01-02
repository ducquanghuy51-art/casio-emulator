/**
 * Casio fx-580VN X Dialog & System Screen Renderer (DES-005 / PLAN-005 M-LCD-2)
 *
 * Covers pixel-exact hardware layouts for:
 *   - ErrorScreen (all 10 official fx-580VN X error codes, NO black banner)
 *   - ResetConfirm ("Reset OK?", target, "[=]   :Yes", "[AC]  :Cancel")
 *   - ResetDone ("Reset!", target, "Press [AC] key")
 *   - Contrast ("Contrast", "Light" / "Dark", "[◀]" / "[▶]")
 *   - RecallTable (5-row compact 6x9 variable table A..F, x, y, M)
 *   - ModeIdle (Base-N "[Dec]", bottom-right "Verify" / "Matrix", blank Calculate/Complex)
 */

import { paintRecallText } from "./small-text.mjs";

const RECALL_ORDER_LEFT = ["A", "C", "E", "M", "𝑦"];
const RECALL_ORDER_RIGHT = ["B", "D", "F", "𝑥", "𝑧"];

function drawCenteredPrimary(fb, y, text, font) {
  const w = String(text).length * font.cellWidth;
  const x = Math.floor((192 - w) / 2);
  fb.drawText(x, y, text, font, { transparentZero: true });
}

export function renderErrorScreen(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) {
    fb.setAnnunciators(frame.indicators);
  }
  const font = atlas.fonts.primary;
  const title = frame?.error?.code || frame?.errorCode || frame?.display || "Math ERROR";
  fb.drawText(0, 0, title, font, { transparentZero: true });
  fb.drawText(0, 32, "[AC]  :Cancel", font, { transparentZero: true });
  // A message of the fallback engine has no place in the line to go to
  if (frame?.error?.actions?.every((action) => !action.includes("Goto"))) return;
  fb.drawText(0, 48, "[◀][▶]:Goto", font, { transparentZero: true });
}

export function renderResetConfirm(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) {
    fb.setAnnunciators(frame.indicators);
  }
  const font = atlas.fonts.primary;
  const target = frame?.resetTarget || frame?.subtitle || "Setup Data";
  drawCenteredPrimary(fb, 0, "Reset OK?", font);
  fb.drawText(0, 16, target, font, { transparentZero: true });
  fb.drawText(0, 32, "[=]   :Yes", font, { transparentZero: true });
  fb.drawText(0, 48, "[AC]  :Cancel", font, { transparentZero: true });
}

export function renderResetDone(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) {
    fb.setAnnunciators(frame.indicators);
  }
  const font = atlas.fonts.primary;
  const target = frame?.resetTarget || frame?.subtitle || "Setup Data";
  drawCenteredPrimary(fb, 0, "Reset!", font);
  fb.drawText(0, 16, target, font, { transparentZero: true });
  drawCenteredPrimary(fb, 48, "Press [AC] key", font);
}

export function renderContrastScreen(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) {
    fb.setAnnunciators(frame.indicators);
  }
  const font = atlas.fonts.primary;
  fb.drawText(0, 0, "Contrast", font, { transparentZero: true });
  fb.drawText(0, 32, "Light", font, { transparentZero: true });
  fb.drawText(148, 32, "Dark", font, { transparentZero: true });
  fb.drawText(11, 48, "[◀]", font, { transparentZero: true });
  fb.drawText(148, 48, "[▶]", font, { transparentZero: true });
}

export function renderRecallTable(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) {
    fb.setAnnunciators(frame.indicators);
  }
  const font = atlas.fonts.compact;
  const vars = frame?.recallVars || {};
  const lookup = (key) => {
    if (vars[key] !== undefined) return String(vars[key]);
    if (key === "𝑥" && vars.x !== undefined) return String(vars.x);
    if (key === "𝑦" && vars.y !== undefined) return String(vars.y);
    if (key === "𝑧" && vars.z !== undefined) return String(vars.z);
    return "0";
  };

  for (let i = 0; i < RECALL_ORDER_LEFT.length; i++) {
    const k = RECALL_ORDER_LEFT[i];
    paintRecallText(fb, 1, i * 12, `${k}=${lookup(k)}`, font);
  }
  for (let i = 0; i < RECALL_ORDER_RIGHT.length; i++) {
    const k = RECALL_ORDER_RIGHT[i];
    paintRecallText(fb, 97, i * 12, `${k}=${lookup(k)}`, font);
  }
}

export function renderModeIdle(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) {
    fb.setAnnunciators(frame.indicators);
  }
  const font = atlas.fonts.primary;

  if (frame?.baseNRadix) {
    fb.drawText(0, 0, `[${frame.baseNRadix}]`, font, { transparentZero: true });
  }
  if (frame?.cursorVisible) {
    fb.fillRect(0, 0, 3, 13, 1);
  }
  if (frame?.modeLabelBottomRight) {
    const lines = Array.isArray(frame.modeLabelBottomRight)
      ? frame.modeLabelBottomRight
      : [String(frame.modeLabelBottomRight)];
    const startY = lines.length === 1 ? 49 : 49 - (lines.length - 1) * 14;
    for (let i = 0; i < lines.length; i++) {
      const label = String(lines[i]);
      const x = Math.max(0, 192 - Array.from(label).length * font.cellWidth);
      fb.drawText(x, startY + i * 14, label, font, { transparentZero: true });
    }
  }
}

export function renderDialogScreen(fb, frame, atlas) {
  const kind = frame?.dialogKind || frame?.screen;
  if (kind === "ErrorScreen" || kind === "ErrorOverlay" || kind === "error") {
    return renderErrorScreen(fb, frame, atlas);
  }
  if (kind === "ResetConfirm" || kind === "reset_confirm") {
    return renderResetConfirm(fb, frame, atlas);
  }
  if (kind === "ResetDone" || kind === "reset_done") {
    return renderResetDone(fb, frame, atlas);
  }
  if (kind === "Contrast" || kind === "contrast") {
    return renderContrastScreen(fb, frame, atlas);
  }
  if (kind === "RecallTable" || kind === "recall") {
    return renderRecallTable(fb, frame, atlas);
  }
  return renderModeIdle(fb, frame, atlas);
}
