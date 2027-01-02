/**
 * Rune Armor lettering: brand names, printed legends and keycap symbols.
 *
 * Everything is a filled path built from the baked outlines in glyph-data.mjs plus a few hand-drawn
 * math shapes; there are no live fonts. WHICH legends a key has and WHICH ink they use is read from
 * the SSOT keycaps-matrix.json entry; this file only knows how each one is drawn and where the
 * approved artwork places it.
 */

import { RECT_KEYS, ROUND_KEYS } from "./geometry.mjs";
import { RUNE, RUNE_BOLD, SERIF } from "./glyph-data.mjs";
import { el, n } from "./svg-kit.mjs";

/** SSOT ink layer -> artwork palette. */
const INKS = Object.freeze({
  ink_main_white: "#F4F8F6",
  ink_shift_yellow: "#E6BF74",
  ink_alpha_pink_red: "#E06367",
  ink_basen_blue: "#56C2DA",
  ink_complex_purple: "#B184CB",
});
/** Corner brackets are hairlines of the same ink, printed a little softer. */
const BRACKET_INKS = Object.freeze({ ink_basen_blue: "#78AFD6", ink_complex_purple: "#B184CB" });
const FACE_INK = Object.freeze({ sci: "#E3E2D2", num: "#EDE6CF" });

/** Table lookup that fails loudly: a legend the SSOT adds later must never be silently dropped. */
function pick(table, key, what) {
  if (!Object.hasOwn(table, key)) throw new Error(`rune-armor: unknown ${what} "${key}"`);
  return table[key];
}

/* ------------------------------------------------------------------ ink: path + bounding box */

const PAIR = /(-?[\d.]+) (-?[\d.]+)/g;

/** Accumulates filled outlines into one path and tracks their bounding box. */
class Ink {
  d = "";
  x0 = Infinity; y0 = Infinity; x1 = -Infinity; y1 = -Infinity;

  /**
   * Adds an outline ("x y" pairs, absolute M/L/Q/C/Z only) scaled by `k` (`kx` across, for
   * condensed settings), then moved by (dx, dy).
   */
  path(d, [x0, y0, x1, y1], k = 1, dx = 0, dy = 0, kx = k) {
    this.d += d.replace(PAIR, (_, x, y) => `${n(x * kx + dx)} ${n(y * k + dy)}`);
    this.x0 = Math.min(this.x0, x0 * kx + dx);
    this.y0 = Math.min(this.y0, y0 * k + dy);
    this.x1 = Math.max(this.x1, x1 * kx + dx);
    this.y1 = Math.max(this.y1, y1 * k + dy);
    return this;
  }

