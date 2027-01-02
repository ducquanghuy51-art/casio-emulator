/**
 * Deterministic Light (STN) & Dark (OLED) Theme Engine (DES-005 §3.2)
 *
 * Guarantees exact mathematical duality between light-pure-bw and dark-pure-bw:
 *   composite(frame, "dark-pure-bw") === 255 - composite(frame, "light-pure-bw")
 * at 100% of all 582x219 pixels (including all 17 antialiased top-bar electrodes).
 */

export const LCD_THEMES = Object.freeze({
  "light-pure-bw": Object.freeze({
    id: "light-pure-bw",
    polarity: "light",
    label: "Pure B/W (Golden Diff)",
    bg: [255, 255, 255],
    ink: [0, 0, 0],
    ghostOpacity: 0,
    pixelGapAlpha: 0,
  }),
  "stn-classic": Object.freeze({
    id: "stn-classic",
    polarity: "light",
    label: "STN Classic (fx-580VN X)",
    bg: [214, 229, 218],
    ink: [11, 20, 14],
    ghostOpacity: 0.045,
    pixelGapAlpha: 0.06,
  }),
  "stn-paper": Object.freeze({
    id: "stn-paper",
    polarity: "light",
    label: "STN Paper Light",
    bg: [236, 238, 230],
    ink: [18, 23, 19],
    ghostOpacity: 0.03,
    pixelGapAlpha: 0.04,
  }),
  "dark-pure-bw": Object.freeze({
    id: "dark-pure-bw",
    polarity: "dark",
    label: "Pure Dark B/W (Inverted Golden)",
    bg: [0, 0, 0],
    ink: [255, 255, 255],
    ghostOpacity: 0,
    pixelGapAlpha: 0,
  }),
  "dark-oled-cyan": Object.freeze({
    id: "dark-oled-cyan",
    polarity: "dark",
    label: "OLED Dark Cyan",
    bg: [6, 10, 16],
    ink: [226, 245, 255],
    ghostOpacity: 0.04,
    pixelGapAlpha: 0.06,
  }),
  "dark-oled-amber": Object.freeze({
    id: "dark-oled-amber",
    polarity: "dark",
    label: "OLED Dark Amber",
    bg: [11, 8, 4],
    ink: [254, 243, 199],
    ghostOpacity: 0.04,
    pixelGapAlpha: 0.06,
  }),
  "dark-oled-emerald": Object.freeze({
    id: "dark-oled-emerald",
    polarity: "dark",
    label: "OLED Dark Emerald",
    bg: [4, 13, 9],
    ink: [209, 250, 229],
    ghostOpacity: 0.04,
    pixelGapAlpha: 0.06,
  }),
});

export function resolveTheme(themeOrId = "stn-classic") {
  if (themeOrId && typeof themeOrId === "object" && Array.isArray(themeOrId.bg) && Array.isArray(themeOrId.ink)) {
    return themeOrId;
  }
  return LCD_THEMES[themeOrId] || LCD_THEMES["stn-classic"];
}

/** Strength of the written dots at the lightest level, and of the empty ones at the darkest. */
const LIGHTEST_INK = 0.4;
const DARKEST_BACKGROUND = 0.45;

/**
 * Colours of `theme` at the `contrast` of a DisplayFrame, as on a real LCD: below the default level
 * the written dots fade, above it the empty dots fill in. Returns `theme` itself at the default.
 */
export function themeAtContrast(theme, contrast = 0) {
  const level = Math.max(-1, Math.min(1, Number(contrast) || 0));
  if (level === 0) return theme;
  const mix = (strength) => theme.bg.map((c, i) => Math.round(c + strength * (theme.ink[i] - c)));
  return level < 0
    ? { ...theme, ink: mix(1 + level * (1 - LIGHTEST_INK)) }
    : { ...theme, bg: mix(level * DARKEST_BACKGROUND) };
}

/**
 * Maps an ink coverage byte `alphaByte` in [0..255] onto the target theme palette.
 * Exact integer identity:
 *   - light-pure-bw: alpha=0 -> 255, alpha=255 -> 0, alpha=a -> 255 - a
 *   - dark-pure-bw:  alpha=0 -> 0,   alpha=255 -> 255, alpha=a -> a
 */
export function blendInkRgb(theme, alphaByte, out, offset) {
  if (alphaByte <= 0) {
    out[offset] = theme.bg[0];
    out[offset + 1] = theme.bg[1];
    out[offset + 2] = theme.bg[2];
    out[offset + 3] = 255;
    return;
  }
  if (alphaByte >= 255) {
    out[offset] = theme.ink[0];
    out[offset + 1] = theme.ink[1];
    out[offset + 2] = theme.ink[2];
    out[offset + 3] = 255;
    return;
  }
  const a = alphaByte / 255;
  const inv = 1 - a;
  out[offset] = Math.round(inv * theme.bg[0] + a * theme.ink[0]);
  out[offset + 1] = Math.round(inv * theme.bg[1] + a * theme.ink[1]);
  out[offset + 2] = Math.round(inv * theme.bg[2] + a * theme.ink[2]);
  out[offset + 3] = 255;
}
