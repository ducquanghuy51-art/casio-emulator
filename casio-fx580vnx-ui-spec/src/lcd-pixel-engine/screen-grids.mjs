/**
 * Casio fx-580VN X Spreadsheet, Matrix, Vector, Statistics, Table, Ratio,
 * Distribution Form & Base-N Screen Renderers (DES-005 / PLAN-005 M-LCD-4)
 *
 * Pure zero-DOM deterministic rasterizers writing onto the 192x63 1-bit LcdFramebuffer.
 */

import { drawListScrollbar as drawScrollbar } from "./screen-list.mjs";

// Exact proportional 7-row Table column header bitmaps from 19-table-output-3col-grid.png (y=1..7)
const TABLE_HEADER_FX = [
  "..##....#.........#.",
  ".#.....#...........#",
  "###...#.....#..#....#",
  ".#....#....#.##.....#",
  ".#....#......#......#",
  ".#.....#....##.#...#",
  ".#......#..#..#...#.",
];

const TABLE_HEADER_GX = [
  ".........#.........#..",
  "........#...........#.",
  ".####..#.....#..#....#",
  "#...#..#....#.##.....#",
  ".####..#......#......#",
  "....#...#....##.#...#.",
  ".###.....#..#..#...#..",
];

function paintBitmapRows(fb, x0, y0, rows) {
  for (let dy = 0; dy < rows.length; dy++) {
    const r = rows[dy];
    for (let dx = 0; dx < r.length; dx++) {
      if (r[dx] === "#") fb.setPixel(x0 + dx, y0 + dy, 1);
    }
  }
}

/**
 * Draws the right-aligned primary_11x13 active cell preview at bottom-right (y=49).
 */
function paintBottomValuePreview(fb, value, atlas, { cursorVisible = false } = {}) {
  if (value === null || value === undefined || value === "") return;
  const font = atlas.fonts.primary;
  const text = String(value);
  const chars = Array.from(text);
  const x = Math.max(0, 192 - chars.length * font.cellWidth);
  fb.drawText(x, 49, text, font, { transparentZero: true });
  if (cursorVisible) {
    fb.fillRect(Math.min(189, x + chars.length * font.cellWidth), 49, 3, 13, 1);
  }
}

/**
 * Draws a 36x8 mini_6x7 cell box at (x, y) — right-aligned text, inverted black box if active.
 */
function paintMiniCell(fb, x, y, text, active, atlas) {
  const mini = atlas.fonts.mini;
  const str = String(text ?? "");
  const chars = Array.from(str);
  const textW = chars.length * mini.cellWidth;
  const tx = x + 36 - textW;
  if (active) {
    fb.fillRect(x, y, 36, 8, 1);
    if (str.length > 0) {
      fb.drawText(tx, y, str, mini, { invert: true, transparentZero: false });
    }
  } else if (str.length > 0) {
    fb.drawText(tx, y, str, mini, { transparentZero: true });
  }
}

/**
 * 1. Matrix / Vector Editor & Result (`MatA=`, `VctA=`, `VctAns=`)
 *    - Title in mini_6x7 at (1, 1)
 *    - Left bracket `[` at x=17..20, Right bracket `]` at x=18+cols*42..21+cols*42
 *    - 36x8 cells at x=22+c*42, y=10+r*10
 *    - Bottom-right active cell preview in primary_11x13 at y=49
 */
export function renderMatrixVectorScreen(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) fb.setAnnunciators(frame.indicators);

  const mini = atlas.fonts.mini;
  const title = frame?.title ?? "MatA=";
  fb.drawText(1, 1, title, mini, { transparentZero: true });

  const cells = frame?.cells || [["0"]];
  const rows = cells.length;
  const cols = cells[0]?.length || 1;
  const activeRow = frame?.activeRow ?? 0;
  const activeCol = frame?.activeCol ?? 0;

  // Brackets spanning y = 10 .. 10 + rows*10 - 3 (rows=2 -> 10..27, rows=3 -> 10..37)
  const yTop = 10;
  const yBot = 10 + rows * 10 - 3;
  const h = yBot - yTop + 1;
  // Left bracket `[` at x=17..20
  fb.fillRect(17, yTop, 4, 2, 1);
  fb.fillRect(17, yTop, 2, h, 1);
  fb.fillRect(17, yBot - 1, 4, 2, 1);
  // Right bracket `]` at x=18+cols*42 .. 21+cols*42
  const rx = 18 + cols * 42;
  fb.fillRect(rx, yTop, 4, 2, 1);
  fb.fillRect(rx + 2, yTop, 2, h, 1);
  fb.fillRect(rx, yBot - 1, 4, 2, 1);

  // Cells
  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      const cx = 22 + c * 42;
      const cy = 10 + r * 10;
      const isAct = r === activeRow && c === activeCol;
      paintMiniCell(fb, cx, cy, cells[r]?.[c] ?? "", isAct, atlas);
    }
  }

  const previewVal = frame?.activeValue !== undefined
    ? frame.activeValue
    : cells[activeRow]?.[activeCol];
  paintBottomValuePreview(fb, previewVal, atlas, { cursorVisible: Boolean(frame?.typingCursor) });
}