  poly(...pts) {
    const xs = pts.map((p) => p[0]);
    const ys = pts.map((p) => p[1]);
    const box = [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)];
    return this.path(`M${pts.map(([x, y]) => `${n(x)} ${n(y)}`).join("L")}Z`, box);
  }

  rect(x0, y0, x1, y1) {
    return this.poly([x0, y0], [x1, y0], [x1, y1], [x0, y1]);
  }

  /** Hollow box: the inner contour runs the other way round, so non-zero fill leaves a hole. */
  frame(x0, y0, x1, y1, t) {
    return this.rect(x0, y0, x1, y1).poly([x0 + t, y0 + t], [x0 + t, y1 - t], [x1 - t, y1 - t], [x1 - t, y0 + t]);
  }

  /** Disc, or ring when `hole` (inner radius) is given. */
  disc(cx, cy, r, hole = 0) {
    const ring = (q, s) => {
      const c = q * 0.5523;
      const arc = (ax, ay, bx, by) =>
        `C${n(cx + ax * q + bx * c)} ${n(cy + (ay * q + by * c) * s)} ` +
        `${n(cx + bx * q + ax * c)} ${n(cy + (by * q + ay * c) * s)} ${n(cx + bx * q)} ${n(cy + by * q * s)}`;
      return `M${n(cx + q)} ${n(cy)}${arc(1, 0, 0, 1)}${arc(0, 1, -1, 0)}${arc(-1, 0, 0, -1)}${arc(0, -1, 1, 0)}Z`;
    };
    return this.path(ring(r, 1) + (hole ? ring(hole, -1) : ""), [cx - r, cy - r, cx + r, cy + r]);
  }

  /** Open polyline of thickness `t` with mitred corners and butt ends. */
  line(t, ...pts) {
    const unit = pts.slice(1).map((p, i) => {
      const [dx, dy] = [p[0] - pts[i][0], p[1] - pts[i][1]];
      const len = Math.hypot(dx, dy);
      return [dx / len, dy / len];
    });
    const side = (s) =>
      pts.map(([x, y], i) => {
        const a = unit[i - 1] ?? unit[i];
        const b = unit[i] ?? a;
        const k = ((s * t) / 2) / (1 + a[0] * b[0] + a[1] * b[1]);
        return [x - (a[1] + b[1]) * k, y + (a[0] + b[0]) * k];
      });
    return this.poly(...side(1), ...side(-1).reverse());
  }

  /** Sets `text` from a baked font: first glyph's ink starts at x; `k` scales 100-unit glyphs. */
  text(font, text, x, baseline, k, kx = k) {
    let pen = null;
    for (const ch of text) {
      if (ch === " ") { pen += 30 * kx; continue; }
      const [advance, box, d] = pick(font, ch, `character in "${text}":`);
      pen ??= x - box[0] * kx;
      this.path(d, box, k, pen, baseline, kx);
      pen += advance * kx;
    }
    return this;
  }

  /** One glyph scaled so that its ink spans y0..y1, starting at x; `wide` condenses it. */
  fit(font, ch, x, y0, y1, wide = 1) {
    const [, box, d] = pick(font, ch, "glyph");
    const k = (y1 - y0) / (box[3] - box[1]);
    return this.path(d, box, k, x - box[0] * k * wide, y0 - box[1] * k, k * wide);
  }

  shifted(dx, dy) {
    return new Ink().path(this.d, [this.x0, this.y0, this.x1, this.y1], 1, dx, dy);
  }
}

const draw = (build) => { const ink = new Ink(); build(ink); return ink; };
const pathNode = (ink, fill) => el("path", { d: ink.d, fill });

/* ------------------------------------------------------------------ printed legends */

const LEGEND_CAP = 0.173; // px per glyph unit: 17.3px capitals
const LEGEND_CAP_TOP = 0.184; // the SHIFT / ALPHA / MENU / ON row is printed slightly larger
const TOP_ROW_BASELINE = 790.2;
const LEGEND_RISE = Object.freeze({ sci: 11, num: 10.8 }); // baseline above the top edge of a rect keycap

