/**
 * Hardware-Exact Casio fx-580VN X LCD Framebuffer (DES-005 §3.1)
 *
 * Logical dimensions: 194 x 73 (exact 3x scale = 582 x 219 px)
 *   - Top Hardware Annunciator Strip: y = 0..8 logical (y = 0..26 px @ 3x) — 17 etched electrodes
 *   - Dot-Matrix Area: 192 x 63 strictly 1-bit at x = 1..192, y = 9..71 logical (x = 3..578, y = 27..215 @ 3x)
 *   - Outer Margins: 1 logical px on left (x=0), right (x=193), and bottom (y=72)
 */

import { blendInkRgb, resolveTheme } from "./themes.mjs";

export const LCD_LOGICAL_WIDTH = 194;
export const LCD_LOGICAL_HEIGHT = 73;
export const DOT_WIDTH = 192;
export const DOT_HEIGHT = 63;
export const DOT_OFFSET_X = 1;
export const DOT_OFFSET_Y = 9;
export const HARDWARE_SCALE = 3;
export const IMAGE_WIDTH_3X = LCD_LOGICAL_WIDTH * HARDWARE_SCALE; // 582
export const IMAGE_HEIGHT_3X = LCD_LOGICAL_HEIGHT * HARDWARE_SCALE; // 219

/** Splits text into character cells: `x̄` and `⁻¹` take one cell each. */
export function textCells(text) {
  return String(text ?? "").match(/⁻¹|\P{M}\p{M}*/gu) ?? [];
}

export class LcdFramebuffer {
  constructor() {
    this.dotMatrix = new Uint8Array(DOT_WIDTH * DOT_HEIGHT);
    this.activeAnnunciators = new Set();
  }

  clear() {
    this.dotMatrix.fill(0);
    this.activeAnnunciators.clear();
  }

  clearDotMatrix() {
    this.dotMatrix.fill(0);
  }

  setAnnunciator(id, on = true) {
    if (on) this.activeAnnunciators.add(id);
    else this.activeAnnunciators.delete(id);
  }

  setAnnunciators(ids = []) {
    this.activeAnnunciators.clear();
    for (const id of ids) {
      if (id) this.activeAnnunciators.add(id);
    }
  }

  setPixel(x, y, value = 1) {
    if (x < 0 || x >= DOT_WIDTH || y < 0 || y >= DOT_HEIGHT) return;
    this.dotMatrix[y * DOT_WIDTH + x] = value ? 1 : 0;
  }

  getPixel(x, y) {
    if (x < 0 || x >= DOT_WIDTH || y < 0 || y >= DOT_HEIGHT) return 0;
    return this.dotMatrix[y * DOT_WIDTH + x];
  }

  fillRect(x, y, w, h, value = 1) {
    const x0 = Math.max(0, Math.floor(x));
    const y0 = Math.max(0, Math.floor(y));
    const x1 = Math.min(DOT_WIDTH, Math.floor(x + w));
    const y1 = Math.min(DOT_HEIGHT, Math.floor(y + h));
    const v = value ? 1 : 0;
    for (let py = y0; py < y1; py++) {
      const row = py * DOT_WIDTH;
      for (let px = x0; px < x1; px++) {
        this.dotMatrix[row + px] = v;
      }
    }
  }

  invertRect(x, y, w, h) {
    const x0 = Math.max(0, Math.floor(x));
    const y0 = Math.max(0, Math.floor(y));
    const x1 = Math.min(DOT_WIDTH, Math.floor(x + w));
    const y1 = Math.min(DOT_HEIGHT, Math.floor(y + h));
    for (let py = y0; py < y1; py++) {
      const row = py * DOT_WIDTH;
      for (let px = x0; px < x1; px++) {
        this.dotMatrix[row + px] ^= 1;
      }
    }
  }

  drawHLine(x, y, len, value = 1) {
    this.fillRect(x, y, len, 1, value);
  }

  drawVLine(x, y, len, value = 1) {
    this.fillRect(x, y, 1, len, value);
  }

  blit1Bit(dstX, dstY, width, height, bits, { invert = false, transparentZero = false } = {}) {
    for (let sy = 0; sy < height; sy++) {
      const dy = dstY + sy;
      if (dy < 0 || dy >= DOT_HEIGHT) continue;
      const srcRow = sy * width;
      const dstRow = dy * DOT_WIDTH;
      for (let sx = 0; sx < width; sx++) {
        const dx = dstX + sx;
        if (dx < 0 || dx >= DOT_WIDTH) continue;
        const bit = bits[srcRow + sx] ? 1 : 0;
        if (transparentZero && !bit && !invert) continue;
        this.dotMatrix[dstRow + dx] = invert ? (bit ^ 1) : bit;
      }
    }
  }

