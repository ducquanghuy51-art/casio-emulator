/**
 * Plugin: casio-fx580vnx/lcd/stn-math2d-svg
 *
 * The same LCD on a darker green glass and on a paper-white one.
 * Standalone: imports ONLY @casio/contracts + casio-fx580vnx-ui-spec/src/svg-lcd.mjs.
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";
import { mountSvgLcd } from "../../../../casio-fx580vnx-ui-spec/src/svg-lcd.mjs";

export const PLUGIN_ID = "casio-fx580vnx/lcd/stn-math2d-svg";
export const MODEL_ID = "casio-fx580vnx";
export const CONTRACT = CONTRACT_VERSION;

const THEMES = {
  "stn-classic": { bg: "#D6E4D5", ink: "#050A06" },
  "stn-paper": { bg: "#ECEEE6", ink: "#111612" },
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