/** Legend symbols in px relative to (left edge, baseline). */
const LEGEND_SYMBOLS = {
  "glyph-deriv": (k) => k
    .text(RUNE, "\u{1D451}", 0, 0, 0.18).text(RUNE, "/", 13.2, 0, 0.18).text(RUNE, "\u{1D451}", 24.4, 0, 0.18)
    .fit(SERIF, "x", 38.2, -13.5, 0.2, VARIABLE_WIDTH),
  "glyph-sum": (k) => k.fit(SERIF, "Σ", 0, -18.9, 1).rect(20.6, -15.8, 34.2, -1.4),
  "glyph-prod": (k) => k.fit(SERIF, "Π", 0, -18, 0.8).rect(22.6, -15.6, 36.4, -1.4),
  "glyph-mixed-frac": (k) => k
    .rect(0, -16, 13.4, -2)
    .frame(25.6, -21.8, 36, -12.4, 2.1).rect(20, -10.3, 42.2, -8.1).frame(25.6, -6, 36, 3.4, 2.1),
  "glyph-cbrt": (k) => k
    .text(RUNE, "3", 0, -9, 0.137)
    .line(2.5, [7.2, -7.2], [12.3, 0.6], [17.9, -15.8], [36.2, -15.8]).rect(21.8, -11.2, 33.7, 0.6),
  "glyph-nthroot": (k) => k
    .rect(0, -20.3, 11, -9)
    .line(2.3, [11.2, -7.2], [16.5, 0.6], [22.2, -15.3], [39, -15.3]).frame(25.1, -10.4, 37, 0.7, 2.1),
  "glyph-recur": (k) => k.text(RUNE, "(", 0, -1.4, 0.179).rect(9.6, -16.1, 23.8, -1.6).text(RUNE, ")", 27.3, -1.4, 0.179),
  "glyph-x3": (k) => k.fit(SERIF, "x", 0, -15.1, 0.4).text(RUNE, "3", 19.2, -8.9, 0.142),
  "glyph-10pow": (k) => k.text(RUNE, "10", 0, 0, 0.176).rect(24.6, -19, 35.8, -7.8),
  "glyph-epow": (k) => k.fit(SERIF, "e", 0, -15.4, 0.4).rect(16.4, -19.6, 27.6, -8.4),
  "glyph-xfact": (k) => k.fit(SERIF, "x", 0, -14.9, 0.4).fit(SERIF, "!", 19.5, -19.8, 0.4),
  "glyph-angle": (k) => k.line(2.3, [14.6, -16], [2.6, -1.8], [15.3, -1.8]),
  "glyph-eng-left": (k) => k
    .poly([0, -8.6], [10, -14.4], [10, -10.4], [26.4, -10.4], [26.4, -6.8], [10, -6.8], [10, -2.9]),
  "glyph-mixed-toggle": (k) => {
    k.text(RUNE, "a", 0, 0, 0.142).text(RUNE, "b", 12.2, -5.6, 0.122).text(RUNE, "/", 20.4, 0.6, 0.165).text(RUNE, "c", 28.5, 0, 0.13);
    doubleArrow(k, 37.1, -7, 16.6, 11.8, 1.9);
    k.text(RUNE, "d", 55.3, -5.6, 0.122).text(RUNE, "/", 63.3, 0.6, 0.165).text(RUNE, "c", 71.4, 0, 0.13);
  },
  "glyph-approx": (k) => k.path(wave(-15.4) + wave(-7.5), [0, -16.2, 20, -1.4]),
  "=": (k) => k.rect(0, -13.6, 16.2, -9.9).rect(0, -6.8, 16.2, -3.1),
  ":": (k) => k.disc(2.8, -13.9, 2.8).disc(2.8, -2.7, 2.8),
  ",": (k) => k.path(
    "M0 -12C0 -14.4 1.5 -15.6 3.7 -15.6C6 -15.6 7.4 -14.2 7.4 -11.4C7.4 -7 6 -3 2.6 -0.2C1.8 0.3 1 -0.5 1.5 -1.3" +
    "C2.9 -3.4 3.4 -5.2 3.6 -8.2C1.4 -8.2 0 -9.6 0 -12Z", [0, -15.6, 7.4, 0]),
  "π": (k) => k.fit(SERIF, "π", 0, -17.1, 0.9, 0.82),
};

/** Italic serif variables: vertical ink extent relative to the baseline. */
const VARIABLE_EXTENT = { x: [-14.6, 0.3], y: [-15, 5.4], z: [-14.6, 0.3], i: [-19.9, 0.7], e: [-15.6, 0.6] };
const VARIABLE_WIDTH = 0.96; // the artwork's italics are slightly narrower than the baked face

/**
 * Anchor overrides measured on the artwork: left ink edge / right ink edge / centre, in art px.
 * `wide` condenses the words of crowded keys.
 */
