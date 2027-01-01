/**
 * 100% Data-Driven Casio fx-580VN X Authentic Faceplate Renderer.
 * Reads ALL geometry, colors, keycaps, legends, and vector symbols from:
 *   - 02-extracted-blueprint/geometry.json
 *   - 02-extracted-blueprint/palette-and-materials.json
 *   - 02-extracted-blueprint/keycaps-matrix.json
 *   - 02-extracted-blueprint/lcd-layout-tokens.json
 *   - 03-svg-glyphs/key-symbols.svg
 */

import { renderDisplayFrame } from "./lcd-renderer.js";

const SVG_NS = "http://www.w3.org/2000/svg";

function el(tag, attrs = {}, text = null) {
  const node = document.createElementNS(SVG_NS, tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v !== null && v !== undefined) node.setAttribute(k, String(v));
  }
  if (text !== null) node.textContent = text;
  return node;
}

function roundedRectPath(x, y, w, h, rtl, rtr, rbr, rbl) {
  return (
    `M ${(x + rtl).toFixed(2)},${y.toFixed(2)} ` +
    `H ${(x + w - rtr).toFixed(2)} Q ${(x + w).toFixed(2)},${y.toFixed(2)} ${(x + w).toFixed(2)},${(y + rtr).toFixed(2)} ` +
    `V ${(y + h - rbr).toFixed(2)} Q ${(x + w).toFixed(2)},${(y + h).toFixed(2)} ${(x + w - rbr).toFixed(2)},${(y + h).toFixed(2)} ` +
    `H ${(x + rbl).toFixed(2)} Q ${x.toFixed(2)},${(y + h).toFixed(2)} ${x.toFixed(2)},${(y + h - rbl).toFixed(2)} ` +
    `V ${(y + rtl).toFixed(2)} Q ${x.toFixed(2)},${y.toFixed(2)} ${(x + rtl).toFixed(2)},${y.toFixed(2)} Z`
  );
}

function roundedRhombusPath(cx, cy, rx, ry, k) {
  const dx = rx * k;
  const dy = ry * k;
  return (
    `M ${cx.toFixed(2)},${(cy - ry).toFixed(2)} ` +
    `C ${(cx + dx).toFixed(2)},${(cy - ry).toFixed(2)} ${(cx + rx).toFixed(2)},${(cy - dy).toFixed(2)} ${(cx + rx).toFixed(2)},${cy.toFixed(2)} ` +
    `C ${(cx + rx).toFixed(2)},${(cy + dy).toFixed(2)} ${(cx + dx).toFixed(2)},${(cy + ry).toFixed(2)} ${cx.toFixed(2)},${(cy + ry).toFixed(2)} ` +
    `C ${(cx - dx).toFixed(2)},${(cy + ry).toFixed(2)} ${(cx - rx).toFixed(2)},${(cy + dy).toFixed(2)} ${(cx - rx).toFixed(2)},${cy.toFixed(2)} ` +
    `C ${(cx - rx).toFixed(2)},${(cy - dy).toFixed(2)} ${(cx - dx).toFixed(2)},${(cy - ry).toFixed(2)} ${cx.toFixed(2)},${(cy - ry).toFixed(2)} Z`
  );
}

function cornerBracketsPath(cx, yTop, halfW, h) {
  const xl = cx - halfW;
  const xr = cx + halfW;
  const yb = yTop + h;
  return `M ${(xl + 1.65).toFixed(1)},${yTop.toFixed(1)} H ${xl.toFixed(1)} V ${yb.toFixed(1)} M ${(xr - 1.65).toFixed(1)},${yTop.toFixed(1)} H ${xr.toFixed(1)} V ${yb.toFixed(1)}`;
}

// Per-symbol natural bounding layout inside standard keycap & legend zones (in 268x569 ref units)
const FACE_GLYPH_BOX = {
  "glyph-integral": [25.6, 15.6, 3.6, 1.3],
  "glyph-math-x":   [18.8, 15.0, 7.0, 1.4],
  "glyph-frac":     [24.4, 16.4, 3.9, 0.9],
  "glyph-sqrt":     [26.2, 16.0, 3.0, 1.0],
  "glyph-x2":       [24.4, 16.4, 3.9, 0.9],
  "glyph-xpow":     [25.6, 16.4, 3.3, 0.9],
  "glyph-logbase":  [29.8, 15.8, 1.2, 1.2],
  "glyph-dms":      [27.8, 16.0, 2.2, 1.1],
  "glyph-xinv":     [26.2, 16.2, 3.0, 1.0],
  "glyph-sd":       [29.6, 15.8, 1.3, 1.2],
};

