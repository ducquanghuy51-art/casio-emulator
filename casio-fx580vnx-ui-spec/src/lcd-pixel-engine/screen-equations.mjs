/**
 * Casio fx-580VN X Equation/Func & Inequality Screen Renderers (DES-005 / PLAN-005 M-LCD-4)
 *
 * Implements pixel-exact layouts for:
 *   - Simultaneous Equations Grid (2, 3, 4 unknowns) with exact curly brace `{`
 *   - Polynomial (deg 2-4) & Inequality (deg 2-4) Coefficient Editors
 *   - Equation / Extrema / Inequality Result Screens (1D, 2D MathO, complex, horizontal overflow ◀/▶)
 */

import { buildMathBox, paintBoxWithOverflow } from "./math2d-layout.mjs";
import { paintBottomLine } from "./screen-calc.mjs";
import { invertRect, paintSmallText, smallTextWidth } from "./small-text.mjs";

/**
 * Draws the exact Casio left curly brace `{` spanning `rows` equations (2, 3, or 4)
 * at x=2..7, y=2..(rows*12 - 1), center notch at y=rows*6.
 */
function drawSimulBrace(fb, rows) {
  const yTop = 2;
  const yBot = rows * 12 - 1;
  const yMid = rows * 6;
  for (let y = yTop; y <= yBot; y++) {
    if (y === yTop || y === yBot) {
      fb.fillRect(6, y, 2, 1, 1);
    } else if (y === yTop + 1 || y === yBot - 1) {
      fb.fillRect(5, y, 2, 1, 1);
    } else if (y === yMid) {
      fb.fillRect(2, y, 3, 1, 1);
    } else if (y === yMid - 1 || y === yMid + 1) {
      fb.fillRect(3, y, 3, 1, 1);
    } else {
      fb.fillRect(4, y, 2, 1, 1);
    }
  }
}

/**
 * Draws a 42x10 compact_6x9 coefficient cell (used by Simul, Poly, and Ineq editors), text right-aligned
 * to x+42. Highlighting also covers the place of the `sign` ({ x, text }) before the second and third column.
 */
function drawCoeffCell(fb, column, y, { x = 9 + column * 62, value = "0", sign } = {}, active, atlas) {
  const compact = atlas.fonts.compact;
  if (sign) fb.drawText(sign.x, y, sign.text, compact, { transparentZero: true });
  paintSmallText(fb, x + 43 - smallTextWidth(value, compact), y, value, compact);
  if (!active) return;
  const left = column > 0 ? x - 7 : x;
  invertRect(fb, left, y, x + 42 - left, 10);
}

/**
 * 1. Simultaneous Equations Grid (`24..28`, `31..35`)
 *    - Exact curly brace `{` on left (x=2..7)
 *    - Up to 4 rows at y = 2 + r*12 (rowPitch = 12)
 *    - Up to 3 visible columns per viewport at x = 9 + c*62 (cell width 42, suffix width 18..20)
 *      Each column entry: { value, suffix, suffixDx }
 */
export function renderSimulGridScreen(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) fb.setAnnunciators(frame.indicators);

  const compact = atlas.fonts.compact;
  const rows = frame?.rows || [];
  const numRows = rows.length || 2;
  const activeRow = frame?.activeRow ?? 0;
  const activeCol = frame?.activeCol ?? 0;

  if (frame?.showBrace !== false) {
    drawSimulBrace(fb, numRows);
  }

  for (let r = 0; r < numRows; r++) {
    const y = 2 + r * 12;
    const cols = rows[r] || [];
    for (let c = 0; c < cols.length; c++) {
      const cell = cols[c];
      const cx = 9 + c * 62;
      const isAct = r === activeRow && c === activeCol;
      drawCoeffCell(fb, c, y, cell, isAct, atlas);
      if (cell?.suffix) {
        const sx = cx + 43 + (cell.suffixOffset ?? 0);
        // Support custom per-character suffix parts or plain compact string
        if (Array.isArray(cell.suffix)) {
          for (const part of cell.suffix) {
            fb.drawText(part.x, y, part.text, compact, { transparentZero: true });
          }
        } else {
          fb.drawText(sx, y, cell.suffix, compact, { transparentZero: true });
        }
      }
    }
  }

  paintBottomLine(fb, frame, atlas);
}

/**
 * 2. Polynomial / Inequality Coefficient Editor (`37, 42, 52, 55, 57, 58, 61`)
 *    - Row 0 (y=0, x=1): compact_6x9 template formula (`ax²+bx+c`, `ax³+bx²+cx+d>0`, etc.)
 *    - Coeff rows at y=14 (row 0) and y=26 (row 1, rowPitch=12)
 *    - Cells on exact x = 9 + c*62 grid (42x10 active inverted rect)
 *    - Optional leading prefix (e.g. `+` at x=9 on row 2 of cubic/quartic) & trailing `> 0`
 */