const LEGEND_ANCHORS = {
  KEY_MENU: { left: 595, right: 727.2, wide: 0.9 },
  KEY_CALC: { left: 237.8, right: 329.2, wide: 0.94 }, KEY_INT: { left: 612.2, right: 688.3 }, KEY_X: { left: 728.5, right: 815.8 },
  KEY_FRAC: { left: 119.9, right: 206 }, KEY_SQRT: { left: 239.2, right: 328.2 }, KEY_SQR: { left: 362.8, right: 451.5 },
  KEY_POW: { left: 481.5, right: 574.5 }, KEY_LOG_BASE: { left: 606, right: 694.2 }, KEY_LN: { left: 730, right: 817.5 },
  KEY_NEG: { left: 121.2, right: 208.2 }, KEY_DMS: { left: 237.5, right: 330.3, wide: 0.95 }, KEY_INV: { left: 363.2, right: 452.4 },
  KEY_SIN: { left: 484.3, right: 574.8 }, KEY_COS: { left: 606, right: 697 }, KEY_TAN: { left: 728.8, right: 818.5 },
  KEY_ENG: { left: 239, right: 329.6, center: 293.3 }, KEY_LPAREN: { left: 362, right: 452.8 }, KEY_RPAREN: { left: 491.4, right: 573.3 },
  KEY_SD: { left: 600.8, right: 699.4 }, KEY_MPLUS: { left: 729, right: 816 },
  KEY_DEL: { left: 561.4, right: 674 }, KEY_MUL: { left: 563, right: 671.3 }, KEY_DIV: { left: 709.5, right: 817.6 },
  KEY_PLUS: { left: 563, right: 668 }, KEY_MINUS: { left: 709.5, right: 817 },
  KEY_DOT: { left: 257.1, right: 385.9 }, KEY_EXP: { left: 416, right: 520.8 }, KEY_ANS: { left: 565.2, right: 676.9 },
};

/** ⇔ centred on `cy`: barbed double arrow, `t` thick, hollow shaft. */
function doubleArrow(k, x, cy, w, h, t) {
  const r = h / 2;
  const s = r * 0.46; // half height of the shaft
  const right = x + w;
  return k
    .poly([x, cy], [x + r, cy - r], [x + r + t * 0.75, cy - r + t * 0.6], [x + r - s + t * 1.4, cy - s],
      [right - r + s - t * 1.4, cy - s], [right - r - t * 0.75, cy - r + t * 0.6], [right - r, cy - r], [right, cy],
      [right - r, cy + r], [right - r - t * 0.75, cy + r - t * 0.6], [right - r + s - t * 1.4, cy + s],
      [x + r - s + t * 1.4, cy + s], [x + r + t * 0.75, cy + r - t * 0.6], [x + r, cy + r])
    .poly([x + t * 1.5, cy], [x + t * 1.5 + s - t, cy + s - t], [right - t * 1.5 - s + t, cy + s - t],
      [right - t * 1.5, cy], [right - t * 1.5 - s + t, cy - s + t], [x + t * 1.5 + s - t, cy - s + t]);
}

/** One tilde stroke of ≈, 20px wide, its crest at y. */
function wave(y) {
  const p = (x, dy) => `${x} ${n(y + dy)}`;
  return `M${p(0, 3.6)}C${p(3.2, -0.2)} ${p(6.6, -1.4)} ${p(10.6, 1.2)}C${p(14, 3.6)} ${p(16.6, 3)} ${p(20, -0.3)}` +
    `L${p(20, 3)}C${p(16.6, 6.2)} ${p(13.4, 6.4)} ${p(9.6, 4)}C${p(6.2, 1.9)} ${p(3.4, 3)} ${p(0, 6.6)}Z`;
}

const SUPERSCRIPTS = { "⁻": "−", "¹": "1" };

/** Plain words, e.g. "RESET" or "sin⁻¹" (the superscript tail is set small and raised). */
function wordInk(text, cap, wide) {
  const tail = [...text].findIndex((ch) => ch in SUPERSCRIPTS);
  const word = tail < 0 ? text : text.slice(0, tail);
  const ink = new Ink().text(RUNE, word, 0, 0, cap, cap * wide);
  if (tail < 0) return ink;
  if (text.slice(tail) !== "⁻¹") throw new Error(`rune-armor: unsupported superscript in legend "${text}"`);
  const x = ink.x1 + 2.4;
  return ink.rect(x, -14.2, x + 6.2, -12.1).text(RUNE, "1", x + 7.4, -8.2, 0.112);
}

/** Ink of one SSOT legend entry with its left edge near x = 0 and its baseline at y = 0. */
function legendInk(entry, cap, wide = 1) {
  const id = entry.svg_glyph_id ?? entry.text;
  if (entry.svg_glyph_id || Object.hasOwn(LEGEND_SYMBOLS, id)) return draw(pick(LEGEND_SYMBOLS, id, "legend glyph"));
  if (entry.italic_serif) {
    const extent = pick(VARIABLE_EXTENT, id, "italic legend");
    return draw((k) => k.fit(SERIF, id, 0, ...extent, VARIABLE_WIDTH));
  }
  if (!id) throw new Error("rune-armor: legend entry has neither text nor svg_glyph_id");
  return wordInk(id, cap, wide);
}

