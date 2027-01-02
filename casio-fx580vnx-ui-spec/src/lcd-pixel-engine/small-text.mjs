/**
 * Numbers in the two small fonts of tables and coefficient grids. `4.7×10^-3` gets the ×₁₀ and the
 * raised exponent of the distribution table in the manual (p. 161).
 */

const TIMES10 = ["#.#....###", ".#...#.#.#", "#.#..#.###"];
const TIMES10_X = 2;
const EXPONENT_X = 9;
// "-" and "3" are from the manual, the other digits are drawn to match them
const EXPONENT_GLYPHS = {
  "-": [["....", "....", "###.", "....", "...."], 4],
  "0": [[".##.", "#..#", "#..#", "#..#", ".##."], 5],
  "1": [["..#.", ".##.", "..#.", "..#.", "..#."], 5],
  "2": [[".##.", "#..#", "..#.", ".#..", "####"], 5],
  "3": [[".##.", "#..#", "..#.", "#..#", ".##."], 5],
  "4": [["..#.", ".##.", "#.#.", "####", "..#."], 5],
  "5": [["####", "#...", "###.", "...#", "###."], 5],
  "6": [[".##.", "#...", "###.", "#..#", ".##."], 5],
  "7": [["####", "...#", "..#.", ".#..", ".#.."], 5],
  "8": [[".##.", "#..#", ".##.", "#..#", ".##."], 5],
  "9": [[".##.", "#..#", ".###", "...#", ".##."], 5],
};

export function paintBitmapRows(fb, x0, y0, rows) {
  rows.forEach((row, dy) => {
    for (let dx = 0; dx < row.length; dx++) {
      if (row[dx] === "#") fb.setPixel(x0 + dx, y0 + dy, 1);
    }
  });
}

function split(text, font) {
  const [digits, exponent] = String(text ?? "").split("×10^");
  const glyphs = exponent === undefined ? [] : Array.from(exponent, (ch) => EXPONENT_GLYPHS[ch] ?? [[], 5]);
  const digitsWidth = Array.from(digits).length * font.cellWidth;
  const exponentWidth = glyphs.length ? EXPONENT_X + glyphs.reduce((sum, [, pitch]) => sum + pitch, 0) : 0;
  return { digits, glyphs, digitsWidth, width: digitsWidth + exponentWidth };
}

export function smallTextWidth(text, font) {
  return split(text, font).width;
}

/** Paints `text` with its left edge at `x`. */
export function paintSmallText(fb, x, y, text, font) {
  const { digits, glyphs, digitsWidth } = split(text, font);
  fb.drawText(x, y, digits, font, { transparentZero: true });
  if (glyphs.length === 0) return;
  const end = x + digitsWidth;
  paintBitmapRows(fb, end + TIMES10_X, y + font.cellHeight - TIMES10.length, TIMES10);
  let ex = end + EXPONENT_X;
  for (const [rows, pitch] of glyphs) {
    paintBitmapRows(fb, ex, y, rows);
    ex += pitch;
  }
}

/** Turns a region black and what is in it white. */
export function invertRect(fb, x, y, width, height) {
  for (let py = y; py < y + height; py++) {
    for (let px = x; px < x + width; px++) fb.setPixel(px, py, fb.getPixel(px, py) ? 0 : 1);
  }
}
