/**
 * Rune Armor geometry contract (DES-007).
 *
 * Every coordinate is in the pixel space of the approved reference artwork
 * (docs/design/assets/DES-007-rune-armor-reference.webp, 936x2000).
 * `viewBox` crops the transparent margin around the body.
 *
 * Only WHERE things sit lives here. WHAT each key is (id, legends, ink layer) always comes
 * from the SSOT file casio-fx580vnx-ui-spec/02-extracted-blueprint/keycaps-matrix.json.
 */

export const ART_SIZE = Object.freeze({ width: 936, height: 2000 });
export const VIEW_BOX = Object.freeze({ x: 36, y: 58, width: 864, height: 1910 });

/** LCD: outer bezel, glass pane, and the slot where any LcdPlugin is mounted. */
export const LCD = Object.freeze({
  bezel: Object.freeze({ x: 107, y: 338, w: 722, h: 374 }),
  glass: Object.freeze({ x: 134, y: 366, w: 669, h: 308, r: 18 }),
  slot: Object.freeze({ x: 170, y: 398, w: 596, h: 230 }),
});

const SCI_X = [115, 236.7, 358.9, 481, 602.9, 724.8];
const SCI_Y = { 2: 964, 3: 1067, 4: 1170, 5: 1273.5 };
const SCI_W = 96.5;
const SCI_H = 60.2;

const NUM_X = [114.7, 261, 407.8, 554.5, 700.9];
const NUM_Y = { 6: 1430.8, 7: 1550, 8: 1669, 9: 1787.7 };
const NUM_W = 120.5;
const NUM_H = 79.8;

/** Keycap rectangles (the coloured cap; the dark well extends ~5px further out). */
export const RECT_KEYS = Object.freeze(buildRectKeys());

function buildRectKeys() {
  const sci = (col, row, variant = "teal", big = null) => ({
    family: "sci", variant, x: SCI_X[col], y: SCI_Y[row], w: SCI_W, h: SCI_H, bigCorner: big,
  });
  const num = (col, row, variant = "black", big = null) => ({
    family: "num", variant, x: NUM_X[col], y: NUM_Y[row], w: NUM_W, h: NUM_H, bigCorner: big,
  });
  return {
    KEY_OPTN: sci(0, 2, "teal", "tl"), KEY_CALC: sci(1, 2), KEY_INT: sci(4, 2), KEY_X: sci(5, 2, "teal", "tr"),
    KEY_FRAC: sci(0, 3), KEY_SQRT: sci(1, 3), KEY_SQR: sci(2, 3), KEY_POW: sci(3, 3), KEY_LOG_BASE: sci(4, 3), KEY_LN: sci(5, 3),
    KEY_NEG: sci(0, 4), KEY_DMS: sci(1, 4), KEY_INV: sci(2, 4), KEY_SIN: sci(3, 4), KEY_COS: sci(4, 4), KEY_TAN: sci(5, 4),
    KEY_STO: sci(0, 5, "teal", "bl"), KEY_ENG: sci(1, 5, "purple"), KEY_LPAREN: sci(2, 5), KEY_RPAREN: sci(3, 5), KEY_SD: sci(4, 5), KEY_MPLUS: sci(5, 5, "teal", "br"),
    KEY_7: num(0, 6, "black", "tl"), KEY_8: num(1, 6), KEY_9: num(2, 6), KEY_DEL: num(3, 6, "blue"), KEY_AC: num(4, 6, "red", "tr"),
    KEY_4: num(0, 7), KEY_5: num(1, 7), KEY_6: num(2, 7), KEY_MUL: num(3, 7, "steel"), KEY_DIV: num(4, 7, "steel"),
    KEY_1: num(0, 8), KEY_2: num(1, 8), KEY_3: num(2, 8), KEY_PLUS: num(3, 8, "steel"), KEY_MINUS: num(4, 8, "steel"),
    KEY_0: num(0, 9, "black", "bl"), KEY_DOT: num(1, 9), KEY_EXP: num(2, 9, "steel"), KEY_ANS: num(3, 9, "steel"), KEY_EQ: num(4, 9, "steel", "br"),
  };
}

/** Round rune medallions. `r` is the coloured disc; the dark ring extends ~5px further. */
export const ROUND_KEYS = Object.freeze({
  KEY_SHIFT: { variant: "gold", cx: 160.5, cy: 847, r: 39.5 },
  KEY_ALPHA: { variant: "crimson", cx: 272.5, cy: 847, r: 39.5 },
  KEY_MENU: { variant: "amber", cx: 663.3, cy: 847, r: 39.5 },
  KEY_ON: { variant: "cyan", cx: 776, cy: 847, r: 39.5 },
});

/** D-pad: petals point outwards from (cx, cy); the sapphire sits in the middle and is decorative. */
export const DPAD = Object.freeze({
  cx: 467.5, cy: 897, rx: 126, ry: 101,
  keys: Object.freeze(["KEY_UP", "KEY_DOWN", "KEY_LEFT", "KEY_RIGHT"]),
});