/**
 * 2. Data Table Grid (Statistics 1-Var / 2-Var table & Table 3-col output `x | f(x) | g(x)`)
 *    - Vertical dividers at x = 19, 61, 103, 145 (stride 42), y = 0..47
 *    - Row numbers (1..4) in mini_6x7 at x = 12, y = 10 + r*10
 *    - Column headers at y = 1
 *    - 36x8 cells at x = 22 + c*42, y = 10 + r*10
 *    - Bottom-right active value / typing preview at y = 49
 */
export function renderDataTableScreen(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) fb.setAnnunciators(frame.indicators);

  const mini = atlas.fonts.mini;
  const headers = frame?.headers || ["x"];
  const cols = headers.length;
  const rows = frame?.rows || [];
  const startRowNum = frame?.startRowNum ?? 1;
  const activeRow = frame?.activeRow ?? 0;
  const activeCol = frame?.activeCol ?? 0;

  // Vertical column dividers spanning y = 0..47
  for (let c = 0; c <= cols; c++) {
    fb.drawVLine(19 + c * 42, 0, 48, 1);
  }

  // Column headers at y = 1
  for (let c = 0; c < cols; c++) {
    const hdr = String(headers[c] || "");
    const colLeft = 19 + c * 42;
    if (hdr === "f(𝑥)") {
      paintBitmapRows(fb, colLeft + 11, 1, TABLE_HEADER_FX);
    } else if (hdr === "g(𝑥)") {
      paintBitmapRows(fb, colLeft + 11, 1, TABLE_HEADER_GX);
    } else if (hdr === "𝑥") {
      fb.drawText(colLeft + 19, 1, "𝑥", mini, { transparentZero: true });
    } else if (hdr === "x") {
      fb.drawText(colLeft + 18, 1, "x", mini, { transparentZero: true });
    } else {
      const w = Array.from(hdr).length * mini.cellWidth;
      fb.drawText(colLeft + Math.floor((42 - w) / 2), 1, hdr, mini, { transparentZero: true });
    }
  }

  // Row index gutter + cell values (4 visible rows at y=10, 20, 30, 40)
  const visibleRows = Math.min(4, Math.max(4, rows.length));
  for (let r = 0; r < visibleRows; r++) {
    const cy = 10 + r * 10;
    const rowIdxStr = String(startRowNum + r);
    const idxChars = Array.from(rowIdxStr);
    fb.drawText(18 - idxChars.length * mini.cellWidth, cy, rowIdxStr, mini, { transparentZero: true });

    const rowData = rows[r] || [];
    for (let c = 0; c < cols; c++) {
      const cx = 22 + c * 42;
      const isAct = r === activeRow && c === activeCol;
      paintMiniCell(fb, cx, cy, rowData[c] ?? "", isAct, atlas);
    }
  }

  if (frame?.typingText !== undefined && frame?.typingText !== null) {
    const primary = atlas.fonts.primary;
    const t = String(frame.typingText);
    fb.drawText(0, 49, t, primary, { transparentZero: true });
    if (frame?.typingCursor) {
      fb.fillRect(Array.from(t).length * primary.cellWidth, 49, 3, 13, 1);
    }
  } else {
    const previewVal = frame?.activeValue !== undefined
      ? frame.activeValue
      : rows[activeRow]?.[activeCol];
    paintBottomValuePreview(fb, previewVal, atlas);
  }
}

/**
 * 3. Statistics 1-Var / 2-Var / Regression Results (`13-stat-1var-calc-results-p1.png`)
 *    - 6 rows in compact_6x9 (rowPitch=10, y=0, 10, 20, 30, 40, 50)
 *    - Label at x=37, `=value` at x=79
 *    - Right-edge scrollbar (pageIndex / totalPages)
 */
export function renderStatCalcResultsScreen(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) fb.setAnnunciators(frame.indicators);

  const compact = atlas.fonts.compact;
  const rows = frame?.rows || [];
  const labelX = frame?.labelX ?? 37;
  const eqX = frame?.eqX ?? 79;

  for (let i = 0; i < Math.min(6, rows.length); i++) {
    const y = i * 10;
    const item = rows[i];
    if (!item) continue;
    fb.drawText(labelX, y, String(item.label || ""), compact, { transparentZero: true });
    fb.drawText(eqX, y, `=${item.value ?? ""}`, compact, { transparentZero: true });
  }

  if ((frame?.totalPages ?? 1) > 1) {
    drawScrollbar(fb, frame.pageIndex ?? 0, frame.totalPages);
  }
}

/**
 * 4. Parameter Form Dialog (`Table Range`, `Normal PD`, `Normal CD`, `Binomial PD`, etc.)
 *    - 4 rows in primary_11x13 (rowPitch=16: y=0, 16, 32, 48)
 *    - Row 0: title (`Table Range`, `Normal PD`)
 *    - Rows 1..3: ` label :value` with full-width 192x14 inverted black bar on active row
 */
