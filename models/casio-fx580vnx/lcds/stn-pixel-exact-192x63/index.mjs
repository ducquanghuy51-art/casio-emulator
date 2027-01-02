/**
 * Plugin: casio-fx580vnx/lcd/stn-pixel-exact-192x63
 *
 * Hardware-Exact Casio fx-580VN X LCD Plugin (DES-005 / PLAN-005 M-LCD-5):
 *  - 194x73 logical grid (17 real 3x annunciator electrodes + 192x63 1-bit dot-matrix)
 *  - Verified 0-pixel-diff across 194 official screens & all 12 modes
 *  - Deterministic Light STN & Dark OLED theme switching via setTheme()
 *  - 100% standalone: imports ONLY @casio/contracts + casio-fx580vnx-ui-spec/src/lcd-pixel-engine/
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";
import { mountPixelExactLcd } from "../../../../casio-fx580vnx-ui-spec/src/lcd-pixel-engine/dom-canvas-adapter.mjs";

export const PLUGIN_ID = "casio-fx580vnx/lcd/stn-pixel-exact-192x63";
export const MODEL_ID = "casio-fx580vnx";
export const CONTRACT = CONTRACT_VERSION;

export async function mountLcd(lcdSlotEl, ctx = {}) {
  return mountPixelExactLcd(lcdSlotEl, ctx, {
    pluginId: PLUGIN_ID,
    modelId: MODEL_ID,
    defaultTheme: "light-stn",
  });
}

export default mountLcd;
