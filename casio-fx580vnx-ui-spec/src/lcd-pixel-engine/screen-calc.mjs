/**
 * Casio fx-580VN X Calculate / NormalInput / CALC / SOLVE Screen Renderer (DES-005 / PLAN-005 M-LCD-3)
 *
 * Renders:
 *   - MathI/MathO & MathI/DecimalO 2D input expressions (top-left) + right-aligned 2D/1D results (bottom-right)
 *   - LineI/LineO & LineI/DecimalO input with 10x3 underscore cursor `_`
 *   - Horizontal viewport scrolling with dot-matrix overflow arrows ◀ & ▶
 *   - MathI insert cursor (3x13 bar) & cursor after INS (8x8 ▸ overlaid on character)
 *   - SOLVE / CALC variable prompt (full-width 192x14 inverted black bar at y=49..62)
 *   - SOLVE result screen (row 2 `x=  root` at y=35, row 3 `L-R=  residual` at y=49)
 *   - Table function input prompt (`f(𝑥)=` / `g(𝑥)=`)
 *   - Multi-statement Disp indicator (`IND_DISP`)
 */

import { textCells } from "./framebuffer.mjs";
import { LINE_BREAK, mathCursorStyle, resultToLine, resultToMath2d } from "./linear-math2d.mjs";
import { buildMathBox, drawBlockCursor, findCursorX, paintBoxWithOverflow } from "./math2d-layout.mjs";
import { invertRect } from "./small-text.mjs";

const BOTTOM_Y = 49;

function buildInputBox(frame, atlas) {
  // Structured 2D AST takes precedence when supplied
  if (frame?.math2d) {
    return buildMathBox(frame.math2d, atlas);
  }

  const raw = String(frame?.inputLine || "");
  const chars = Array.from(raw);
  const showCursor = frame?.cursorVisible ?? !(frame?.showingResult || frame?.solvePrompt || frame?.calcPrompt || frame?.solveResult);
  const isLineI = frame?.ioFormat === "LineI/LineO" || frame?.ioFormat === "LineI/DecimalO";
  const curIdx = Math.max(0, Math.min(frame?.cursorIndex ?? chars.length, chars.length));

  if (!showCursor) {
    return buildMathBox(raw, atlas);
  }

  const style = isLineI && !frame.lineNearlyFull ? "line_underscore" : mathCursorStyle(frame);
  const items = [];
  if (curIdx > 0) items.push(chars.slice(0, curIdx).join(""));
  items.push({ type: "cursor", style });
  if (curIdx < chars.length) items.push(chars.slice(curIdx).join(""));
  return buildMathBox({ type: "row", items }, atlas);
}

function buildResultBox(frame, atlas) {
  if (frame?.resultMath2d) {
    return buildMathBox(frame.resultMath2d, atlas);
  }
  const text = frame?.display ?? frame?.outputLines?.[0] ?? null;
  if (text === null || text === undefined || text === "") return null;
  return buildMathBox(String(text), atlas);
}

/**
 * Horizontal viewport for an expression wider than the 192 px matrix. Reproduces the official
 * captures 01-overflow-both-arrows (scroll 8) and 03-overflow-left-arrow (scroll 56).
 */
function autoViewport(box) {
  const cursorX = findCursorX(box);
  const fits = box.width <= 192 && (cursorX === null || cursorX <= 190); // 34-superscript-digits-0-9.png
  if (fits) return { scrollX: 0, showLeft: false, showRight: false };
  const maxScroll = Math.max(0, box.width - 175);
  const scrollX = cursorX === null ? 0 : Math.min(maxScroll, Math.max(0, cursorX - 168));
  return { scrollX, showLeft: scrollX > 0, showRight: scrollX < maxScroll };
}

/**
 * `label` and the value behind it on one line of primary text, black when highlighted. `cursor` is
 * the caret position while the value is being typed.
 */
export function paintField(fb, { label, value, cursor = null, block = false, highlighted }, y, atlas) {
  const font = atlas.fonts.primary;
  const x = textCells(label).length * font.cellWidth;
  const text = String(value);
  const width = 192 - x;
  const caretX = cursor === null ? 0 : cursor * font.cellWidth;
  // Typed text wider than the line follows the caret
  const scroll = Math.max(0, caretX + 3 - width);
  buildMathBox(cursor === null ? resultToMath2d(text) : text, atlas).paint(fb, x - scroll, y);
  if (cursor !== null) {
    if (block) drawBlockCursor(fb, x + caretX - scroll, y);
    else fb.fillRect(x + caretX - scroll, y, 3, 13, 1);
  }
  fb.fillRect(0, y, x, 14, 0);
  fb.drawText(0, y, label, font, { transparentZero: true });
  if (highlighted) invertRect(fb, 0, y, 192, 14);
}

