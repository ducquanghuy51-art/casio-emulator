/**
 * Casio fx-580VN X 2D Natural-V.P.A.M. Box Tree Layout & Raster Engine (DES-005 / PLAN-005 M-LCD-3)
 *
 * Pure zero-DOM deterministic layout engine measuring and painting 2D mathematical
 * expressions directly onto the 192x63 1-bit LcdFramebuffer with exact Casio pixel metrics:
 *   - Primary text: 11x13 px, mathAxis = 6
 *   - Superscripts (PowSubBox): compact_6x9 (6x9 px), lifted 4 px above base top
 *   - Fractions (FracBox): 1 px gap above bar, 1 px bar, 2 px gap below bar; mathAxis = barY
 *   - Radicals (SqrtBox): auto-stretching diagonal hook + continuous horizontal top vinculum
 *   - Placeholders (□): 10x13 hollow box (or active 3x13 insert bar on left edge)
 *   - Cursors: MathI insert (3x13 bar), MathI overwrite (8x8 right triangle ▸), LineI underscore (10x3 _)
 *   - Horizontal viewport clipping with exact dot-matrix overflow arrows ◀ ([2,2..9,9]) & ▶ ([183,2..190,9])
 */

const COMPACT_TIMES10_ROWS = [
  "#....#..............",
  "##..##....##...###..",
  ".####.....##..##.##.",
  "..##......##..##.##.",
  ".####.....##..##.##.",
  "##..##....##..##.##.",
  "#....#....##...###..",
];

// Dedicated 8x7 scientific exponent font (y=49..55 in 07-result-scientific-2pow50.png)
const SCI_EXP_GLYPHS = {
  "0": [".#####..", "##...##.", "##...##.", "##...##.", "##...##.", "##...##.", ".#####.."],
  "1": ["..##....", ".###....", "..##....", "..##....", "..##....", "..##....", ".####..."],
  "2": [".#####..", "##...##.", ".....##.", "..####..", ".##.....", "##......", "#######."],
  "3": [".#####..", "##...##.", ".....##.", "..####..", ".....##.", "##...##.", ".#####.."],
  "4": ["....##..", "...###..", "..####..", ".##.##..", "#######.", "....##..", "....##.."],
  "5": ["#######.", "#.......", "######..", "##...##.", ".....##.", "##...##.", ".#####.."],
  "6": [".#####..", "##......", "######..", "##...##.", "##...##.", "##...##.", ".#####.."],
  "7": ["#######.", ".....##.", "....##..", "...##...", "..##....", "..##....", "..##...."],
  "8": [".#####..", "##...##.", "##...##.", ".#####..", "##...##.", "##...##.", ".#####.."],
  "9": [".#####..", "##...##.", "##...##.", ".######.", ".....##.", "##...##.", ".#####.."],
  "-": ["........", "........", "........", "######..", "........", "........", "........"],
};

// 8x8 dot-matrix horizontal overflow arrows (◀ and ▶) & MathI overwrite cursor (▸)
export function drawDotArrowLeft(fb, x0, y0) {
  const widths = [2, 4, 6, 8, 8, 6, 4, 2];
  for (let dy = 0; dy < 8; dy++) {
    const w = widths[dy];
    const startX = x0 + (8 - w);
    fb.fillRect(startX, y0 + dy, w, 1, 1);
  }
}

export function drawDotArrowRight(fb, x0, y0) {
  const widths = [2, 4, 6, 8, 8, 6, 4, 2];
  for (let dy = 0; dy < 8; dy++) {
    const w = widths[dy];
    fb.fillRect(x0, y0 + dy, w, 1, 1);
  }
}