  drawText(x, y, text, font, { invert = false, transparentZero = true } = {}) {
    let cursorX = x;
    for (const ch of textCells(text)) {
      const glyph = font.glyphs.get(ch);
      if (glyph) {
        this.blit1Bit(cursorX, y, glyph.width, glyph.height, glyph.bits, { invert, transparentZero });
      } else if (invert) {
        this.fillRect(cursorX, y, font.cellWidth, font.cellHeight, 1);
      }
      cursorX += font.cellWidth;
    }
    return cursorX - x;
  }

  /**
   * Composites the full 582x219 (3x) RGBA frame combining:
   *   1. Theme background fill
   *   2. Top-bar 17 hardware etched electrodes (antialiased 3x alpha masks)
   *   3. 192x63 1-bit dot-matrix scaled cleanly by 3x at (3, 27)
   *
   * Set `exactMode: true` (default for pure-bw themes) to disable decorative ghost segments / STN pixel gaps.
   */
  compositeRgba3x(atlas, themeOrId = "light-pure-bw", options = {}) {
    const theme = resolveTheme(themeOrId);
    const exactMode = options.exactMode ?? (theme.ghostOpacity === 0 && theme.pixelGapAlpha === 0);
    const rgba = options.targetBuffer || new Uint8ClampedArray(IMAGE_WIDTH_3X * IMAGE_HEIGHT_3X * 4);

    // 1. Fill full 582x219 background
    const [bgR, bgG, bgB] = theme.bg;
    for (let i = 0; i < rgba.length; i += 4) {
      rgba[i] = bgR;
      rgba[i + 1] = bgG;
      rgba[i + 2] = bgB;
      rgba[i + 3] = 255;
    }

    // 2. Render 17 hardware top-bar annunciator electrodes (active = 100%, inactive = optional ghost)
    const ghostScale = exactMode ? 0 : (options.ghostOpacity ?? theme.ghostOpacity ?? 0);
    for (const [id, ann] of atlas.annunciators.entries()) {
      const isOn = this.activeAnnunciators.has(id);
      if (!isOn && ghostScale <= 0) continue;
      for (let dy = 0; dy < ann.height; dy++) {
        const py = ann.y0 + dy;
        const srcRow = dy * ann.width;
        const dstRow = py * IMAGE_WIDTH_3X;
        for (let dx = 0; dx < ann.width; dx++) {
          const rawAlpha = ann.alpha[srcRow + dx];
          if (rawAlpha === 0) continue;
          const effAlpha = isOn ? rawAlpha : Math.round(rawAlpha * ghostScale);
          if (effAlpha <= 0) continue;
          const offset = (dstRow + ann.x0 + dx) * 4;
          blendInkRgb(theme, effAlpha, rgba, offset);
        }
      }
    }

    // 3. Render 192x63 1-bit dot-matrix at exact (x=3..578, y=27..215)
    const [inkR, inkG, inkB] = theme.ink;
    const baseImgX = DOT_OFFSET_X * HARDWARE_SCALE; // 3
    const baseImgY = DOT_OFFSET_Y * HARDWARE_SCALE; // 27
    const showGap = !exactMode && (options.pixelGapAlpha ?? theme.pixelGapAlpha ?? 0) > 0;

    for (let my = 0; my < DOT_HEIGHT; my++) {
      const dmRow = my * DOT_WIDTH;
      const py0 = baseImgY + my * 3;
      for (let mx = 0; mx < DOT_WIDTH; mx++) {
        if (!this.dotMatrix[dmRow + mx]) continue;
        const px0 = baseImgX + mx * 3;
        for (let sy = 0; sy < 3; sy++) {
          const dstRow = (py0 + sy) * IMAGE_WIDTH_3X;
          for (let sx = 0; sx < 3; sx++) {
            const off = (dstRow + px0 + sx) * 4;
            if (showGap && (sx === 2 || sy === 2)) {
              blendInkRgb(theme, 232, rgba, off);
            } else {
              rgba[off] = inkR;
              rgba[off + 1] = inkG;
              rgba[off + 2] = inkB;
              rgba[off + 3] = 255;
            }
          }
        }
      }
    }

    return rgba;
  }
}
