/**
 * Lossless LCD Bitmap Atlas Loader (DES-005 §3.3)
 *
 * Works identically in Browser (via fetch or preloaded JSON) and Node.js (via fs).
 * Decodes bit-packed 1-bit glyphs/tiles and 8-bit 3x annunciator alpha masks into
 * flat Uint8Array buffers for zero-allocation hot-path blitting.
 */

function decodeBase64(b64) {
  if (typeof Buffer !== "undefined") {
    const buf = Buffer.from(b64, "base64");
    return new Uint8Array(buf.buffer, buf.byteOffset, buf.byteLength);
  }
  const bin = atob(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) {
    out[i] = bin.charCodeAt(i);
  }
  return out;
}

export function unpackBits1Bit(b64, width, height) {
  const bytes = decodeBase64(b64);
  const total = width * height;
  const out = new Uint8Array(total);
  for (let i = 0; i < total; i++) {
    out[i] = (bytes[i >> 3] >> (7 - (i & 7))) & 1;
  }
  return out;
}

export function compileLcdAtlas({ annunciatorsJson, menuTilesJson, primaryFontJson, compactFontJson, miniFontJson = null }) {
  const annunciators = new Map();
  for (const [id, spec] of Object.entries(annunciatorsJson.annunciators || {})) {
    annunciators.set(id, {
      id,
      x0: spec.bbox_3x[0],
      y0: spec.bbox_3x[1],
      x1: spec.bbox_3x[2],
      y1: spec.bbox_3x[3],
      width: spec.width_3x,
      height: spec.height_3x,
      alpha: decodeBase64(spec.alpha_b64),
    });
  }

  const menuTiles = new Map();
  for (const [code, spec] of Object.entries(menuTilesJson.tiles || {})) {
    menuTiles.set(code, {
      code,
      labelEn: spec.label_en,
      width: spec.width,
      height: spec.height,
      normal: unpackBits1Bit(spec.normal_b64, spec.width, spec.height),
      selected: unpackBits1Bit(spec.selected_b64, spec.width, spec.height),
    });
  }

  function compileFont(fontJson) {
    if (!fontJson) return null;
    const glyphs = new Map();
    for (const [ch, g] of Object.entries(fontJson.glyphs || {})) {
      glyphs.set(ch, {
        width: g.width,
        height: g.height,
        bits: unpackBits1Bit(g.bits_b64, g.width, g.height),
      });
    }
    return {
      fontId: fontJson.font_id,
      cellWidth: fontJson.cell_width,
      cellHeight: fontJson.cell_height,
      charsPerRow: fontJson.chars_per_row,
      glyphs,
    };
  }

  return {
    annunciators,
    menu: {
      tileWidth: menuTilesJson.tile_width,
      tileHeight: menuTilesJson.tile_height,
      footerY: menuTilesJson.footer_y,
      pages: menuTilesJson.pages,
      tiles: menuTiles,
    },
    fonts: {
      primary: compileFont(primaryFontJson),
      compact: compileFont(compactFontJson),
      mini: compileFont(miniFontJson),
    },
  };
}

/**
 * Browser / Fetch loader given base URL to `casio-fx580vnx-ui-spec/02-extracted-blueprint/lcd-assets/`.
 */
export async function loadLcdAtlasFromUrl(assetsBaseUrl) {
  const base = assetsBaseUrl instanceof URL
    ? assetsBaseUrl
    : new URL(assetsBaseUrl, import.meta.url);
  const files = [
    "annunciators-3x-alpha.json",
    "menu-tiles-1bit.json",
    "font-primary-11x13.json",
    "font-compact-6x9.json",
    "font-mini-6x7.json",
  ];
  const [annunciatorsJson, menuTilesJson, primaryFontJson, compactFontJson, miniFontJson] = await Promise.all(
    files.map(async (name) => {
      const resp = await fetch(new URL(name, base));
      if (!resp.ok) throw new Error(`Failed to fetch LCD asset ${name}: HTTP ${resp.status}`);
      return resp.json();
    })
  );
  return compileLcdAtlas({ annunciatorsJson, menuTilesJson, primaryFontJson, compactFontJson, miniFontJson });
}
