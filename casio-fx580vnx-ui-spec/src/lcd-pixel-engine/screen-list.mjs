/**
 * Casio fx-580VN X ListMenu Screen Renderer (DES-005 / PLAN-005 M-LCD-2)
 *
 * Covers:
 *   - SETUP pages (4 pages, 14 submenus, inline prompts Fix/Sci/Norm)
 *   - OPTN menus across modes (1-col 4-row, 2-col 6-item, 2/3-page scrollbars)
 *   - Mode Entry lists (Matrix, Vector, Statistics 2-page, Distribution 2-page,
 *     Equation/Func, Inequality, Ratio)
 *   - SHIFT+RESET menu, SHIFT+CONST (2-page + 3-col compact), SHIFT+CONV (3-page + 2-col compact)
 */

const SCROLLBAR_RANGES = Object.freeze({
  2: [
    [0, 30],
    [31, 62],
  ],
  3: [
    [0, 20],
    [21, 41],
    [42, 62],
  ],
  4: [
    [0, 14],
    [15, 30],
    [31, 46],
    [47, 62],
  ],
});

/**
 * Draws the exact Casio fx-580VN X 4px-wide rounded-cap right scrollbar at x = 188..191.
 * Top and bottom rows light [189, 190]; interior rows light [188, 189, 190, 191].
 */
export function drawListScrollbar(fb, pageIndex = 0, totalPages = 1) {
  if (!Number.isInteger(totalPages) || totalPages <= 1) return;
  let y0;
  let y1;
  const preset = SCROLLBAR_RANGES[totalPages];
  if (preset && preset[pageIndex]) {
    [y0, y1] = preset[pageIndex];
  } else {
    const segH = Math.max(6, Math.floor(63 / totalPages));
    y0 = Math.min(63 - segH, pageIndex * segH);
    y1 = pageIndex === totalPages - 1 ? 62 : y0 + segH - 1;
  }

  for (let y = y0; y <= y1; y++) {
    if (y === y0 || y === y1) {
      fb.setPixel(189, y, 1);
      fb.setPixel(190, y, 1);
    } else {
      fb.setPixel(188, y, 1);
      fb.setPixel(189, y, 1);
      fb.setPixel(190, y, 1);
      fb.setPixel(191, y, 1);
    }
  }
}

/**
 * Renders a ListMenu / SetupMenu DisplayFrame onto the 192x63 dot-matrix.
 *
 * Supported frame fields:
 *   - indicators: string[]
 *   - canGoBack: boolean (activates IND_SCROLL_LEFT)
 *   - pageIndex: number (0-based)
 *   - totalPages: number (1..4)
 *   - font: "primary" (default, 11x13, pitch 16) | "compact" (6x9, pitch 10 or 12)
 *   - rowPitch: number (optional override)
 *   - rows: Array<string | { text: string, x?: number } | { left?: string, right?: string, leftX?: number, rightX?: number } | Array<{ text: string, x: number }>>
 *   - items: string[] (fallback alias for rows, auto-prefixed if needed)
 *   - inlinePrompt: string (rendered on row 3, y=48)
 */
export function renderListMenu(fb, frame, atlas) {
  fb.clear();

  if (Array.isArray(frame?.indicators)) {
    fb.setAnnunciators(frame.indicators);
  }
  if (frame?.canGoBack) {
    fb.setAnnunciator("IND_SCROLL_LEFT", true);
  }

  const isCompact = frame?.font === "compact";
  const font = isCompact ? atlas.fonts.compact : atlas.fonts.primary;
  const rowPitch = frame?.rowPitch ?? (isCompact ? 10 : 16);
  const defaultRightX = frame?.rightColX ?? (isCompact ? 97 : 99);
  const defaultLeftX = isCompact ? 1 : 0;

  const rows = Array.isArray(frame?.rows)
    ? frame.rows
    : Array.isArray(frame?.items)
      ? frame.items
      : [];

  for (let r = 0; r < rows.length; r++) {
    const entry = rows[r];
    if (entry === null || entry === undefined || entry === "") continue;
    const y = r * rowPitch;

    if (typeof entry === "string") {
      fb.drawText(defaultLeftX, y, entry, font, { transparentZero: true });
    } else if (Array.isArray(entry)) {
      for (const seg of entry) {
        if (seg && seg.text) {
          fb.drawText(seg.x ?? defaultLeftX, seg.y ?? y, seg.text, font, { transparentZero: true });
        }
      }
    } else if (typeof entry === "object") {
      if (entry.text !== undefined) {
        fb.drawText(entry.x ?? defaultLeftX, entry.y ?? y, entry.text, font, { transparentZero: true });
      } else {
        if (entry.left) {
          fb.drawText(entry.leftX ?? defaultLeftX, entry.y ?? y, entry.left, font, { transparentZero: true });
        }
        if (entry.right) {
          fb.drawText(entry.rightX ?? defaultRightX, entry.y ?? y, entry.right, font, { transparentZero: true });
        }
      }
    }
  }

  if (frame?.inlinePrompt) {
    fb.drawText(0, 48, frame.inlinePrompt, atlas.fonts.primary, { transparentZero: true });
  }

  if (frame?.totalPages > 1) {
    drawListScrollbar(fb, frame.pageIndex ?? 0, frame.totalPages);
  }
}