export function renderParamFormScreen(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) fb.setAnnunciators(frame.indicators);

  const font = atlas.fonts.primary;
  if (frame?.title) {
    fb.drawText(0, 0, String(frame.title), font, { transparentZero: true });
  }

  const fields = frame?.fields || [];
  const activeIndex = frame?.activeIndex ?? 0;
  for (let i = 0; i < Math.min(3, fields.length); i++) {
    const y = (i + 1) * 16;
    const text = String(fields[i] ?? "");
    const isAct = i === activeIndex;
    if (isAct) {
      fb.fillRect(0, y, 192, 14, 1);
      fb.drawText(0, y, text, font, { invert: true, transparentZero: false });
    } else {
      fb.drawText(0, y, text, font, { transparentZero: true });
    }
  }
}

/**
 * 5. Ratio Editor (`A:B=X:D` or `A:B=C:X`)
 *    - Compact 6x9 inline cells at y=20..30:
 *        cell 0: x=9..44 (36px), `∶` at 45..50
 *        cell 1: x=51..86 (36px), `=` at 93..98
 *        right pair: `X∶` at 135..146 + cell 2 at 147..182 (for A:B=X:D)
 *                 or cell 2 at 105..140 + `∶X` at 141..152 (for A:B=C:X)
 *    - Inactive cell: 1px underline at y=30 (width 36)
 *    - Active cell: 36x11 inverted black rect (y=20..30) with inverted right-aligned compact_6x9 text
 *    - Bottom-right active value preview in primary_11x13 at y=49
 */
export function renderRatioEditorScreen(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) fb.setAnnunciators(frame.indicators);

  const compact = atlas.fonts.compact;
  const cells = frame?.cells || ["0", "0", "0"];
  const activeIndex = frame?.activeIndex ?? 0;
  const variant = frame?.variant || "A:B=X:D";

  function drawRatioCell(x, text, active) {
    const str = String(text ?? "0");
    const chars = Array.from(str);
    const tx = x + 37 - chars.length * compact.cellWidth;
    if (active) {
      fb.fillRect(x, 20, 36, 11, 1);
      fb.drawText(tx, 20, str, compact, { invert: true, transparentZero: false });
      fb.fillRect(x + 36, 20, 1, 9, 0);
    } else {
      fb.drawText(tx, 20, str, compact, { transparentZero: true });
      fb.drawHLine(x, 30, 36, 1);
    }
  }

  drawRatioCell(9, cells[0], activeIndex === 0);
  fb.drawText(45, 20, "∶", compact, { transparentZero: true });
  drawRatioCell(51, cells[1], activeIndex === 1);
  fb.drawText(94, 20, "=", compact, { transparentZero: true });

  if (variant === "A:B=C:X") {
    drawRatioCell(105, cells[2], activeIndex === 2);
    fb.drawText(141, 20, "∶X", compact, { transparentZero: true });
  } else {
    fb.drawText(135, 20, "X∶", compact, { transparentZero: true });
    drawRatioCell(147, cells[2], activeIndex === 2);
  }

  const previewVal = frame?.activeValue !== undefined ? frame.activeValue : cells[activeIndex];
  paintBottomValuePreview(fb, previewVal, atlas);
}

/**
 * 6. Base-N Screen (`[Dec]`, `[Hex]`, `[Bin]`, `[Oct]`)
 *    - Row 0 (y=0): base header `[Dec]` / `[Hex]` / `[Bin]` / `[Oct]`
 *    - Row 1 (y=14): input line
 *    - Row 2 (y=28): right-aligned result in primary_11x13 (bold Hex 𝐅 for F, or 2-row 32-bit binary nibbles at y=28 & y=42)
 */
export function renderBaseNScreen(fb, frame, atlas) {
  fb.clear();
  if (Array.isArray(frame?.indicators)) fb.setAnnunciators(frame.indicators);

  const font = atlas.fonts.primary;
  const baseTag = frame?.baseTag || "[Dec]";
  fb.drawText(0, 0, baseTag, font, { transparentZero: true });

  const input = String(frame?.inputLine ?? "");
  if (input) {
    fb.drawText(0, 14, input, font, { transparentZero: true });
  }
  if (frame?.cursorVisible) {
    fb.fillRect(Array.from(input).length * font.cellWidth, 14, 3, 13, 1);
  }

  if (Array.isArray(frame?.binRows)) {
    // Exact 32-bit binary 2-row layout from 81-basen-result-bin-32bit.png:
    // 4 nibbles of 4 primary_11x13 digits per row (44px each) separated by 4px gaps starting at x=4
    const ys = [28, 42];
    for (let r = 0; r < Math.min(2, frame.binRows.length); r++) {
      const nibbles = frame.binRows[r];
      for (let n = 0; n < Math.min(4, nibbles.length); n++) {
        const nx = 4 + n * 48;
        fb.drawText(nx, ys[r], nibbles[n], font, { transparentZero: true });
      }
    }
    return;
  }

  const display = frame?.display;
  if (display !== undefined && display !== null && display !== "") {
    const str = String(display);
    const x = Math.max(0, 192 - Array.from(str).length * font.cellWidth);
    fb.drawText(x, 28, str, font, { transparentZero: true });
  }
}
