/**
 * Plugin: casio-fx580vnx/lcd/stn-classic-192x63
 *
 * SVG status bar, MENU and error screen around the dot matrix, on classic STN glass.
 * Standalone: imports ONLY @casio/contracts + casio-fx580vnx-ui-spec/src/svg-lcd.mjs.
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";
import { mountSvgLcd } from "../../../../casio-fx580vnx-ui-spec/src/svg-lcd.mjs";

export const PLUGIN_ID = "casio-fx580vnx/lcd/stn-classic-192x63";
export const MODEL_ID = "casio-fx580vnx";
export const CONTRACT = CONTRACT_VERSION;

const THEMES = {
  "stn-classic": { bg: "#D7E3D7", ink: "#000100" },
  "stn-mint": { bg: "#CFE6D8", ink: "#051911" },
  "stn-amber": { bg: "#E7DFC5", ink: "#241B08" },
};

export async function mountLcd(lcdSlotEl, ctx = {}) {
  return mountSvgLcd(lcdSlotEl, ctx, {
    pluginId: PLUGIN_ID,
    modelId: MODEL_ID,
    themes: THEMES,
    defaultTheme: "stn-classic",
  });
}

export default mountLcd;
