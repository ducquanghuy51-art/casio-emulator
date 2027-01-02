/**
 * Casio fx-580VN X Pixel-Exact 194x73 Headless LCD Engine (DES-005)
 *
 * Pure zero-DOM JavaScript engine rendering DisplayFrame objects to a hardware-exact
 * 194x73 logical framebuffer (17 hardware annunciator electrodes + 192x63 1-bit dot-matrix)
 * and compositing deterministic 582x219 (3x) RGBA images across Light (STN) & Dark (OLED) themes.
 */

export {
  LCD_THEMES,
  resolveTheme,
  blendInkRgb,
} from "./themes.mjs";

export {
  compileLcdAtlas,
  loadLcdAtlasFromUrl,
  unpackBits1Bit,
} from "./atlas-loader.mjs";

export {
  LcdFramebuffer,
  LCD_LOGICAL_WIDTH,
  LCD_LOGICAL_HEIGHT,
  DOT_WIDTH,
  DOT_HEIGHT,
  DOT_OFFSET_X,
  DOT_OFFSET_Y,
  HARDWARE_SCALE,
  IMAGE_WIDTH_3X,
  IMAGE_HEIGHT_3X,
} from "./framebuffer.mjs";

export { renderMainMenu, resolveMenuCode } from "./screen-menu.mjs";

import { LcdFramebuffer } from "./framebuffer.mjs";
import { renderMainMenu } from "./screen-menu.mjs";

/**
 * Renders a DisplayFrame into an LcdFramebuffer instance.
 * M-LCD-1 supports:
 *   - MainMenu (12 modes, 2 pages, exact 0-pixel-diff)
 *   - Annunciator-only / Idle frame (for Gate L1 & initial idle verification)
 * Subsequent milestones (M-LCD-2..M-LCD-4) plug in ListMenu, DialogScreen, NormalInput, GridEditor, EquationEditor.
 */
export function renderDisplayFrameToFramebuffer(fb, frame, atlas) {
  if (!frame) {
    fb.clear();
    return fb;
  }

  if (frame.screen === "MainMenu") {
    renderMainMenu(fb, frame, atlas);
    return fb;
  }

  // Baseline idle / annunciator frame
  fb.clear();
  if (Array.isArray(frame.indicators)) {
    fb.setAnnunciators(frame.indicators);
  }
  return fb;
}

/**
 * Convenience stateless helper returning a 582x219 RGBA Uint8ClampedArray.
 */
export function renderDisplayFrameToRgba3x(frame, atlas, themeOrId = "light-pure-bw", options = {}) {
  const fb = new LcdFramebuffer();
  renderDisplayFrameToFramebuffer(fb, frame, atlas);
  return fb.compositeRgba3x(atlas, themeOrId, options);
}