export function renderPolyIneqEditorScreen(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) fb.setAnnunciators(frame.indicators);

  const compact = atlas.fonts.compact;
  if (frame?.template) {
    fb.drawText(1, 0, String(frame.template), compact, { transparentZero: true });
  }

  const coeffRows = frame?.coeffRows || [];
  const activeRow = frame?.activeRow ?? 0;
  const activeCol = frame?.activeCol ?? 0;

  for (let r = 0; r < coeffRows.length; r++) {
    const y = 14 + r * 12;
    const rowSpec = coeffRows[r];
    if (rowSpec?.prefix) {
      fb.drawText(rowSpec.prefixX ?? 10, y, rowSpec.prefix, compact, { transparentZero: true });
    }
    const cols = rowSpec?.cols || [];
    for (let c = 0; c < cols.length; c++) {
      const cell = cols[c];
      const cx = cell?.x ?? (9 + c * 62);
      const isAct = r === activeRow && c === activeCol;
      drawCoeffCell(fb, c, y, cell, isAct, atlas);
      if (cell?.suffix) {
        if (Array.isArray(cell.suffix)) {
          for (const part of cell.suffix) {
            fb.drawText(part.x, y, part.text, compact, { transparentZero: true });
          }
        } else {
          // Exact Casio Poly/Ineq suffix spacing: trailing '+' sits +1px right of the 2-char variable slot
          const sx = cx + 43 + (cell.suffixOffset ?? 0);
          const chars = Array.from(cell.suffix);
          if (chars.length === 3 && chars[2] === "+") {
            fb.drawText(sx, y, chars[0] + chars[1], compact, { transparentZero: true });
            fb.drawText(sx + 13, y, "+", compact, { transparentZero: true });
          } else {
            fb.drawText(sx, y, cell.suffix, compact, { transparentZero: true });
          }
        }
      }
    }
  }

  paintBottomLine(fb, frame, atlas);
}

/**
 * 3. Equation / Extrema / Inequality Result Screen (`29, 30, 38..41, 43..50, 53, 54, 56, 59, 62, 63`)
 *    - `headerLines`: array of `{ text, x=0, y }` in primary_11x13 (or string auto-spaced by rowPitch=14)
 *    - Bottom-right result: either `resultMath2d` AST or 1D `display` string, with optional
 *      `resultScrollX`, `resultOverflowLeft`, `resultOverflowRight` (`◀` / `▶`)
 */
export function renderEquationResultScreen(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) fb.setAnnunciators(frame.indicators);

  const font = atlas.fonts.primary;
  const headerLines = frame?.headerLines || [];
  const defaultPitch = frame?.headerPitch ?? 14;
  for (let i = 0; i < headerLines.length; i++) {
    const line = headerLines[i];
    if (typeof line === "string") {
      fb.drawText(0, i * defaultPitch, line, font, { transparentZero: true });
    } else if (line) {
      fb.drawText(line.x ?? 0, line.y ?? (i * defaultPitch), String(line.text ?? ""), font, { transparentZero: true });
    }
  }

  // Bottom result (1D or 2D MathO, with optional horizontal scroll arrows ◀/▶)
  const hasRes = frame?.resultMath2d || (frame?.display !== undefined && frame?.display !== null && frame?.display !== "");
  if (!hasRes) return;

  const resBox = frame?.resultMath2d
    ? buildMathBox(frame.resultMath2d, atlas)
    : buildMathBox(String(frame.display), atlas);

  // ▶ moves a wide result by 8 px until its end is on the screen (45-…-right.png, 63-…-right.png)
  const limit = Math.max(0, Math.ceil((resBox.width - 192) / 8)) * 8;
  const pan = frame?.resultPan === undefined ? null : Math.min(limit, frame.resultPan * 8);
  const showLeft = pan === null ? Boolean(frame?.resultOverflowLeft) : pan > 0;
  const showRight = pan === null ? Boolean(frame?.resultOverflowRight) : pan < limit;
  const scrollX = pan ?? frame?.resultScrollX ?? 0;

  const resY = frame?.resultY ?? (resBox.height <= 13 ? 49 : Math.max(0, 62 - resBox.height));
  if (showLeft || showRight || scrollX > 0) {
    const startX = frame?.resultX ?? 0;
    paintBoxWithOverflow(fb, resBox, startX, resY, {
      scrollX,
      showLeftArrow: showLeft,
      showRightArrow: showRight,
      arrowY: frame?.resultArrowY ?? (resY + 2),
    });
  } else {
    const resRightX = frame?.resultRightX ?? 192;
    const resX = frame?.resultX ?? Math.max(0, resRightX - resBox.width);
    resBox.paint(fb, resX, resY);
  }
}
