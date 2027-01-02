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
export { renderListMenu, drawListScrollbar } from "./screen-list.mjs";
export {
  renderDialogScreen,
  renderErrorScreen,
  renderResetConfirm,
  renderResetDone,
  renderContrastScreen,
  renderRecallTable,
  renderModeIdle,
} from "./screen-dialog.mjs";
export {
  buildMathBox,
  paintBoxWithOverflow,
  drawDotArrowLeft,
  drawDotArrowRight,
  drawPlaceholderBox,
} from "./math2d-layout.mjs";
export { renderCalcScreen } from "./screen-calc.mjs";

import { LcdFramebuffer } from "./framebuffer.mjs";
import { renderMainMenu } from "./screen-menu.mjs";
import { renderListMenu } from "./screen-list.mjs";
import { renderDialogScreen, renderModeIdle } from "./screen-dialog.mjs";
import { renderCalcScreen } from "./screen-calc.mjs";

/**
 * Renders a DisplayFrame into an LcdFramebuffer instance.
 * Supported screen archetypes (M-LCD-1 + M-LCD-2 + M-LCD-3):
 *   - MainMenu (12 modes, 2 pages, 0-pixel-diff)
 *   - ListMenu / SetupMenu (SETUP 1..4 pages, OPTN, Mode Entry, CONST/CONV, inline prompts)
 *   - ErrorScreen / ErrorOverlay (all 10 official fx-580VN X errors)
 *   - DialogScreen (ResetConfirm, ResetDone, Contrast, RecallTable)
 *   - NormalInput / CalcScreen (MathI/MathO 2D, LineI, cursors, overflow, SOLVE/CALC, Disp)
 *   - ModeIdle (Calculate/Complex/Base-N/Matrix/Verify idle states)
 */
export function renderDisplayFrameToFramebuffer(fb, frame, atlas) {
  if (!frame) {
    fb.clear();
    return fb;
  }

  switch (frame.screen) {
    case "MainMenu":
      renderMainMenu(fb, frame, atlas);
      return fb;

    case "ListMenu":
    case "SetupMenu":
      renderListMenu(fb, frame, atlas);
      return fb;

    case "ErrorScreen":
    case "ErrorOverlay":
    case "DialogScreen":
    case "ResetConfirm":
    case "ResetDone":
    case "Contrast":
    case "RecallTable":
      renderDialogScreen(fb, frame, atlas);
      return fb;

    case "NormalInput":
    case "CalcScreen":
    case "SolvePrompt":
    case "SolveResult":
    case "CalcPrompt":
      renderCalcScreen(fb, frame, atlas);
      return fb;

    case "ModeIdle":
    default:
      renderModeIdle(fb, frame, atlas);
      return fb;
  }
}

/**
 * Convenience stateless helper returning a 582x219 RGBA Uint8ClampedArray.
 */
export function renderDisplayFrameToRgba3x(frame, atlas, themeOrId = "light-pure-bw", options = {}) {
  const fb = new LcdFramebuffer();
  renderDisplayFrameToFramebuffer(fb, frame, atlas);
  return fb.compositeRgba3x(atlas, themeOrId, options);
}
