/**
 * Casio fx-580VN X MainMenu Screen Renderer (DES-005 / PLAN-005 M-LCD-1)
 *
 * Exact hardware layout verified against menu/01..12:
 *   - Page 0 (modes 1..8): IND_SCROLL_DOWN (▼) active on top bar; tiles [1,2,3,4 / 5,6,7,8]
 *   - Page 1 (modes 9..C): IND_SCROLL_UP (▲) active on top bar; tiles [5,6,7,8 / 9,A,B,C]
 *   - Tile grid: 4 columns x 2 rows of 48x24 px starting at (0, 0) in 192x63 dot-matrix
 *   - Footer label: `${code}:${labelEn}` rendered in primary_11x13 at (0, 50)
 */

const MODE_ORDER = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C"];
const PAGE_1_CODES = new Set(["9", "A", "B", "C"]);

export function resolveMenuCode(frame) {
  if (frame?.modeCode && MODE_ORDER.includes(String(frame.modeCode).toUpperCase())) {
    return String(frame.modeCode).toUpperCase();
  }
  if (Number.isInteger(frame?.selectedIndex) && frame.selectedIndex >= 0 && frame.selectedIndex < MODE_ORDER.length) {
    return MODE_ORDER[frame.selectedIndex];
  }
  return "1";
}

export function renderMainMenu(fb, frame, atlas) {
  fb.clear();

  // Preserve any active non-scroll status indicators passed by engine, then enforce exact menu scroll arrow
  if (Array.isArray(frame?.indicators)) {
    for (const id of frame.indicators) {
      if (id !== "IND_SCROLL_UP" && id !== "IND_SCROLL_DOWN") {
        fb.setAnnunciator(id, true);
      }
    }
  }

  const activeCode = resolveMenuCode(frame);
  const pageIdx = PAGE_1_CODES.has(activeCode) ? 1 : 0;
  fb.setAnnunciator(pageIdx === 0 ? "IND_SCROLL_DOWN" : "IND_SCROLL_UP", true);

  const pageCodes = atlas.menu.pages[pageIdx];
  for (let idx = 0; idx < pageCodes.length; idx++) {
    const code = pageCodes[idx];
    const tile = atlas.menu.tiles.get(code);
    if (!tile) continue;
    const col = idx % 4;
    const row = Math.floor(idx / 4);
    const x = col * atlas.menu.tileWidth;
    const y = row * atlas.menu.tileHeight;
    const bits = code === activeCode ? tile.selected : tile.normal;
    fb.blit1Bit(x, y, tile.width, tile.height, bits, { transparentZero: false });
  }

  const activeTile = atlas.menu.tiles.get(activeCode);
  if (activeTile) {
    const footerText = `${activeTile.code}:${activeTile.labelEn}`;
    fb.drawText(0, atlas.menu.footerY, footerText, atlas.fonts.primary, { transparentZero: true });
  }
}