export function drawPlaceholderBox(fb, x, y, { activeCursor = false, compact = false } = {}) {
  if (activeCursor) fb.markCursor?.(x);
  if (compact) {
    // Exact 5x9 compact superscript placeholder box from 07-primary-power-2d.png
    if (activeCursor) {
      fb.fillRect(x, y, 2, 9, 1);
      fb.drawHLine(x, y, 5, 1);
      fb.drawHLine(x, y + 8, 5, 1);
      fb.drawVLine(x + 4, y, 9, 1);
    } else {
      fb.drawHLine(x, y, 5, 1);
      fb.drawHLine(x, y + 8, 5, 1);
      fb.drawVLine(x, y, 9, 1);
      fb.drawVLine(x + 4, y, 9, 1);
    }
    return;
  }
  if (activeCursor) {
    // Exact 11x13 active placeholder from 04-primary-fraction-2d.png:
    // left 3x13 solid bar + top/bottom/right 1px frame spanning width 11
    fb.fillRect(x, y, 3, 13, 1);
    fb.drawHLine(x, y, 11, 1);
    fb.drawHLine(x, y + 12, 11, 1);
    fb.drawVLine(x + 10, y, 13, 1);
  } else {
    // Exact 10x13 hollow placeholder box inside 11x13 cell
    fb.drawHLine(x + 1, y, 10, 1);
    fb.drawHLine(x + 1, y + 12, 10, 1);
    fb.drawVLine(x + 1, y, 13, 1);
    fb.drawVLine(x + 10, y, 13, 1);
  }
}

/**
 * Draws an exact Casio fx-580VN X auto-stretching radical hook + top vinculum.
 * Verified pixel-for-pixel against 05-primary-sqrt-2d.png (h=16),
 * 08-result-2d-nested-sqrt-frac.png (h=33 & h=16), and 09-result-2d-sqrt-plus-frac.png (h=16).
 */
function paintRadical(fb, x, y, innerW, innerH) {
  const totalH = innerH + 3; // 1 px top vinculum at y, 2 blank rows, inner starts at y + 3
  const hx = x + 3;
  // Continuous top horizontal vinculum from x + 8 across (innerW + 4) px (ends at x + 10 + innerW + 1)
  fb.drawHLine(x + 8, y, innerW + 4, 1);

  // Upward right-leaning stem from (hx+3, y+totalH-1) up to (hx+5, y)
  // Exact hardware step transitions:
  //   h=16: dy=0..3 -> +5, dy=4..10 -> +4, dy=11..15 -> +3
  //   h=33: dy=0..7 -> +5, dy=8..23 -> +4, dy=24..32 -> +3
  const topBand = Math.floor(totalH / 4);
  const botStart = totalH === 16 ? 11 : Math.floor((totalH * 3) / 4);
  for (let dy = 0; dy < totalH; dy++) {
    const sx = dy < topBand ? hx + 5 : dy < botStart ? hx + 4 : hx + 3;
    fb.setPixel(sx, y + dy, 1);
  }

  // Exact bottom 9-row check-hook ornament relative to bottom of radical (y + totalH - 9 .. y + totalH - 1)
  const b = y + totalH - 9;
  fb.setPixel(hx + 1, b + 0, 1);
  fb.setPixel(hx + 0, b + 1, 1);
  fb.setPixel(hx + 1, b + 1, 1);
  fb.setPixel(hx + 0, b + 2, 1);
  fb.setPixel(hx + 2, b + 2, 1);
  fb.setPixel(hx + 2, b + 3, 1);
  fb.setPixel(hx + 2, b + 4, 1);
  fb.setPixel(hx + 2, b + 5, 1);
}

/** Parenthesis stretched to enclose 2D content taller than one text line. */
function paintTallParen(fb, x, y, height, isOpen) {
  const px = (col) => (isOpen ? x + 3 + col : x + 7 - col);
  const curve = [4, 3, 2, 1, 1];
  for (let dy = 0; dy < height; dy++) {
    const fromEdge = Math.min(dy, height - 1 - dy);
    const col = curve[fromEdge] ?? 0;
    fb.setPixel(px(col), y + dy, 1);
    fb.setPixel(px(col + 1), y + dy, 1);
  }
}

/**
 * X position of the cursor inside a box painted at x = 0, or null when it holds no cursor.
 */
export function findCursorX(box) {
  let cursorX = null;
  const noop = () => {};
  box.paint({
    markCursor(x) { cursorX = x; },
    setPixel: noop, fillRect: noop, drawHLine: noop, drawVLine: noop, blit1Bit: noop, drawText: noop,
  }, 0, 0);
  return cursorX;
}

/**
 * Builds a measurable & paintable 2D Box from a structured Math2D AST node.
 */