const LEGEND_GLYPH_BOX = {
  "glyph-deriv":        [19.8, 12.2, 1.4, -14.6],
  "glyph-sum":          [15.4, 13.6, 1.2, -15.6],
  "glyph-prod":         [15.4, 13.6, 17.2, -15.6],
  "glyph-mixed-frac":   [17.4, 11.8, 0.2, -12.6],
  "glyph-cbrt":         [17.6, 11.4, 0.0, -12.4],
  "glyph-recur":        [14.2, 10.0, 18.2, -11.4],
  "glyph-x3":           [14.4, 10.2, 0.6, -11.6],
  "glyph-nthroot":      [17.6, 11.2, 0.0, -12.2],
  "glyph-10pow":        [16.0, 10.4, 0.0, -11.6],
  "glyph-epow":         [13.6, 10.4, 0.4, -11.6],
  "glyph-xfact":        [14.6, 10.2, 1.4, -11.6],
  "glyph-angle":        [9.8,  8.8,  2.8, -11.0],
  "glyph-eng-left":     [10.2, 9.0,  14.0, -11.0],
  "glyph-mixed-toggle": [23.0, 10.8, -0.8, -12.0],
};

function parseDefsFromSvgText(svgText) {
  const parser = new DOMParser();
  const doc = parser.parseFromString(svgText, "image/svg+xml");
  const defs = doc.querySelector("defs");
  return defs ? Array.from(defs.childNodes) : [];
}

/**
 * Mounts the full authentic Casio fx-580VN X faceplate into `hostElement`.
 * Returns controller API `{ svg, renderLcd, setPressedKey, getKeyElement }`.
 */
