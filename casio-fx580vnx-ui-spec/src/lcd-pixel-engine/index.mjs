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
export { inputLineToMath2d, resultToMath2d } from "./linear-math2d.mjs";
export { renderCalcScreen } from "./screen-calc.mjs";
export {
  renderMatrixVectorScreen,
  renderDataTableScreen,
  renderStatCalcResultsScreen,
  renderParamFormScreen,
  renderRatioEditorScreen,
  renderBaseNScreen,
} from "./screen-grids.mjs";
export {
  renderSimulGridScreen,
  renderPolyIneqEditorScreen,
  renderEquationResultScreen,
} from "./screen-equations.mjs";

import { LcdFramebuffer } from "./framebuffer.mjs";
import { renderMainMenu } from "./screen-menu.mjs";
import { renderListMenu } from "./screen-list.mjs";
import { renderDialogScreen, renderModeIdle } from "./screen-dialog.mjs";
import { renderCalcScreen } from "./screen-calc.mjs";
import {
  renderMatrixVectorScreen,
  renderDataTableScreen,
  renderStatCalcResultsScreen,
  renderParamFormScreen,
  renderRatioEditorScreen,
  renderBaseNScreen,
} from "./screen-grids.mjs";
import {
  renderSimulGridScreen,
  renderPolyIneqEditorScreen,
  renderEquationResultScreen,
} from "./screen-equations.mjs";

const reportedScreens = new Set();

/** Screens without a layout yet show their text lines, or at least their name, never a blank LCD. */
function renderPlainText(fb, frame, atlas) {
  if (!reportedScreens.has(frame.screen)) {
    reportedScreens.add(frame.screen);
    console.warn(`[lcd-pixel-engine] No layout for screen "${frame.screen}", showing its text`);
  }
  const lines = frame.outputLines?.length ? frame.outputLines : [String(frame.screen)];
  const first = Math.max(0, lines.indexOf(frame.inputLine));
  renderListMenu(fb, { rows: lines.slice(first, first + 4), indicators: frame.indicators }, atlas);
}

/**
 * Renders a DisplayFrame into an LcdFramebuffer instance.
 * Supported screen archetypes (M-LCD-1 + M-LCD-2 + M-LCD-3 + M-LCD-4):
 *   - MainMenu (12 modes, 2 pages, 0-pixel-diff)
 *   - ListMenu / SetupMenu (SETUP 1..4 pages, OPTN, Mode Entry, CONST/CONV, inline prompts)
 *   - ErrorScreen / ErrorOverlay (all 10 official fx-580VN X errors)
 *   - DialogScreen (ResetConfirm, ResetDone, Contrast, RecallTable)
 *   - NormalInput / CalcScreen (MathI/MathO 2D, LineI, cursors, overflow, SOLVE/CALC, Disp)
 *   - MatrixEditor / VectorEditor / MatrixAns / VectorAns (mini_6x7 brackets + bottom preview)
 *   - StatTable / TableGrid (mini_6x7 vertical column tables + bottom preview)
 *   - StatCalcResults (6-row compact_6x9 results + scrollbar)
 *   - ParamForm (Table Range, Distribution Normal PD/CD/etc.)
 *   - RatioEditor (inline underlined compact_6x9 ratio form)
 *   - BaseN ([Dec]/[Hex]/[Bin] 32-bit/[Oct])
 *   - SimulGrid (2-4 equation curly brace grid)
 *   - PolyEditor / IneqEditor (deg 2-4 coeff grid)
 *   - EquationResult (Simul/Poly/Extrema/Inequality 1D & 2D results with overflow)
 *   - ModeIdle (Calculate/Complex/Base-N/Matrix/Statistics/Verify idle states)
 *   - anything else: plain text lines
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

    case "MatrixEditor":
    case "VectorEditor":
    case "MatrixAns":
    case "VectorAns":
      renderMatrixVectorScreen(fb, frame, atlas);
      return fb;

    case "StatTable":
    case "TableGrid":
      renderDataTableScreen(fb, frame, atlas);
      return fb;

    case "StatCalcResults":
      renderStatCalcResultsScreen(fb, frame, atlas);
      return fb;

    case "ParamForm":
      renderParamFormScreen(fb, frame, atlas);
      return fb;

    case "RatioEditor":
      renderRatioEditorScreen(fb, frame, atlas);
      return fb;

    case "BaseN":
      renderBaseNScreen(fb, frame, atlas);
      return fb;

    case "SimulGrid":
      renderSimulGridScreen(fb, frame, atlas);
      return fb;

    case "PolyEditor":
    case "IneqEditor":
      renderPolyIneqEditorScreen(fb, frame, atlas);
      return fb;

    case "EquationResult":
      renderEquationResultScreen(fb, frame, atlas);
      return fb;

    case "ModeIdle":
      renderModeIdle(fb, frame, atlas);
      return fb;

    default:
      renderPlainText(fb, frame, atlas);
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