/** Base-N letters sit between two corner brackets; the angle sign only has the left one. */
function bracketInk(entry, ink) {
  if (!entry.bracket_ink) return null;
  pick(BRACKET_INKS, entry.bracket_ink, "bracket ink");
  if (entry.svg_glyph_id) return new Ink().line(2.3, [ink.x0 - 2.2, -10.4], [ink.x0 - 10.9, -10.4], [ink.x0 - 10.9, 3.9]);
  const mid = (ink.x0 + ink.x1) / 2;
  const corner = (k, s) => k.line(1.8, [mid + s * 11.4, -6.5], [mid + s * 17.4, -6.5], [mid + s * 17.4, 4.7]);
  return corner(corner(new Ink(), -1), 1);
}

const alignShift = {
  left: (x0, x1, at) => at - x0,
  right: (x0, x1, at) => at - x1,
  center: (x0, x1, at) => at - (x0 + x1) / 2,
};

/** Positions every legend of a key in art coordinates; the one place both callers below rely on. */
function placeLegends(meta) {
  const entries = meta.top_legends ?? [];
  if (!entries.length) return [];
  const rect = RECT_KEYS[meta.key_id];
  const round = ROUND_KEYS[meta.key_id];
  if (!rect && !round) throw new Error(`rune-armor: no place for legends of ${meta.key_id}`);
  const [left, right] = rect ? [rect.x + 6, rect.x + rect.w - 6] : [round.cx - round.r, round.cx + round.r];
  const anchors = { left, right, center: (left + right) / 2, ...LEGEND_ANCHORS[meta.key_id] };
  const baseline = rect ? rect.y - LEGEND_RISE[rect.family] : TOP_ROW_BASELINE;

  return entries.map((entry) => {
    pick(INKS, entry.ink, "ink");
    const shift = pick(alignShift, entry.align, "alignment");
    const ink = legendInk(entry, rect ? LEGEND_CAP : LEGEND_CAP_TOP, anchors.wide);
    const bracket = bracketInk(entry, ink);
    const x0 = Math.min(ink.x0, bracket?.x0 ?? Infinity);
    const x1 = Math.max(ink.x1, bracket?.x1 ?? -Infinity);
    const dx = shift(x0, x1, anchors[entry.align]);
    return { entry, ink: ink.shifted(dx, baseline), bracket: bracket?.shifted(dx, baseline) ?? null };
  });
}

/** Pure: bounding box of every printed legend (brackets included), in art px. */
export function layoutLegends(keyMeta) {
  return placeLegends(keyMeta).map(({ entry, ink, bracket }) => {
    const parts = bracket ? [ink, bracket] : [ink];
    return {
      id: entry.svg_glyph_id ?? entry.text,
      ink: entry.ink,
      x0: Math.min(...parts.map((p) => p.x0)),
      y0: Math.min(...parts.map((p) => p.y0)),
      x1: Math.max(...parts.map((p) => p.x1)),
      y1: Math.max(...parts.map((p) => p.y1)),
    };
  });
}

/** <g> with the small legends printed on the body above a key, or null when the key has none. */
export function renderLegends(defs, keyMeta) {
  const placed = placeLegends(keyMeta);
  if (!placed.length) return null;
  return el(
    "g",
    { class: "rune-legends", "aria-hidden": "true", "pointer-events": "none" },
    placed.flatMap(({ entry, ink, bracket }) => [
      bracket && pathNode(bracket, BRACKET_INKS[entry.bracket_ink]),
      pathNode(ink, INKS[entry.ink]),
    ])
  );
}

/* ------------------------------------------------------------------ keycap faces */

const SCI_BASELINE = 42.3;
const SCI_MID = 48.25; // half the keycap width
const NUM_MID = 60.25;