export function buildMathBox(node, atlas) {
  if (node === null || node === undefined) {
    return { width: 0, height: 13, axis: 6, paint() {} };
  }

  if (typeof node === "string") {
    const chars = Array.from(node);
    const font = atlas.fonts.primary;
    const width = chars.length * font.cellWidth;
    return {
      width,
      height: font.cellHeight,
      axis: 6,
      paint(fb, x, y) {
        fb.drawText(x, y, node, font, { transparentZero: true });
      },
    };
  }

  switch (node.type) {
    case "text": {
      const chars = Array.from(String(node.value || ""));
      // The compact ROM font has no √ π × ( ) etc.: fall back to the primary font, never to blanks
      const compact = Boolean(node.compact) && chars.every((ch) => atlas.fonts.compact.glyphs.has(ch));
      const font = compact ? atlas.fonts.compact : atlas.fonts.primary;
      const width = chars.length * font.cellWidth;
      const axis = compact ? 4 : 6;
      return {
        width,
        height: font.cellHeight,
        axis,
        paint(fb, x, y) {
          fb.drawText(x, y, node.value || "", font, {
            invert: Boolean(node.invert),
            transparentZero: !node.invert,
          });
        },
      };
    }

    case "placeholder": {
      if (node.compact) {
        return {
          width: 6,
          height: 9,
          axis: 4,
          paint(fb, x, y) {
            drawPlaceholderBox(fb, x, y, { activeCursor: Boolean(node.active), compact: true });
          },
        };
      }
      return {
        width: 11,
        height: 13,
        axis: 6,
        paint(fb, x, y) {
          drawPlaceholderBox(fb, x, y, { activeCursor: Boolean(node.active), compact: false });
        },
      };
    }

    case "cursor": {
      const style = node.style || "insert";
      if (style === "line_underscore") {
        return {
          width: 11,
          height: 13,
          axis: 6,
          paint(fb, x, y) {
            fb.fillRect(x + 1, y + 10, 10, 3, 1);
          },
        };
      }
      if (style === "overwrite") {
        const under = node.char ? buildMathBox(node.char, atlas) : { width: 11, height: 13, axis: 6, paint() {} };
        return {
          width: under.width || 11,
          height: under.height || 13,
          axis: under.axis ?? 6,
          paint(fb, x, y) {
            fb.markCursor?.(x);
            under.paint(fb, x, y);
            drawDotArrowRight(fb, x + 2, y + 2);
          },
        };
      }
      if (node.compact) {
        return {
          width: 0,
          height: 9,
          axis: 4,
          paint(fb, x, y) {
            fb.markCursor?.(x);
            fb.fillRect(x, y, 2, 9, 1);
          },
        };
      }
      // Exact Casio MathI insert cursor: 3x13 vertical bar overlaid at x..x+2 with 0 layout advance
      // (verified on 01-overflow-both-arrows-insert.png and 24-frac-2d-num-1-cursor.png)
      return {
        width: 0,
        height: 13,
        axis: 6,
        paint(fb, x, y) {
          fb.markCursor?.(x);
          fb.fillRect(x, y, 3, 13, 1);
        },
      };
    }

    case "row": {
      const children = (node.items || []).map((c) => buildMathBox(c, atlas));
      if (children.length === 0) {
        return { width: 0, height: 13, axis: 6, paint() {} };
      }
      let maxAbove = 0;
      let maxBelow = 0;
      let totalW = 0;
      for (const ch of children) {
        if (ch.axis > maxAbove) maxAbove = ch.axis;
        const below = ch.height - ch.axis;
        if (below > maxBelow) maxBelow = below;
        totalW += ch.width;
      }
      return {
        width: totalW,
        height: maxAbove + maxBelow,
        axis: maxAbove,
        paint(fb, x, y) {
          let cx = x;
          for (const ch of children) {
            const cy = y + (maxAbove - ch.axis);
            ch.paint(fb, cx, cy);
            cx += ch.width;
          }
        },
      };
    }

    case "frac": {
      const num = buildMathBox(node.num, atlas);
      const den = buildMathBox(node.den, atlas);
      const innerW = Math.max(num.width, den.width, 11);
      // Exact Casio hardware formula: barW = innerW + 3, childX = barX + floor((barW - 1 - childW)/2)
      const barW = innerW + 3;
      const marginL = node.marginL ?? 1;
      const marginR = node.marginR ?? 0;
      const totalW = marginL + barW + marginR;
      const barY = num.height + 1;
      const denY = barY + 3;
      const totalH = denY + den.height;
      return {
        width: totalW,
        height: totalH,
        axis: barY,
        paint(fb, x, y) {
          const barX = x + marginL;
          const numX = barX + Math.floor((barW - 1 - num.width) / 2);
          const denX = barX + Math.floor((barW - 1 - den.width) / 2);
          num.paint(fb, numX, y);
          fb.drawHLine(barX, y + barY, barW, 1);
          den.paint(fb, denX, y + denY);
        },
      };
    }

    case "mixed_frac": {
      const whole = buildMathBox(node.whole, atlas);
      const frac = buildMathBox({ type: "frac", num: node.num, den: node.den, marginL: 0, marginR: 0 }, atlas);
      const gap = node.gap ?? 1;
      const marginL = node.marginL ?? 0;
      const maxAbove = Math.max(whole.axis, frac.axis);
      const maxBelow = Math.max(whole.height - whole.axis, frac.height - frac.axis);
      return {
        width: marginL + whole.width + gap + frac.width,
        height: maxAbove + maxBelow,
        axis: maxAbove,
        paint(fb, x, y) {
          whole.paint(fb, x + marginL, y + (maxAbove - whole.axis));
          frac.paint(fb, x + marginL + whole.width + gap, y + (maxAbove - frac.axis));
        },
      };
    }

    case "sqrt": {
      const inner = buildMathBox(node.inner, atlas);
      const hookW = 10;
      const padTop = 3;
      // Verified across 05-primary-sqrt-2d, 08-result-2d-nested-sqrt-frac, 09-result-2d-sqrt-plus-frac:
      // totalW = 10 (hook) + inner.width + 4 (right overhang + spacing)
      const width = hookW + inner.width + 4;
      const height = inner.height + padTop;
      const axis = inner.axis + padTop;
      return {
        width,
        height,
        axis,
        paint(fb, x, y) {
          paintRadical(fb, x, y, inner.width, inner.height);
          inner.paint(fb, x + hookW, y + padTop);
        },
      };
    }

    case "sup": {
      const base = buildMathBox(node.base, atlas);
      const expText = typeof node.exp === "string" ? node.exp : null;
      const exp = expText !== null
        ? buildMathBox({ type: "text", value: expText, compact: true }, atlas)
        : buildMathBox(node.exp, atlas);
      // A 9 px exponent is lifted 4 px; taller ones (fractions, roots) rise so they keep the same overlap
      const lift = node.lift ?? Math.max(4, exp.height - 5);
      const padLeft = node.padLeft ?? 1;
      const padRight = node.padRight ?? 1;
      const totalW = base.width + padLeft + exp.width + padRight;
      const height = base.height + lift;
      const axis = base.axis + lift;
      return {
        width: totalW,
        height,
        axis,
        paint(fb, x, y) {
          base.paint(fb, x, y + lift);
          exp.paint(fb, x + base.width + padLeft, y);
        },
      };
    }

    case "paren": {
      const inner = buildMathBox(node.inner, atlas);
      if (inner.height < 26) {
        const mark = (value) => ({ type: "text", value, compact: node.compact });
        return buildMathBox(
          { type: "row", items: [mark("("), node.inner, ...(node.closed ? [mark(")")] : [])] },
          atlas
        );
      }
      const markW = atlas.fonts.primary.cellWidth;
      return {
        width: markW + inner.width + (node.closed ? markW : 0),
        height: inner.height,
        axis: inner.axis,
        paint(fb, x, y) {
          paintTallParen(fb, x, y, inner.height, true);
          inner.paint(fb, x + markW, y);
          if (node.closed) paintTallParen(fb, x + markW + inner.width, y, inner.height, false);
        },
      };
    }

    case "abs": {
      const inner = buildMathBox(node.inner, atlas);
      // Exact Casio |□| from 15-shift-abs-2d.png: 2px vertical bars at x+2..3 and x+9+innerW..+10,
      // height = inner.height + 2 (extending 2px above inner), inner at (x+6, y+2)
      const totalH = inner.height + 2;
      const totalW = 6 + inner.width + 5;
      return {
        width: totalW,
        height: totalH,
        axis: inner.axis + 2,
        paint(fb, x, y) {
          fb.fillRect(x + 2, y, 2, totalH, 1);
          inner.paint(fb, x + 6, y + 2);
          fb.fillRect(x + 6 + inner.width + 3, y, 2, totalH, 1);
        },
      };
    }

    case "sci_exp": {
      const mant = buildMathBox(node.mantissa, atlas);
      const expStr = String(node.exponent ?? "");
      const prefixW = 25; // 3px gap + 20px compact ×10 + 2px gap
      const expW = expStr.length * 8 + 1;
      const width = mant.width + prefixW + expW;
      return {
        width,
        height: 13,
        axis: 6,
        paint(fb, x, y) {
          mant.paint(fb, x, y);
          // Paint compact ×10 at (x + mant.width + 3, y + 5..y + 11)
          const t10X = x + mant.width + 3;
          for (let dy = 0; dy < COMPACT_TIMES10_ROWS.length; dy++) {
            const row = COMPACT_TIMES10_ROWS[dy];
            for (let dx = 0; dx < row.length; dx++) {
              if (row[dx] === "#") fb.setPixel(t10X + dx, y + 5 + dy, 1);
            }
          }
          // Paint dedicated 8x7 scientific exponent digits at (x + mant.width + 25, y..y + 6)
          let ex = x + mant.width + prefixW;
          for (const ch of expStr) {
            const rows = SCI_EXP_GLYPHS[ch];
            if (rows) {
              for (let dy = 0; dy < rows.length; dy++) {
                for (let dx = 0; dx < rows[dy].length; dx++) {
                  if (rows[dy][dx] === "#") fb.setPixel(ex + dx, y + dy, 1);
                }
              }
            }
            ex += 8;
          }
        },
      };
    }

    default:
      return buildMathBox(String(node.value ?? ""), atlas);
  }
}