/** Bottom line of the grids: the highlighted value on the right, or on the left the text being typed. */
export function paintBottomLine(fb, frame, atlas) {
  if (frame?.typingText !== undefined && frame?.typingText !== null) {
    const text = String(frame.typingText);
    const cursor = frame.typingCursor;
    paintInput(fb, {
      inputLine: text,
      cursorVisible: cursor !== undefined && cursor !== null && cursor !== false,
      cursorIndex: Number.isInteger(cursor) ? cursor : undefined,
      lineNearlyFull: frame.lineNearlyFull,
      autoScroll: true,
      inputArrowY: BOTTOM_Y + 2,
    }, atlas, BOTTOM_Y);
    return;
  }
  const value = frame?.activeValue;
  if (value === undefined || value === null || value === "") return;
  const box = buildMathBox(resultToMath2d(String(value)), atlas);
  box.paint(fb, Math.max(0, 192 - box.width), BOTTOM_Y);
}

/** ▶ moves a wide result by 8 px until its end is on the screen (45-…-right.png, 63-…-right.png). */
export function resultViewport(box, frame) {
  if (frame.resultPan === undefined) {
    return {
      scrollX: frame.resultScrollX ?? 0,
      showLeft: Boolean(frame.resultOverflowLeft),
      showRight: Boolean(frame.resultOverflowRight),
    };
  }
  const limit = Math.max(0, Math.ceil((box.width - 192) / 8)) * 8;
  const scrollX = Math.min(limit, frame.resultPan * 8);
  return { scrollX, showLeft: scrollX > 0, showRight: scrollX < limit };
}

/** Draws the input expression (MathI 2D or LineI 1D) at row `inputY`, scrolled to the cursor. */
export function paintInput(fb, frame, atlas, inputY) {
  const inputBox = buildInputBox(frame, atlas);
  const inputX = frame?.inputX ?? 0;
  const { scrollX, showLeft, showRight } = frame?.autoScroll
    ? autoViewport(inputBox)
    : {
        scrollX: frame?.inputScrollX ?? 0,
        showLeft: Boolean(frame?.inputOverflowLeft),
        showRight: Boolean(frame?.inputOverflowRight),
      };

  if (showLeft || showRight || scrollX > 0) {
    paintBoxWithOverflow(fb, inputBox, inputX, inputY, {
      scrollX,
      showLeftArrow: showLeft,
      showRightArrow: showRight,
      hollow: Boolean(frame?.showingResult),
      arrowY: frame?.inputArrowY ?? (frame?.autoScroll ? null : 2),
    });
  } else {
    inputBox.paint(fb, inputX, inputY);
  }
  return inputBox;
}

/** Mode name at the bottom right while the line is empty. */
function paintModeLabel(fb, frame, atlas) {
  const label = frame?.modeLabel ?? [];
  label.forEach((text, i) => {
    const y = 49 - (label.length - 1 - i) * 14;
    fb.drawText(192 - textCells(text).length * atlas.fonts.primary.cellWidth, y, text, atlas.fonts.primary);
  });
}

const LINE_HEIGHT = 14;
const LINE_ROWS = 4;
const LINE_CELLS = 17;

/** Cells on rows of 17, and where the next one goes. A full row moves the next character down. */
function wrapCells(cells) {
  const rows = [[]];
  const places = [];
  const next = () => {
    if (rows.at(-1).length === LINE_CELLS) rows.push([]);
    return { row: rows.length - 1, col: rows.at(-1).length };
  };
  for (const cell of cells) {
    places.push(next());
    if (cell === LINE_BREAK) {
      if (rows.at(-1).length > 0) rows.push([]);
    } else {
      rows.at(-1).push(cell);
    }
  }
  places.push(next());
  return { rows, places };
}

/**
 * LineI/LineO: text rows of 17 characters, then the results right below them, aligned to the right
 * edge (31-result-lineio-eng-left-123.png; manual, pp. 20, 65, 69).
 */