/** Word centred on the keycap by its ink. */
const word = (font, text, mid, baseline, k) => (ink) => {
  const probe = new Ink().text(font, text, 0, 0, k);
  ink.text(font, text, mid - probe.x1 / 2, baseline, k);
};
const caps = (text, k) => word(RUNE_BOLD, text, SCI_MID, SCI_BASELINE, k);
const lower = (text) => word(RUNE, text, SCI_MID - 0.4, SCI_BASELINE, 0.269);
const digit = (ch, nudge = 0) => word(RUNE, ch, NUM_MID + nudge, 60, 0.42);
const comma = (k, x) =>
  k.path("M0 0.3L0.3 0L8 0L8.3 0.3L8.3 7.4C8.3 11 6.4 13.6 3.8 16.2C3 16.8 0.8 16.4 1 15.2C2.4 13 3 11.2 3.2 8.9L0 8.9Z",
    [0, 0, 8.3, 16.6], 1, x, 22.6);

/** Keycap symbols in px relative to the cap's top-left corner. */
const FACES = {
  "glyph-optn": caps("OPTN", 0.246), "glyph-calc": caps("CALC", 0.246), "glyph-sto": caps("STO", 0.258), "glyph-eng": caps("ENG", 0.258),
  ln: lower("ln"), sin: lower("sin"), cos: lower("cos"), tan: lower("tan"),
  "(": (k) => k.text(RUNE, "(", 43.2, 43.4, 0.257),
  ")": (k) => k.text(RUNE, ")", 43.8, 43.4, 0.257),
  "(−)": (k) => k.text(RUNE, "(", 22, 42.7, 0.252).rect(37, 26.9, 58.8, 32).text(RUNE, ")", 64.2, 42.7, 0.252),
  "M+": (k) => k.text(RUNE_BOLD, "M", 24.2, SCI_BASELINE, 0.256).line(4.6, [54.2, 30], [72.2, 30]).line(4.6, [63.2, 20.7], [63.2, 39.3]),
  "glyph-integral": (k) => k
    .path("M25.7 7.7C25.7 5.9 24.2 5 21.8 5.1C17.7 5.3 15.3 8.9 14.4 14.2L11.6 34.2C11 38.3 10.4 39.9 9.2 39.9C8.5 39.9 8.2 39.3 8.2 38.7" +
      "C8 37.7 7.1 37.4 6.1 37.7C4.7 38.3 4.5 40.7 5.9 42C7.1 42.9 8.8 43.2 10.6 42.8C14.7 41.9 16.3 38.3 17.1 33L19.5 13.6" +
      "C19.8 10.6 20.6 8.5 21.8 8.3C22.6 8.1 22.8 8.9 23 9.7C23.6 10.6 25.4 10.4 25.7 9.2Z", [4.9, 5, 25.8, 43.1], 1, 12.7, 6)
    .frame(41.1, 11.5, 54.2, 25.4, 2.9).frame(33.8, 35.7, 45.2, 48.1, 2.6).rect(54.2, 26, 79.2, 40.2),
  "glyph-math-x": (k) => k.fit(SERIF, "x", 34, 18.9, 45.5, VARIABLE_WIDTH),
  "glyph-frac": (k) => k.rect(35.3, 11, 60.1, 24.6).rect(27.9, 27.5, 67.2, 30.8).frame(34.8, 35, 60.9, 49.5, 3.1),
  "glyph-sqrt": (k) => k
    .poly([27.3, 28.6], [33.1, 28.6], [38.4, 37.6], [45.2, 15.3], [69, 15.3], [69, 19.7], [47.8, 19.7], [40.3, 45], [36.4, 45],
      [29.4, 31.8], [27.3, 31.8])
    .rect(51, 27.7, 68.5, 43.5),
  "glyph-x2": (k) => k.fit(SERIF, "x", 26.3, 18.7, 45.1, VARIABLE_WIDTH).text(RUNE, "2", 58.1, 30.3, 0.179),
  "glyph-xpow": (k) => k.fit(SERIF, "x", 25.2, 18.4, 44.8, VARIABLE_WIDTH).rect(57, 12.9, 72.1, 28.1),
  "glyph-logbase": (k) => k.text(RUNE, "log", 15, SCI_BASELINE, 0.262, 0.256).rect(62, 31.1, 71, 42.3).frame(72.8, 21.4, 82.2, 42.3, 2.6),
  "glyph-dms": (k) => { k.disc(22.5, 29.8, 6.8, 3.5); [36.6, 58.5, 71].forEach((x) => comma(k, x)); },
  "glyph-xinv": (k) => k.fit(SERIF, "x", 23.2, 19, 44.9, VARIABLE_WIDTH).rect(53.7, 21, 62.3, 24.1).text(RUNE, "1", 65.5, 30.4, 0.184),
  "glyph-sd": (k) => {
    k.text(RUNE_BOLD, "S", 10.3, 42.3, 0.255);
    doubleArrow(k, 30.3, 29.9, 34, 23.4, 4.1);
    k.text(RUNE_BOLD, "D", 67.6, 42.3, 0.255);
  },
  "glyph-num-0": digit("0", -0.7), "glyph-num-1": digit("1", -3.2), "glyph-num-2": digit("2"), "glyph-num-3": digit("3", -0.4),
  "glyph-num-4": digit("4", -1.6), "glyph-num-5": digit("5"), "glyph-num-6": digit("6", -0.3), "glyph-num-7": digit("7", -1.2),
  "glyph-num-8": digit("8"), "glyph-num-9": digit("9", -0.4),
  "glyph-del": word(RUNE_BOLD, "DEL", 61.4, 57.2, 0.363),
  "glyph-ac": word(RUNE_BOLD, "AC", 59.3, 57.2, 0.363),
  "glyph-ans": word(RUNE, "Ans", 59.5, 57.4, 0.35),
  "glyph-mul": (k) => k.line(6.7, [45.2, 24.6], [75.1, 54.5]).line(6.7, [75.1, 24.6], [45.2, 54.5]),
  "glyph-div": (k) => k.rect(40.8, 36.2, 80, 43).disc(60.4, 25.7, 5.5).disc(60.4, 53.4, 5.5),
  "glyph-plus": (k) => k.rect(40.8, 36, 79.8, 42.7).rect(57, 19.7, 63.7, 59),
  "glyph-minus": (k) => k.rect(40.8, 36.1, 80, 42.9),
  "glyph-eq": (k) => k.rect(40.5, 29.9, 80.2, 36.8).rect(40.5, 43.8, 80.2, 50.7),
  "glyph-dot": (k) => k.disc(60.2, 40.4, 8.1),
  "glyph-x10x": (k) => k
    .line(5.3, [15.8, 34.6], [35.1, 53.9]).line(5.3, [35.1, 34.6], [15.8, 53.9])
    .text(RUNE, "10", 42.2, 57.6, 0.362).fit(SERIF, "x", 86.5, 17, 36.6, VARIABLE_WIDTH),
};

