import test from "node:test";
import assert from "node:assert/strict";

import { validateDisplayFrame } from "../../contracts/src/index.mjs";
import { createBackend } from "../../../models/casio-fx580vnx/backends/rust-wasm-v1/index.mjs";
import { LCD_THEMES, themeAtContrast } from "../../../casio-fx580vnx-ui-spec/src/lcd-pixel-engine/themes.mjs";

/** WCAG contrast ratio of two colours. */
function ratio(a, b) {
  const luminance = (rgb) => {
    const [r, g, b_] = rgb.map((c) => (c / 255 <= 0.04045 ? c / 255 / 12.92 : ((c / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b_;
  };
  const [low, high] = [luminance(a), luminance(b)].sort((x, y) => x - y);
  return (high + 0.05) / (low + 0.05);
}

test("SETUP > Contrast: the frames of the Rust engine carry the level, and it survives AC and RESET", async () => {
  const backend = await createBackend();
  const press = async (keys) => {
    let frame;
    for (const key of keys.split(" ")) frame = await backend.pressKey(`KEY_${key}`);
    assert.equal(validateDisplayFrame(frame).ok, true);
    return frame.contrast;
  };
  assert.equal((await backend.getFrame()).contrast, 0);
  const lighter = await press("SHIFT MENU UP 2 LEFT");
  assert.ok(lighter < 0);
  assert.equal(await press("AC MENU 2 1 PLUS 1 EQ"), lighter);
  assert.equal(await press("SHIFT 9 3 EQ AC"), lighter);
  await backend.dispose();
});

test("contrast is an optional number from -1 to 1 in a DisplayFrame", () => {
  const frame = { screen: "NormalInput", mode: "Calculate" };
  for (const contrast of [undefined, -1, 0, 0.5, 1]) assert.ok(validateDisplayFrame({ ...frame, contrast }).ok);
  for (const contrast of [1.1, -2, NaN, "1", null]) assert.ok(!validateDisplayFrame({ ...frame, contrast }).ok);
});

test("every theme keeps its colours at the default level and stays readable at both ends", () => {
  for (const theme of Object.values(LCD_THEMES)) {
    for (const none of [undefined, null, 0]) assert.equal(themeAtContrast(theme, none), theme);
    const ratios = [-1, -0.5, 0, 0.5, 1].map((level) => {
      const { bg, ink } = themeAtContrast(theme, level);
      return ratio(bg, ink);
    });
    assert.ok(Math.min(...ratios) >= 2, `${theme.id}: ${ratios}`);
    const brightness = (rgb) => rgb[0] + rgb[1] + rgb[2];
    const [lightest, darkest] = [themeAtContrast(theme, -1), themeAtContrast(theme, 1)];
    assert.deepEqual([lightest.bg, darkest.ink], [theme.bg, theme.ink]);
    // Towards the ink, which is the lighter colour on OLED
    const toInk = Math.sign(brightness(theme.ink) - brightness(theme.bg));
    assert.ok(toInk * (brightness(darkest.bg) - brightness(theme.bg)) > 0);
    assert.ok(toInk * (brightness(theme.ink) - brightness(lightest.ink)) > 0);
  }
});