function renderLinearScreen(fb, { cells, cursor, overwrite, lineNearlyFull, results, transcript = [] }, atlas) {
  const font = atlas.fonts.primary;
  const above = transcript.flatMap((done) => [
    ...wrapCells(done.cells).rows.map((row) => ({ cells: row })),
    ...done.results,
  ]);
  const { rows, places } = wrapCells(cells);
  const lines = [...above, ...rows.map((row) => ({ cells: row })), ...results];
  const caret = cursor === null ? null : places[Math.min(cursor, cells.length)];
  const last = caret ? above.length + caret.row : lines.length - 1;
  const first = Math.max(0, last - LINE_ROWS + 1);
  lines.slice(first, first + LINE_ROWS).forEach((line, i) => {
    const y = i * LINE_HEIGHT;
    if (line.cells) {
      line.cells.forEach((cell, col) => fb.drawText(col * font.cellWidth, y, cell, font));
      return;
    }
    fb.drawText(0, y, line.label, font);
    const box = buildMathBox(resultToLine(line.value), atlas);
    box.paint(fb, 192 - box.width, y);
  });
  if (caret) {
    const x = caret.col * font.cellWidth;
    const y = (last - first) * LINE_HEIGHT;
    // `_` in overwrite mode (05-lineio-1div2-underscore-cursor.png), a bar otherwise (manual, p. 20)
    if (lineNearlyFull) drawBlockCursor(fb, x, y);
    else if (overwrite) fb.fillRect(x + 1, y + 10, 10, 3, 1);
    else fb.fillRect(x, y, 3, 13, 1);
  }
}

export function renderCalcScreen(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) {
    fb.setAnnunciators(frame.indicators);
  }
  if (frame?.linear && !frame.solvePrompt && !frame.calcPrompt && !frame.solveResult) {
    renderLinearScreen(fb, frame.linear, atlas);
    paintModeLabel(fb, frame, atlas);
    return;
  }

  const inputY = frame?.inputY ?? 0;
  const inputBox = paintInput(fb, frame, atlas, inputY);

  paintModeLabel(fb, frame, atlas);

  // 2. SOLVE / CALC inverted bottom prompt bar (e.g., `𝑥 =5` or `𝑥 =0`)
  if (frame?.solvePrompt || frame?.calcPrompt) {
    const { varName = "𝑥", value = "0", cursor, block } = frame.solvePrompt || frame.calcPrompt;
    fb.fillRect(0, BOTTOM_Y, 192, 14, 0);
    // 17-solve-initial-value-prompt.png, 25-calc-var-prompt-x.png
    paintField(fb, { label: `${varName} =`, value, cursor, block, highlighted: true }, BOTTOM_Y, atlas);
    return;
  }

  // 3. SOLVE result screen (`x=   1` at y=35, `L-R=   0` at y=49)
  if (frame?.solveResult) {
    const font = atlas.fonts.primary;
    const { varName = "𝑥", value = "0", residual = "0" } = frame.solveResult;
    [[`${varName}=`, value, 35], ["L-R=", residual, BOTTOM_Y]].forEach(([label, text, y]) => {
      const box = buildMathBox(resultToMath2d(String(text)), atlas);
      fb.fillRect(0, y, 192, 14, 0);
      fb.drawText(0, y, label, font, { transparentZero: true });
      box.paint(fb, 192 - box.width, y);
    });
    return;
  }

  // 4. Primary bottom-right result (1D or 2D MathO, right-aligned to x=192, bottom baseline at y=49 for 1D)
  if (frame?.showingResult) {
    const resBox = buildResultBox(frame, atlas);
    if (resBox) {
      const resRightX = frame?.resultRightX ?? 192;
      const resX = Math.max(0, resRightX - resBox.width);
      // Single-line 13px result sits at y=49 (bottom=61); taller 2D result aligns its bottom to y=61!
      const resY = frame?.resultY ?? (resBox.height <= 13 ? 49 : Math.max(0, 62 - resBox.height));
      const { scrollX, showLeft, showRight } = resultViewport(resBox, { resultPan: frame?.resultScroll, ...frame });
      if (showLeft || showRight || scrollX > 0) {
        paintBoxWithOverflow(fb, resBox, resX, resY, {
          scrollX,
          showLeftArrow: showLeft,
          showRightArrow: showRight,
          arrowY: resY + 2,
        });
      } else {
        // Tall input + tall result can exceed 63 rows: the result stays readable on top
        if (frame?.autoScroll && inputY + inputBox.height > resY) {
          fb.fillRect(resX - 2, resY - 1, resBox.width + 2, resBox.height + 2, 0);
        }
        resBox.paint(fb, resX, resY);
      }
    }
  }
}