export function mountAuthenticFaceplate(hostElement, { geometry, palette, keycaps, lcdTokens, symbolsSvgText, onKeyPress }) {
  const refW = geometry.reference_dimensions_px.width;
  const refH = geometry.reference_dimensions_px.height;
  const inks = Object.fromEntries(
    Object.entries(palette.branding_and_ink_layers).map(([k, v]) => [k, v.hex])
  );
  const keyMetaById = new Map(keycaps.keys.map((k) => [k.key_id, k]));

  const svg = el("svg", {
    xmlns: SVG_NS,
    viewBox: `0 0 ${refW} ${refH}`,
    role: "application",
    "aria-label": "Casio fx-580VN X ClassWiz Emulator",
  });

  // --- Shared <defs> imported directly from 03-svg-glyphs/key-symbols.svg + material gradients ---
  const defs = el("defs");
  for (const node of parseDefsFromSvgText(symbolsSvgText)) {
    defs.append(document.importNode(node, true));
  }

  defs.insertAdjacentHTML(
    "beforeend",
    `
    <filter id="metalBlur" x="-30%" y="-30%" width="160%" height="160%">
      <feGaussianBlur stdDeviation="2.2"/>
    </filter>
    <linearGradient id="shellWhiteGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="${palette.surfaces.outer_shell_white.top_rim_hex}"/>
      <stop offset="90%" stop-color="#E4E3E6"/>
      <stop offset="96%" stop-color="${palette.surfaces.outer_shell_white.bottom_chin_hex}"/>
      <stop offset="100%" stop-color="${palette.surfaces.outer_shell_white.bottom_chin_shadow_hex}"/>
    </linearGradient>
    <linearGradient id="lcdBezelGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="${palette.surfaces.lcd_bezel.top_gloss_hex}"/>
      <stop offset="62%" stop-color="${palette.surfaces.lcd_bezel.inner_frame_hex}"/>
      <stop offset="100%" stop-color="${palette.surfaces.lcd_bezel.bottom_slope_hex}"/>
    </linearGradient>
    <linearGradient id="lcdGlassGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="${palette.surfaces.lcd_stn.background_edge_shadow_hex}"/>
      <stop offset="7%" stop-color="${palette.surfaces.lcd_stn.background_hex}"/>
      <stop offset="93%" stop-color="${palette.surfaces.lcd_stn.background_hex}"/>
      <stop offset="100%" stop-color="#CDDACE"/>
    </linearGradient>
    <linearGradient id="dpTopGrad" x1="0.1" y1="0.1" x2="0.85" y2="0.95">
      <stop offset="0%" stop-color="#F2F4F7"/><stop offset="35%" stop-color="#B6BCC4"/>
      <stop offset="70%" stop-color="#60656E"/><stop offset="100%" stop-color="#353940"/>
    </linearGradient>
    <linearGradient id="dpBotGrad" x1="0.15" y1="0.05" x2="0.75" y2="1">
      <stop offset="0%" stop-color="#3E424A"/><stop offset="45%" stop-color="#8A909A"/>
      <stop offset="80%" stop-color="#DCE0E6"/><stop offset="100%" stop-color="#F5F7FA"/>
    </linearGradient>
    <linearGradient id="dpLeftGrad" x1="0.5" y1="0" x2="0.5" y2="1">
      <stop offset="0%" stop-color="#E6EAF0"/><stop offset="32%" stop-color="#9096A0"/>
      <stop offset="75%" stop-color="#6E747D"/><stop offset="100%" stop-color="#52575F"/>
    </linearGradient>
    <linearGradient id="dpRightGrad" x1="0.15" y1="0.1" x2="0.9" y2="0.9">
      <stop offset="0%" stop-color="#4A4E56"/><stop offset="40%" stop-color="#8A9099"/>
      <stop offset="78%" stop-color="#C2C7CF"/><stop offset="100%" stop-color="#767C85"/>
    </linearGradient>
    <radialGradient id="dpCenterGrad" cx="48%" cy="42%" r="60%">
      <stop offset="0%" stop-color="#1E2024"/><stop offset="100%" stop-color="#0E1013"/>
    </radialGradient>
    <linearGradient id="sciKeyGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="${palette.keycaps.scientific_dark.top_bevel_hex}"/>
      <stop offset="22%" stop-color="${palette.keycaps.scientific_dark.fill_hex}"/>
      <stop offset="86%" stop-color="${palette.keycaps.scientific_dark.fill_hex}"/>
      <stop offset="100%" stop-color="${palette.keycaps.scientific_dark.bottom_bevel_hex}"/>
    </linearGradient>
    <linearGradient id="silverKeyGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="${palette.keycaps.numeric_silver_white.fill_top_hex}"/>
      <stop offset="22%" stop-color="${palette.keycaps.numeric_silver_white.fill_mid_hex}"/>
      <stop offset="84%" stop-color="${palette.keycaps.numeric_silver_white.fill_mid_hex}"/>
      <stop offset="100%" stop-color="${palette.keycaps.numeric_silver_white.fill_bottom_hex}"/>
    </linearGradient>
    <linearGradient id="blueKeyGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="${palette.keycaps.del_ac_royal_blue.fill_top_hex}"/>
      <stop offset="20%" stop-color="${palette.keycaps.del_ac_royal_blue.fill_mid_hex}"/>
      <stop offset="84%" stop-color="${palette.keycaps.del_ac_royal_blue.fill_mid_hex}"/>
      <stop offset="100%" stop-color="${palette.keycaps.del_ac_royal_blue.fill_bottom_hex}"/>
    </linearGradient>
    <clipPath id="clipInnerFace"><path d="${geometry.chassis.inner_faceplate_dark_path}"/></clipPath>
    `
  );
  svg.append(defs);

  // =========================================================================
  // CHASSIS: Pearl-White Outer Cradle + Embossed Y-Carbon Charcoal Faceplate
  // =========================================================================
  svg.append(
    el("path", { d: geometry.chassis.outer_shell_white_path, fill: "url(#shellWhiteGrad)", stroke: "#BDBBC0", "stroke-width": "0.6" }),
    el("path", { d: geometry.chassis.inner_faceplate_dark_path, fill: "#141518", stroke: "#0C0D0F", "stroke-width": "1.2" })
  );
  const carbonLayer = el("g", { "clip-path": "url(#clipInnerFace)" });
  carbonLayer.append(el("rect", { x: 0, y: 0, width: refW, height: refH, fill: "url(#pattern-carbon-y)" }));
  svg.append(carbonLayer);

  // =========================================================================
  // ZONE Z1: Brand Header (CASIO, fx-580VN X, Pink CLASSWIZ) — Zero Solar Panel
  // =========================================================================
  const z1 = geometry.zones.Z1;
  const casioB = z1.elements.brand_casio.px;
  const modelB = z1.elements.model_fx580vnx.px;
  const cwB = z1.elements.brand_classwiz.px;

  const z1Group = el("g", { id: "zone-z1" });
  z1Group.append(
    el("use", { href: "#brand-casio", x: casioB.x, y: casioB.y, width: casioB.w, height: casioB.h, color: inks.brand_casio_white }),
    el("text", {
      x: modelB.x + modelB.w - 2.0,
      y: modelB.y + modelB.h + 0.1,
      "text-anchor": "end",
      fill: inks.brand_fx580vnx_white,
      "font-family": "Arial, Helvetica, sans-serif",
      "font-size": "9.6",
      "font-style": "italic",
      "font-weight": "700",
      "letter-spacing": "0.15",
    }, z1.elements.model_fx580vnx.text),
    el("use", { href: "#brand-classwiz", x: cwB.x, y: cwB.y, width: cwB.w, height: cwB.h, color: inks.brand_classwiz_pink })
  );
  svg.append(z1Group);

  // =========================================================================
  // ZONE Z2: Piano-Black Recessed LCD Bezel & 192x63 STN LCD Screen
  // =========================================================================
  const z2 = geometry.zones.Z2;
  const bz = z2.outer_bezel.px;
  const lip = z2.inner_bevel_lip.px;
  const gl = z2.lcd_glass_viewport.px;
  const dm = z2.active_dot_matrix_area.px;

  const z2Group = el("g", { id: "zone-z2" });
  z2Group.append(
    // Glossy outer bezel
    el("rect", { x: bz.x, y: bz.y, width: bz.w, height: bz.h, rx: bz.rx, ry: bz.ry, fill: "url(#lcdBezelGrad)", stroke: "#3A3C42", "stroke-width": "0.8" }),
    // Bottom-left and bottom-right authentic Casio bezel diagonal specular glints
    el("path", { d: `M ${bz.x + 1.5},${bz.y + bz.h - 9.0} L ${gl.x + 1.5},${gl.y + gl.h - 1.5}`, stroke: palette.surfaces.lcd_bezel.corner_specular_hex, "stroke-width": "1.2", opacity: "0.42" }),
    el("path", { d: `M ${bz.x + bz.w - 1.5},${bz.y + bz.h - 9.0} L ${gl.x + gl.w - 1.5},${gl.y + gl.h - 1.5}`, stroke: palette.surfaces.lcd_bezel.corner_specular_hex, "stroke-width": "1.2", opacity: "0.42" }),
    // Inner recessed bevel lip around LCD glass
    el("rect", { x: lip.x, y: lip.y, width: lip.w, height: lip.h, rx: lip.rx, ry: lip.ry, fill: "#050607" }),
    // STN LCD glass substrate (#D6E5DA)
    el("rect", { x: gl.x, y: gl.y, width: gl.w, height: gl.h, rx: gl.rx, ry: gl.ry, fill: "url(#lcdGlassGrad)", stroke: "#48524C", "stroke-width": "0.6" })
  );

  // Nested 192x63 logical coordinate SVG for crisp pixel-locked LCD content
  const lcdSvg = el("svg", {
    id: "casio-lcd-screen",
    x: dm.x,
    y: dm.y,
    width: dm.w,
    height: dm.h,
    viewBox: `0 0 ${lcdTokens.hardware_matrix.logical_width} ${lcdTokens.hardware_matrix.logical_height}`,
    preserveAspectRatio: "none",
  });
  z2Group.append(lcdSvg);
  svg.append(z2Group);

  const keyElements = new Map();
  function bindKey(node, keyId) {
    node.setAttribute("data-key-id", keyId);
    node.setAttribute("tabindex", "0");
    node.setAttribute("role", "button");
    node.setAttribute("aria-label", keyId.replace("KEY_", ""));
    keyElements.set(keyId, node);

    node.addEventListener("pointerdown", (e) => {
      e.preventDefault();
      node.classList.add("is-pressed");
      if (onKeyPress) onKeyPress(keyId);
    });
    const release = () => node.classList.remove("is-pressed");
    node.addEventListener("pointerup", release);
    node.addEventListener("pointerleave", release);
    node.addEventListener("pointercancel", release);
    node.addEventListener("keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        if (onKeyPress) onKeyPress(keyId);
      }
    });
  }

  // =========================================================================
  // ZONE Z3: 4 Sunburst Round Buttons + Rounded-Rhombus D-Pad + 4 Top Function Keys
  // =========================================================================
  const z3 = geometry.zones.Z3;
  const z3Group = el("g", { id: "zone-z3" });

  // 4 round metallic buttons (SHIFT, ALPHA, MENU, ON)
  const rBtn = z3.round_metallic_buttons;
  const labelY = rBtn.top_label_y_px;
  for (const [kid, pos] of Object.entries(rBtn.keys)) {
    const meta = keyMetaById.get(kid);
    const { cx, cy } = pos;

    // Top printed label(s) — DES-003 R2 crisper sizing (4 metallic round buttons below stay 100% unchanged)
    if (kid === "KEY_MENU") {
      const txt = el("text", { x: cx + 0.4, y: labelY, "text-anchor": "middle", "font-family": "Arial, Helvetica, sans-serif", "font-size": "6.6", "font-weight": "800", "letter-spacing": "0.1" });
      txt.append(
        el("tspan", { fill: inks.ink_main_white }, "MENU"),
        el("tspan", { dx: "1.2", fill: inks.ink_shift_yellow }, "SETUP")
      );
      z3Group.append(txt);
    } else if (meta?.top_legends?.[0]) {
      const leg = meta.top_legends[0];
      z3Group.append(
        el("text", {
          x: cx,
          y: labelY,
          "text-anchor": "middle",
          fill: inks[leg.ink],
          "font-family": "Arial, Helvetica, sans-serif",
          "font-size": "7.0",
          "font-weight": "800",
          "letter-spacing": leg.text === "ON" ? "0.6" : "0.18",
        }, leg.text)
      );
    }

    // Machined metallic sunburst dome button
    const clipId = `clip_round_${kid}`;
    const gKey = el("g", { class: "casio-key" });
    gKey.append(
      el("circle", { class: "key-well", cx, cy, r: 11.8, fill: "#141518", stroke: "#3B3D42", "stroke-width": "0.6" }),
      el("circle", { cx, cy, r: 10.6, fill: "#090A0C" })
    );
    const clip = el("clipPath", { id: clipId });
    clip.append(el("circle", { cx, cy, r: 9.6 }));
    defs.append(clip);

    const cap = el("g", { class: "key-cap-group", "clip-path": `url(#${clipId})` });
    cap.append(
      el("circle", { cx, cy, r: 10.0, fill: "#8B9098" }),
      el("path", { d: `M ${cx},${cy} L ${cx - 14},${cy - 14} L ${cx + 4},${cy - 16} Z`, fill: "#FFFFFF", opacity: "0.92", filter: "url(#metalBlur)" }),
      el("path", { d: `M ${cx},${cy} L ${cx + 14},${cy + 14} L ${cx - 4},${cy + 16} Z`, fill: "#F2F4F8", opacity: "0.88", filter: "url(#metalBlur)" }),
      el("path", { d: `M ${cx},${cy} L ${cx + 14},${cy - 12} L ${cx + 16},${cy + 4} Z`, fill: "#2A2D33", opacity: "0.85", filter: "url(#metalBlur)" }),
      el("path", { d: `M ${cx},${cy} L ${cx - 14},${cy + 12} L ${cx - 16},${cy - 4} Z`, fill: "#26292F", opacity: "0.88", filter: "url(#metalBlur)" }),
      el("circle", { cx, cy, r: 9.4, fill: "none", stroke: "rgba(255,255,255,0.45)", "stroke-width": "0.8" })
    );
    gKey.append(cap);
    bindKey(gKey, kid);
    z3Group.append(gKey);
  }

  // Sculpted 4-petal Rounded-Rhombus Chrome D-Pad (KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT)
  const dp = z3.dpad;
  const { cx: dcx, cy: dcy } = dp.center_px;
  const dpOuterPath = roundedRhombusPath(dcx, dcy, dp.outer_housing_px.rx, dp.outer_housing_px.ry, dp.outer_housing_px.corner_roundness_k);
  const dpWellPath = roundedRhombusPath(dcx, dcy, dp.outer_housing_px.rx - 2.3, dp.outer_housing_px.ry - 1.9, dp.outer_housing_px.corner_roundness_k);
  const dpRingPath = roundedRhombusPath(dcx, dcy, dp.chrome_ring_px.rx, dp.chrome_ring_px.ry, dp.chrome_ring_px.corner_roundness_k);
  const dpCollarPath = roundedRhombusPath(dcx, dcy, dp.inner_dish_px.rx + 1.8, dp.inner_dish_px.ry + 1.6, dp.inner_dish_px.corner_roundness_k);
  const dpDishPath = roundedRhombusPath(dcx, dcy, dp.inner_dish_px.rx, dp.inner_dish_px.ry, dp.inner_dish_px.corner_roundness_k);

  const dpClip = el("clipPath", { id: "clipDpadMain" });
  dpClip.append(el("path", { d: dpRingPath }));
  defs.append(dpClip);

  const dpGroup = el("g", { id: "casio-dpad" });
  dpGroup.append(
    el("path", { d: dpOuterPath, fill: "#181A1E", stroke: "#3F4248", "stroke-width": "0.7" }),
    el("path", { d: dpWellPath, fill: "#0A0B0E" })
  );

  // Diagonal divider endpoints at 46.2 deg
  const diagDx = 27.0;
  const diagDy = 28.2;
  const dpPetals = el("g", { "clip-path": "url(#clipDpadMain)" });

  const pUp = el("polygon", { class: "dpad-petal", points: `${dcx},${dcy} ${dcx - diagDx},${dcy - diagDy} ${dcx + diagDx},${dcy - diagDy}`, fill: "url(#dpTopGrad)" });
  const pDown = el("polygon", { class: "dpad-petal", points: `${dcx},${dcy} ${dcx - diagDx},${dcy + diagDy} ${dcx + diagDx},${dcy + diagDy}`, fill: "url(#dpBotGrad)" });
  const pLeft = el("polygon", { class: "dpad-petal", points: `${dcx},${dcy} ${dcx - diagDx},${dcy - diagDy} ${dcx - 41.5},${dcy - diagDy} ${dcx - 41.5},${dcy + diagDy} ${dcx - diagDx},${dcy + diagDy}`, fill: "url(#dpLeftGrad)" });
  const pRight = el("polygon", { class: "dpad-petal", points: `${dcx},${dcy} ${dcx + diagDx},${dcy - diagDy} ${dcx + 41.5},${dcy - diagDy} ${dcx + 41.5},${dcy + diagDy} ${dcx + diagDx},${dcy + diagDy}`, fill: "url(#dpRightGrad)" });

  bindKey(pUp, "KEY_UP");
  bindKey(pDown, "KEY_DOWN");
  bindKey(pLeft, "KEY_LEFT");
  bindKey(pRight, "KEY_RIGHT");

  dpPetals.append(
    pUp, pDown, pLeft, pRight,
    el("line", { x1: dcx - diagDx, y1: dcy - diagDy, x2: dcx + diagDx, y2: dcy + diagDy, stroke: "#0B0C0F", "stroke-width": dp.petal_divider_gap_px, "pointer-events": "none" }),
    el("line", { x1: dcx - diagDx, y1: dcy + diagDy, x2: dcx + diagDx, y2: dcy - diagDy, stroke: "#0B0C0F", "stroke-width": dp.petal_divider_gap_px, "pointer-events": "none" })
  );
  dpGroup.append(
    dpPetals,
    el("path", { d: dpRingPath, fill: "none", stroke: "#1E2025", "stroke-width": "1.1", "pointer-events": "none" }),
    el("path", { d: dpCollarPath, fill: "#08090B", "pointer-events": "none" }),
    el("path", { d: dpDishPath, fill: "url(#dpCenterGrad)", stroke: "#26292F", "stroke-width": "0.7", "pointer-events": "none" })
  );
  z3Group.append(dpGroup);

  // Helper to build any dark scientific key (Z3 top-4 + Z4 18 keys)
  function renderDarkSciKey(parentGroup, kid, g, rStd, rExt) {
    const meta = keyMetaById.get(kid);
    const { x, y, w, h, extra_round_corner: ec } = g;
    const r = [rStd, rStd, rStd, rStd];
    if (ec === "top-left") r[0] = rExt;
    else if (ec === "top-right") r[1] = rExt;
    else if (ec === "bottom-right") r[2] = rExt;
    else if (ec === "bottom-left") r[3] = rExt;
    const rw = r.map((v) => v + 1.0);

    // Top legends (outside press group so printed ink on faceplate never moves when pressing key!)
    const legGroup = el("g", { class: "key-legends" });
    for (const leg of meta.top_legends || []) {
      const color = inks[leg.ink];
      if (leg.svg_glyph_id) {
        const [gw, gh, dx, dy] = LEGEND_GLYPH_BOX[leg.svg_glyph_id];
        legGroup.append(el("use", { href: `#${leg.svg_glyph_id}`, x: x + dx, y: y + dy, width: gw, height: gh, color }));
        if (leg.bracket_ink) {
          legGroup.append(el("path", { d: cornerBracketsPath(x + dx + gw / 2, y - 6.1, 6.0, 4.9), fill: "none", stroke: inks[leg.bracket_ink], "stroke-width": "1.35", "stroke-linecap": "square" }));
        }
      } else {
        const txt = leg.text;
        const italic = Boolean(leg.italic_serif);
        let tx, anchor;
        if (leg.align === "center") {
          tx = x + w / 2;
          anchor = "middle";
        } else if (leg.align === "left") {
          if (txt === ",") { tx = x + 5.8; anchor = "middle"; }
          else if (txt === "log") { tx = x + 2.4; anchor = "start"; }
          else if (txt === "SOLVE") { tx = x + 1.9; anchor = "start"; }
          else { tx = x + 0.8; anchor = "start"; }
        } else {
          if (leg.bracket_ink) { tx = x + w - 6.0; anchor = "middle"; }
          else if (["DEC", "HEX", "BIN", "OCT"].includes(txt)) { tx = x + w - 0.3; anchor = "end"; }
          else if (["x", "y", "z", "M", "i"].includes(txt)) { tx = x + w - 4.0; anchor = "middle"; }
          else if (txt === ":") { tx = x + 27.3; anchor = "middle"; }
          else if (txt === "=") { tx = x + w - 2.5; anchor = "end"; }
          else { tx = x + w - 0.8; anchor = "end"; }
        }

        if (txt.endsWith("⁻¹")) {
          const stem = txt.slice(0, -2);
          const tNode = el("text", { x: tx, y: y - 3.6, "text-anchor": anchor, fill: color, "font-family": "Arial, Helvetica, sans-serif", "font-size": "7.0", "font-weight": "800" }, stem);
          tNode.append(el("tspan", { dy: "-2.3", "font-size": "5.0" }, "−1"));
          legGroup.append(tNode);
        } else if (italic) {
          legGroup.append(el("text", {
            x: tx, y: y - 3.4, "text-anchor": anchor, fill: color,
            "font-family": "Georgia, 'Times New Roman', serif", "font-style": "italic", "font-weight": "700",
            "font-size": txt === "i" ? "9.8" : "9.4",
          }, txt));
        } else {
          const fsize = txt === "SOLVE" ? "7.0"
            : (["RECALL", "FACT", "Abs", "log", "M−"].includes(txt) ? "7.0"
              : (["DEC", "HEX", "BIN", "OCT"].includes(txt) ? "6.9"
                : (["A", "B", "C", "D", "E", "F", "M", "÷R"].includes(txt) ? "7.8"
                  : (txt === "=" ? "8.6" : (txt === ":" ? "9.4" : "9.0")))));
          const yLeg = txt === ":" ? y - 4.4 : (txt === "," ? y - 3.8 : (leg.bracket_ink ? y - 4.4 : y - 3.6));
          legGroup.append(el("text", {
            x: tx, y: yLeg, "text-anchor": anchor, fill: color,
            "font-family": "Arial, Helvetica, sans-serif", "font-size": fsize, "font-weight": "800",
          }, txt));
        }

        if (leg.bracket_ink) {
          legGroup.append(el("path", { d: cornerBracketsPath(tx, y - 6.0, 5.7, 4.8), fill: "none", stroke: inks[leg.bracket_ink], "stroke-width": "1.35", "stroke-linecap": "square" }));
        }
      }
    }
    parentGroup.append(legGroup);

    // Interactive key well + cap
    const gKey = el("g", { class: "casio-key" });
    gKey.append(el("path", { class: "key-well", d: roundedRectPath(x - 1.2, y - 1.2, w + 2.4, h + 2.4, ...rw), fill: "#0D0E10", stroke: "#383B40", "stroke-width": "0.5" }));

    const capGroup = el("g", { class: "key-cap-group" });
    capGroup.append(el("path", { d: roundedRectPath(x, y, w, h, ...r), fill: "url(#sciKeyGrad)", stroke: "#34373D", "stroke-width": "0.65" }));

    if (meta.face_svg_glyph_id) {
      const [gw, gh, dx, dy] = FACE_GLYPH_BOX[meta.face_svg_glyph_id];
      capGroup.append(el("use", { href: `#${meta.face_svg_glyph_id}`, x: x + dx, y: y + dy, width: gw, height: gh, color: "#FFFFFF" }));
    } else if (meta.face_label) {
      const lbl = meta.face_label;
      if (lbl === "(−)") {
        const negT = el("text", { x: x + w / 2, y: y + 12.8, "text-anchor": "middle", fill: "#FFFFFF", "font-family": "Arial, Helvetica, sans-serif", "font-size": "11.2", "font-weight": "800" });
        negT.append(
          el("tspan", {}, "("),
          el("tspan", { dx: "1.3" }, "−"),
          el("tspan", { dx: "1.3" }, ")")
        );
        capGroup.append(negT);
      } else {
        const fsize = ["OPTN", "CALC"].includes(lbl) ? "9.8"
          : (["sin", "cos", "tan", "ln"].includes(lbl) ? "10.6"
            : (["STO", "ENG", "M+"].includes(lbl) ? "10.0" : "12.2"));
        const yOff = ["(", ")"].includes(lbl) ? 13.0 : (["OPTN", "CALC"].includes(lbl) ? 12.7 : 12.8);
        capGroup.append(el("text", { x: x + w / 2, y: y + yOff, "text-anchor": "middle", fill: "#FFFFFF", "font-family": "Arial, Helvetica, sans-serif", "font-size": fsize, "font-weight": "800", "letter-spacing": "0.08" }, lbl));
      }
    }

    gKey.append(capGroup);
    bindKey(gKey, kid);
    parentGroup.append(gKey);
  }

  // Z3 top 4 function keys
  const z3Top = z3.top_function_keys;
  for (const [kid, g] of Object.entries(z3Top.keys)) {
    renderDarkSciKey(z3Group, kid, g, z3Top.standard_radius_px, z3Top.outer_corner_radius_px);
  }
  svg.append(z3Group);

  // =========================================================================
  // ZONE Z4: 18 Scientific Function Keys (6x3 Grid)
  // =========================================================================
  const z4Grid = geometry.zones.Z4.grid_6x3;
  const z4Group = el("g", { id: "zone-z4" });
  for (const [kid, g] of Object.entries(z4Grid.keys)) {
    renderDarkSciKey(z4Group, kid, g, z4Grid.standard_radius_px, z4Grid.outer_bottom_corner_radius_px);
  }
  svg.append(z4Group);

  // =========================================================================
  // ZONE Z5: 20 Numeric & Arithmetic Keys (5x4 Grid)
  // =========================================================================
  const z5Grid = geometry.zones.Z5.grid_5x4;
  const z5Group = el("g", { id: "zone-z5" });
  for (const [kid, g] of Object.entries(z5Grid.keys)) {
    const meta = keyMetaById.get(kid);
    const { x, y, w, h, extra_round_corner: ec } = g;
    const style = meta.keycap_style;
    const r = [z5Grid.standard_radius_px, z5Grid.standard_radius_px, z5Grid.standard_radius_px, z5Grid.standard_radius_px];
    if (ec === "top-left") r[0] = z5Grid.outer_top_corner_radius_px;
    else if (ec === "top-right") r[1] = z5Grid.outer_top_corner_radius_px;
    else if (ec === "bottom-right") r[2] = z5Grid.outer_bottom_corner_radius_px;
    else if (ec === "bottom-left") r[3] = z5Grid.outer_bottom_corner_radius_px;

    const rw = r.map((v) => v + 1.1);
    const ri = r.map((v) => Math.max(1.5, v - 1.2));

    // Top legends (DES-003 R4 crisper sizing & high-contrast inks)
    const legGroup = el("g", { class: "key-legends" });
    for (const leg of meta.top_legends || []) {
      const color = inks[leg.ink];
      if (leg.svg_glyph_id) {
        const gw = 12.8, gh = 8.0;
        legGroup.append(el("use", { href: `#${leg.svg_glyph_id}`, x: x + (w - gw) / 2, y: y - 9.6, width: gw, height: gh, color }));
      } else {
        const txt = leg.text;
        let tx, anchor;
        if (leg.align === "center") { tx = x + w / 2; anchor = "middle"; }
        else if (leg.align === "left") {
          if (txt === "π") { tx = x + 6.5; anchor = "middle"; }
          else if (txt === "%") { tx = x + 5.8; anchor = "middle"; }
          else if (txt === "Ran#") { tx = x - 0.5; anchor = "start"; }
          else { tx = x + 1.0; anchor = "start"; }
        } else {
          if (txt === "e") { tx = x + w - 6.5; anchor = "middle"; }
          else if (["RanInt", "PreAns"].includes(txt)) { tx = x + w + 0.6; anchor = "end"; }
          else { tx = x + w - 0.8; anchor = "end"; }
        }

        if (leg.italic_serif) {
          legGroup.append(el("text", { x: tx, y: y - 3.1, "text-anchor": anchor, fill: color, "font-family": "Georgia, 'Times New Roman', serif", "font-style": "italic", "font-weight": "700", "font-size": "8.6" }, txt));
        } else {
          const fsize = ["Ran#", "RanInt", "PreAns"].includes(txt) ? "6.6"
            : (["CONST", "CONV", "RESET", "INS", "UNDO", "OFF", "nPr", "GCD", "nCr", "LCM", "Pol", "Int", "Rec", "Intg", "Rnd"].includes(txt) ? "7.1" : "8.0");
          legGroup.append(el("text", { x: tx, y: y - 3.1, "text-anchor": anchor, fill: color, "font-family": "Arial, Helvetica, sans-serif", "font-size": fsize, "font-weight": "800", "letter-spacing": "-0.12" }, txt));
        }
      }
    }
    z5Group.append(legGroup);

    // Interactive key well + bright off-white or cobalt-blue cap
    const gKey = el("g", { class: "casio-key" });
    gKey.append(el("path", { class: "key-well", d: roundedRectPath(x - 1.3, y - 1.3, w + 2.6, h + 2.6, ...rw), fill: "#0E1014", stroke: "#363940", "stroke-width": "0.5" }));

    const capGroup = el("g", { class: "key-cap-group" });
    const isBlue = style === "del_ac_royal_blue";
    capGroup.append(
      el("path", { d: roundedRectPath(x, y, w, h, ...r), fill: isBlue ? "url(#blueKeyGrad)" : "url(#silverKeyGrad)", stroke: isBlue ? "#6B97FF" : "#FFFFFF", "stroke-width": "0.7" }),
      el("path", { d: roundedRectPath(x + 1.3, y + 1.3, w - 2.6, h - 2.6, ...ri), fill: "none", stroke: isBlue ? "rgba(255,255,255,0.18)" : "rgba(255,255,255,0.55)", "stroke-width": "0.6" })
    );

    const faceColor = isBlue ? palette.keycaps.del_ac_royal_blue.legend_ink_hex : palette.keycaps.numeric_silver_white.legend_ink_hex;
    if (meta.face_svg_glyph_id) {
      const gid = meta.face_svg_glyph_id;
      if (gid === "glyph-x10x") {
        const gw = 36.2, gh = 21.0;
        capGroup.append(el("use", { href: `#${gid}`, x: x + (w - gw) / 2, y: y + 2.4, width: gw, height: gh, color: faceColor }));
      } else if (["glyph-mul", "glyph-div", "glyph-plus", "glyph-minus", "glyph-eq", "glyph-dot"].includes(gid)) {
        const gw = 21.4, gh = 21.4;
        capGroup.append(el("use", { href: `#${gid}`, x: x + (w - gw) / 2, y: y + (h - gh) / 2, width: gw, height: gh, color: faceColor }));
      } else {
        const gw = 20.0, gh = 20.0;
        capGroup.append(el("use", { href: `#${gid}`, x: x + (w - gw) / 2, y: y + (h - gh) / 2, width: gw, height: gh, color: faceColor }));
      }
    } else if (meta.face_label) {
      const lbl = meta.face_label;
      capGroup.append(el("text", {
        x: x + w / 2,
        y: y + 19.0,
        "text-anchor": "middle",
        fill: faceColor,
        "font-family": "Arial, Helvetica, sans-serif",
        "font-size": "14.8",
        "font-weight": "800",
        "letter-spacing": isBlue ? "0.2" : "-0.25",
      }, lbl));
    }

    gKey.append(capGroup);
    bindKey(gKey, kid);
    z5Group.append(gKey);
  }
  svg.append(z5Group);

  hostElement.replaceChildren(svg);

  return {
    svg,
    lcdSvg,
    keyCount: keyElements.size,
    renderLcd(frame, opts = {}) {
      renderDisplayFrame(lcdSvg, frame, lcdTokens, opts);
    },
    flashKey(keyId) {
      const node = keyElements.get(keyId);
      if (!node) return;
      node.classList.add("is-pressed");
      setTimeout(() => node.classList.remove("is-pressed"), 110);
    },
  };
}