/**
 * Paints a Box into a horizontal clipped region [0..191] with optional dot-matrix
 * overflow arrows ◀ (at x=2..9) and ▶ (at x=183..190).
 */
export function paintBoxWithOverflow(fb, box, x, y, {
  scrollX = 0,
  showLeftArrow = false,
  showRightArrow = false,
  arrowY = null,
} = {}) {
  const clipMinX = showLeftArrow ? 11 : 0;
  const clipMaxX = showRightArrow ? 180 : 191;

  // Render onto a temporary clipped proxy so scrolled glyphs never bleed into the arrow gutters
  const proxy = {
    markCursor() {},
    setPixel(px, py, v) {
      if (px >= clipMinX && px <= clipMaxX) fb.setPixel(px, py, v);
    },
    fillRect(rx, ry, rw, rh, v) {
      for (let dy = 0; dy < rh; dy++) {
        for (let dx = 0; dx < rw; dx++) {
          const px = rx + dx;
          if (px >= clipMinX && px <= clipMaxX) fb.setPixel(px, ry + dy, v);
        }
      }
    },
    drawHLine(lx, ly, len, v) {
      this.fillRect(lx, ly, len, 1, v);
    },
    drawVLine(lx, ly, len, v) {
      this.fillRect(lx, ly, 1, len, v);
    },
    blit1Bit(dstX, dstY, w, h, bits, opts) {
      const inv = Boolean(opts?.invert);
      const tZero = Boolean(opts?.transparentZero);
      for (let sy = 0; sy < h; sy++) {
        for (let sx = 0; sx < w; sx++) {
          const px = dstX + sx;
          if (px < clipMinX || px > clipMaxX) continue;
          const bit = bits[sy * w + sx] ? 1 : 0;
          if (tZero && !bit && !inv) continue;
          fb.setPixel(px, dstY + sy, inv ? (bit ^ 1) : bit);
        }
      }
    },
    drawText(tx, ty, text, font, opts) {
      let cx = tx;
      for (const ch of String(text || "")) {
        const g = font.glyphs.get(ch);
        if (g) this.blit1Bit(cx, ty, g.width, g.height, g.bits, opts);
        cx += font.cellWidth;
      }
    },
  };

  box.paint(proxy, x - scrollX, y);

  const ay = arrowY ?? (y + 2);
  if (showLeftArrow) drawDotArrowLeft(fb, 2, ay);
  if (showRightArrow) drawDotArrowRight(fb, 183, ay);
}