/** Symbol on a rect keycap; null for the rune medallions and the d-pad, which carry no lettering. */
export function renderFace(defs, keyMeta) {
  const key = RECT_KEYS[keyMeta.key_id];
  if (!key) return null;
  const id = keyMeta.face_svg_glyph_id ?? keyMeta.face_label;
  return pathNode(draw(pick(FACES, id, "key face")).shifted(key.x, key.y), FACE_INK[key.family]);
}

/* ------------------------------------------------------------------ brand */

/** Hand-drawn header lettering; units are 1/7 px, origins as in renderBrand(). */
const CASIO =
  "M350 190C350 255 315 287 255 287L170 287C100 287 75 255 75 205L75 130C75 75 105 45 170 45L255 45C315 45 347 75 348 134L275 134" +
  "C275 115 265 106 245 106L175 106C152 106 144 118 144 138L144 193C144 213 152 224 175 224L245 224C265 224 278 212 278 190Z" +
  "M352 282L462 50L538 50L648 282L577 282L559 240L440 240L423 282ZM463 188L538 188L500 97Z" +
  "M905 124L838 124C838 108 825 101 800 101L765 101C738 101 727 106 727 118C727 130 738 136 760 136L815 138C885 140 915 160 915 210" +
  "C915 262 880 287 820 287L745 287C685 287 657 262 657 207L728 207C728 222 738 230 765 230L815 230C840 230 848 224 848 210" +
  "C848 197 838 192 815 192L760 190C685 188 657 165 657 118C657 65 690 45 750 45L815 45C880 45 905 70 905 124Z" +
  "M948 50L1020 50L1020 282L948 282Z" +
  "M1153 45L1242 45C1310 45 1338 75 1338 130L1338 202C1338 257 1310 287 1242 287L1153 287C1085 287 1057 257 1057 202L1057 130" +
  "C1057 75 1085 45 1153 45ZM1158 106C1135 106 1127 116 1127 137L1127 193C1127 214 1135 225 1158 225L1237 225" +
  "C1260 225 1268 214 1268 193L1268 137C1268 116 1260 106 1237 106Z";

