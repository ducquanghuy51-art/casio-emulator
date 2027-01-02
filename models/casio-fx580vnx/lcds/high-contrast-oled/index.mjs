/**
 * Plugin: casio-fx580vnx/lcd/high-contrast-oled
 *
 * Upgraded Pixel-Exact Dark OLED LCD Plugin for Casio fx-580VN X (DES-005 / PLAN-005 M-LCD-5):
 *  - Deterministic Dark OLED derivation from the exact same 194x73 hardware framebuffer
 *    (0 pixel diff duality vs Light STN; supports dark-oled-cyan, dark-oled-amber, dark-oled-emerald, dark-pure-bw).
 *  - 100% standalone: imports ONLY @casio/contracts + casio-fx580vnx-ui-spec/src/lcd-pixel-engine/.
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";
import { mountPixelExactLcd } from "../../../../casio-fx580vnx-ui-spec/src/lcd-pixel-engine/dom-canvas-adapter.mjs";

export const PLUGIN_ID = "casio-fx580vnx/lcd/high-contrast-oled";
export const MODEL_ID = "casio-fx580vnx";
export const CONTRACT = CONTRACT_VERSION;

const OLED_THEMES = [
  "dark-oled-cyan",
  "dark-oled-amber",
  "dark-oled-emerald",
  "dark-pure-bw",
];

export async function mountLcd(lcdSlotEl, ctx = {}) {
  return mountPixelExactLcd(lcdSlotEl, ctx, {
    pluginId: PLUGIN_ID,
    modelId: MODEL_ID,
    defaultTheme: "dark-oled-cyan",
    allowedThemes: OLED_THEMES,
  });
}

export default mountLcd;