const WIZ_S =
  "M127 90L40 90C15 90 0 105 0 130L0 160C0 192 15 209 42 211L85 213C90 214 90 216 90 222L90 270C90 278 88 280 80 280L5 280L10 310L90 310" +
  "C120 310 133 295 133 270L133 222C133 195 120 183 95 182L55 180C48 180 45 177 45 170L45 130C45 122 48 120 55 120L120 120Z";
/** [x offset, outline] per letter: cut terminals, and rune diamonds inside A and W. */
const CLASSWIZ = [
  [0, "M196 90L108 90C85 90 75 105 75 128L75 272C75 295 85 310 108 310L196 310L190 280L128 280C122 280 120 278 120 272L120 128C120 122 122 120 128 120L190 120Z"],
  [0, "M297 90L340 90L340 280L422 280L418 310L297 310Z"],
  [0, "M566 90L606 90L680 310L646 310L586 130L528 310L496 310ZM586 205L609 241L586 278L563 241Z"],
  [760, WIZ_S],
  [985, WIZ_S],
  [910, "M285 90L320 90L367 262L404 172L412 172L450 262L494 90L530 90L470 310L436 310L407 250L380 310L345 310ZM407 88L430 130L407 165L385 130Z"],
  [910, "M608 90L652 90L652 310L608 310Z"],
  [910, "M750 90L868 90L868 100L798 280L876 280L872 310L744 310L744 300L818 120L748 120Z"],
];

/** Coloured halo behind its source; `reach` widens the soft outer part. */
function glowFilter(id, color, tight, reach, strength) {
  const filter = el("filter", { id, x: "-12%", y: "-60%", width: "124%", height: "220%", "color-interpolation-filters": "sRGB" });
  filter.innerHTML = `
    <feGaussianBlur in="SourceAlpha" stdDeviation="${tight}" result="near"/>
    <feGaussianBlur in="SourceAlpha" stdDeviation="${reach}" result="far"/>
    <feComposite in="near" in2="far" operator="arithmetic" k2="${strength}" k3="${strength}" result="halo"/>
    <feFlood flood-color="${color}"/>
    <feComposite in2="halo" operator="in" result="glow"/>
    <feMerge><feMergeNode in="glow"/><feMergeNode in="SourceGraphic"/></feMerge>`;
  return filter;
}

/** CASIO, fx-580VN X and the neon CLASSWIZ. */
export function renderBrand(defs) {
  defs.append(
    glowFilter("rune-lt-gold-glow", "#F0B860", 1.6, 5, 0.34),
    glowFilter("rune-lt-neon-glow", "#E23A52", 1.8, 6, 0.55)
  );
  const scaled = (d, x, y) => new Ink().path(d, [0, 0, 0, 0], 1 / 7, x, y);
  const classwiz = CLASSWIZ.map(([dx, d]) => scaled(d, 335 + dx / 7, 250).d).join("");
  return el(
    "g",
    { class: "rune-brand", "aria-hidden": "true", "pointer-events": "none" },
    el("g", { filter: "url(#rune-lt-gold-glow)", fill: "#FAE7AE" },
      el("path", { d: scaled(CASIO, 130, 165).d }),
      el("path", { d: new Ink().text(RUNE_BOLD, "fx-580VN X", 615, 201.2, 0.243, 0.2535).d, fill: "#F7E09A" })),
    el("path", { d: classwiz, fill: "#FAC78B", filter: "url(#rune-lt-neon-glow)" })
  );
}
