/**
 * Rune Armor keys without lettering: 42 bevelled caps, 4 rune medallions, the D-pad and its gem.
 *
 * Rectangular caps are built once per look (family + variant + cut corner) as <defs> groups at the
 * origin and stamped with <use>, so 42 keys cost 12 drawings. All ids start with "rune-kc-".
 */

import { DPAD } from "./geometry.mjs";
import { el, gradient, n, svgFragment } from "./svg-kit.mjs";

const ID = "rune-kc-";

/** Builds a shared definition the first time `name` is asked for in this <defs>; returns its id. */
function once(defs, name, build) {
  const id = ID + name;
  if (!defs.querySelector(`[id="${id}"]`)) defs.append(build(id));
  return id;
}

const linear = (defs, name, attrs, stops) => `url(#${once(defs, name, (id) => gradient("linear", id, attrs, stops))})`;
const radial = (defs, name, attrs, stops) => `url(#${once(defs, name, (id) => gradient("radial", id, attrs, stops))})`;

/** Evenly spaced gradient stops from "aabbcc ddeeff ...". */
const ramp = (colors) => colors.split(" ").map((c, i, all) => [n(i / (all.length - 1 || 1)), `#${c}`]);

/** Closed polygon path with softened vertices (`radius` = distance cut off along each side). */
function softPolygon(points, radius) {
  const towards = ([ax, ay], [bx, by]) => {
    const len = Math.hypot(bx - ax, by - ay);
    const t = Math.min(radius / len, 0.5);
    return `${n(ax + (bx - ax) * t)},${n(ay + (by - ay) * t)}`;
  };
  return points
    .map((p, i) => {
      const prev = points.at(i - 1);
      const next = points[(i + 1) % points.length];
      return `${i ? "L" : "M"}${towards(p, prev)}Q${n(p[0])},${n(p[1])} ${towards(p, next)}`;
    })
    .join("") + "Z";
}

// ---------------------------------------------------------------------------------------------
// Rectangular caps
// ---------------------------------------------------------------------------------------------

const CORNERS = ["tl", "tr", "br", "bl"];
/** Order of the eight octagon sides, and the axis their shading runs along. */
const SIDES = ["tl", "t", "tr", "r", "br", "b", "bl", "l"];

/** Chamfer sizes: `cap` outline, `panel` inner face, `big` = the special corner of each. */
const FAMILIES = {
  sci: { inset: 4, cap: 6, bigCap: 19, bigPanel: 17.2, panel: { tl: 13.2, tr: 4.6, br: 11.2, bl: 5.4 }, lit: 1 },
  num: { inset: 5, cap: 7, bigCap: 21, bigPanel: 18.6, panel: { tl: 14.6, tr: 7.2, br: 12.8, bl: 8.4 }, lit: 1.2 },
};

/**
 * Colours per side, sampled from the artwork. `bevel` is the slope, `edge` the thin line where the
 * slope meets the face. Horizontal sides run left to right, vertical ones top to bottom.
 */
const VARIANTS = {
  teal: {
    well: ["060b11", "03080e"],
    bevel: { tl: "62a5a9 4b8c91", t: "4f9197 4a888f 3a727a 2f626a", tr: "285561 193f4b", r: "19343f 1c3a45 21474f", br: "1d4953 174049", b: "0e1f28 10252e 13303a", bl: "08161e 112a33", l: "3a7078 32636c 264f58" },
    edge: { tl: "76b4b9", t: "5a9ca2 4f9097 356a74 2b5b66", tr: "2a5a66", r: "1b3a46 1c404a 21505a", br: "367078", b: "1c3d46 1d4650 22525b", bl: "1c3d47", l: "468a91 3b727b 2f5d67" },
    face: "1f4f59 1d4650 1b3e4a 17333f 142d39 132b36", shade: 0.22,
  },
  purple: {
    well: ["0b0a17", "070611"],
    bevel: { tl: "a87ccd 865eb0", t: "a486cf 9378bf 7a61a4 64548a", tr: "584a80 383060", r: "322c52 342e55 403660", br: "41366a 382f5c", b: "232037 241f3a 2c2542", bl: "120f22 2c2444", l: "6e5399 634d86 513f72" },
    edge: { tl: "b996d8", t: "9f80c6 8e72b8 6a568f 54467a", tr: "4b4070", r: "3a325c 3a325c 4a3f6c", br: "6c5e8b", b: "3f3658 443a5f 544877", bl: "3c345a", l: "7d62a4 6a528e 57457c" },
    face: "4a3a70 47396b 433763 372f55 302a4e 2e284a", shade: 0.16,
  },
  black: {
    well: ["090d13", "05090d"],
    bevel: { tl: "7a7f80 686c6e", t: "474c4f 44494c 3b3f43", tr: "23272b 24282c", r: "1a1d20 191c1f 1c1f23", br: "202327 1d2024", b: "111518 131619 15181b", bl: "171a1e 121619", l: "3a3e42 35393d 2e3236" },
    edge: { tl: "8d9294", t: "757b7f 6f7579 5c6165", tr: "34383c", r: "35393d 3b3f43 4a4e52", br: "4c5053", b: "262a2d 2f3337 393d40", bl: "23272b", l: "6c7276 5d6266 4b5054" },
    face: "1e2328 20252a 24292d 292d32 2e3236 33373b", shade: 0.06,
  },
  steel: {
    well: ["0a0e14", "060a0e"],
    bevel: { tl: "a9aeb1 9da3a6", t: "868c90 7d8387 6f757a", tr: "51555a 4d5156", r: "3c4044 3a3e42 3c4044", br: "3f4449 3c4146", b: "2b2f33 2f3337 33373b", bl: "343a3e 2f3338", l: "6e7377 62676c 585d62" },
    edge: { tl: "c6cacd", t: "b4babd adb3b7 9ca2a6", tr: "6b7075", r: "6b7075 757b7f 858a8e", br: "868b90", b: "4f545a 62686d 757a7f", bl: "4b5055", l: "9aa0a4 868c90 70767b" },
    face: "494e54 4b5056 50555b 575c62 5f646a 666b70", shade: 0.04,
  },
  blue: {
    well: ["071a31", "04152b"],
    bevel: { tl: "6de8f7 60def0", t: "52cdea 3bb4e0 358fcd 2f78b9", tr: "225a9d 205499", r: "1f5194 255c9b 2a7cb6", br: "1f72a8 1c7cae", b: "1d4577 1f4f8a 245a96", bl: "1a3f70 1b4379", l: "4ab0e0 3d93d2 2f75b4" },
    edge: { tl: "a6f5fd", t: "96f2ff 7ceaff 6ed6fd 64bcf7", tr: "3a7cc0", r: "3272b3 4898d6 62dcfb", br: "66e6ff", b: "2f609f 3f9bd6 4cd0f2", bl: "2c5c9a", l: "88e6ff 6ac8f6 4a93d2" },
    face: "235495 225696 245ca2 2867ac 2a6bb0 2b6db2", shade: 0,
    glow: { at: [0.86, 0.96], r: 0.74, color: "2cb4e2" }, tint: "2f72b8",
  },
  red: {
    well: ["24101a", "1a0b12"],
    bevel: { tl: "fb9393 f58486", t: "ec6672 cf515f ab3a48", tr: "8c2c3a 872737", r: "84232e 89242f a42a35", br: "9a2738 9b2a36", b: "5f1c2c 6e1f2c 7a222f", bl: "651b2b 6a1a2d", l: "cb4156 b2374b 98293d" },
    edge: { tl: "fec8cb", t: "ffaab5 ff9aa8 e9707f", tr: "c85765", r: "b23c49 cf4b59 f6646f", br: "f46d77", b: "7e2738 bf4651 e25566", bl: "7a2534", l: "ffa5b7 f98a9c d05c70" },
    face: "742133 7a2335 882838 8f2b3b 8d2a3b 84283a", shade: 0,
    glow: { at: [0.84, 0.98], r: 0.74, color: "dc3f54" }, tint: "ab384a",
  },
};

/** The bottom row sits further from the light: same caps, flatter and darker faces. */
VARIANTS.blackLow = { ...VARIANTS.black, face: "1d2227 1f2328 202429 212529 23272b 25292d" };
VARIANTS.steelLow = { ...VARIANTS.steel, face: "484d53 494e54 4b5056 4c5157 4d5257 51565b" };
const LOW_ROW_Y = 1750;

/** Octagon around a w x h box, pulled in by `inset`; two points per corner, clockwise from top left. */
function octagon(w, h, inset, c) {
  const [x0, y0, x1, y1] = [inset, inset, w - inset, h - inset];
  return [
    [x0, y0 + c.tl], [x0 + c.tl, y0], [x1 - c.tr, y0], [x1, y0 + c.tr],
    [x1, y1 - c.br], [x1 - c.br, y1], [x0 + c.bl, y1], [x0, y1 - c.bl],
  ];
}

const chamfers = (base, bigCorner, big) =>
  Object.fromEntries(CORNERS.map((c) => [c, c === bigCorner ? big : base[c] ?? base]));

/** The eight quads between two octagons, painted from a { side: ramp } table. */
function octagonBand(defs, name, outer, inner, colors) {
  return SIDES.map((side, i) => {
    const j = (i + 1) % 8;
    const axis = side === "l" || side === "r" ? { x2: 0, y2: 1 } : side === "tl" || side === "bl" ? { x2: 0.7, y2: 0.7 } : { x2: 1, y2: 0 };
    const fill = colors[side].includes(" ") ? linear(defs, `${name}-${side}`, axis, ramp(colors[side])) : `#${colors[side]}`;
    const points = [outer[i], outer[j], inner[j], inner[i]].map((p) => p.map(n).join()).join(" ");
    // A hairline of the same paint hides the antialiasing seam between neighbours.
    return el("polygon", { points, fill, stroke: fill, "stroke-width": 0.35 });
  });
}

/** Face panel fill: horizontal ramp, soft vertical falloff and (DEL / AC) a lit lower right corner. */
function facePanel(defs, k, v, panel) {
  const points = panel.map((p) => p.map(n).join()).join(" ");
  const layer = (fill) => el("polygon", { points, fill });
  const layers = [layer(linear(defs, `face-${k.variant}`, { x1: 0, y1: 0.06, x2: 1, y2: 0 }, ramp(v.face)))];
  if (v.shade) {
    layers.push(layer(linear(defs, `shade-${k.variant}`, { x2: 0, y2: 1 }, [[0, "#9FD0D6", v.shade * 0.35], [0.4, "#000", 0], [1, "#00060A", v.shade]])));
  }
  if (v.glow) {
    const { at: [cx, cy], r, color } = v.glow;
    layers.push(
      layer(linear(defs, `shade-${k.variant}`, { x2: 0, y2: 1 }, [[0, `#${v.tint}`, 0.5], [0.45, `#${v.tint}`, 0.05], [1, `#${v.tint}`, 0]])),
      layer(radial(defs, `glow-${k.variant}`, { cx, cy, r }, [[0, `#${color}`, 0.9], [0.3, `#${color}`, 0.6], [0.65, `#${color}`, 0.22], [1, `#${color}`, 0]])),
    );
  }
  return layers;
}

function buildCap(defs, id, k) {
  const f = FAMILIES[k.family];
  const v = VARIANTS[k.variant];
  const outer = octagon(k.w, k.h, 0, chamfers(f.cap, k.bigCorner, f.bigCap));
  const panelCut = chamfers(f.panel, k.bigCorner, f.bigPanel);
  const rim = octagon(k.w, k.h, f.inset, panelCut);
  const panel = octagon(k.w, k.h, f.inset + f.lit, chamfers(panelCut, null));
  const outline = softPolygon(outer, 4.4);

  const clip = once(defs, `clip-${k.family}-${k.bigCorner ?? "std"}`, (cid) => el("clipPath", { id: cid }, el("path", { d: outline })));
  return el("g", { id },
    el("path", { d: outline, fill: `#${v.bevel.r.split(" ")[1]}` }),
    el("g", { "clip-path": `url(#${clip})` }, octagonBand(defs, `bevel-${k.variant}`, outer, rim, v.bevel)),
    octagonBand(defs, `edge-${k.variant}`, rim, panel, v.edge),
    facePanel(defs, k, v, panel),
  );
}

/** Near-black recess around the cap; its lower right lip catches a faint light. */
function buildWell(defs, id, k) {
  const f = FAMILIES[k.family];
  const pad = 4.8;
  const cut = chamfers(f.cap + 3.4, k.bigCorner, f.bigCap + 3);
  const d = softPolygon(octagon(k.w + 2 * pad, k.h + 2 * pad, 0, cut), 6.5);
  const lip = linear(defs, "well-lip", { x1: 0.1, y1: 0, x2: 0.55, y2: 1 }, [[0, "#3A4350", 0], [0.5, "#3A4350", 0.2], [1, "#424B57", 0.8]]);
  const fill = linear(defs, `well-${k.variant}`, { x2: 0, y2: 1 }, ramp(VARIANTS[k.variant].well.join(" ")));
  return el("g", { id, transform: `translate(${-pad} ${-pad})` },
    el("path", { d, fill: lip, transform: "translate(0.6 0.9)" }),
    el("path", { d, fill: "#0A0F16", opacity: 0.25, transform: "translate(-0.5 -0.6)" }),
    el("path", { d, fill }),
  );
}

const stamp = (id, k) => el("use", { href: `#${id}`, x: k.x, y: k.y });

/** Raised bar under the digit 5. */
function tactileBar() {
  return svgFragment(`
    <path d="M301.5,1621.5H343V1618.5L342,1623.4H302Z" fill="#0B0E11"/>
    <path d="M300,1616.8H341.3L340,1620.9H300Z" fill="#3E4346"/>
    <path d="M300,1616.8H341.3L341,1617.9H300Z" fill="#63686B"/>`);
}

export function renderRectKeycap(defs, keyId, key) {
  const k = key.y > LOW_ROW_Y ? { ...key, variant: `${key.variant}Low` } : key;
  const look = `${k.family}-${k.variant}-${k.bigCorner ?? "std"}`;
  const cap = stamp(once(defs, `cap-${look}`, (id) => buildCap(defs, id, k)), k);
  return {
    well: stamp(once(defs, `recess-${look}`, (id) => buildWell(defs, id, k)), k),
    cap: keyId === "KEY_5" ? el("g", {}, cap, tactileBar()) : cap,
  };
}

// ---------------------------------------------------------------------------------------------
// Round medallions
// ---------------------------------------------------------------------------------------------

/**
 * Each medallion is a colour wheel: 16 sectors clockwise from 3 o'clock on four rings (core, inner,
 * outer, rim), melted together by one shared blur. That gives the cloudy glass look of the artwork.
 * `line` is the bright inner circle, `core` the glow behind the rune, `at` the disc centre the rune coordinates were drawn around.
 */
const WHEEL_RINGS = [[0, 17], [17, 25.5], [25.5, 34.5], [34.5, 46]];
const ROUNDS = {
  gold: {
    at: [160.4, 847], ring: "2c241a", core: "e6ae45", halo: "b58a45", crescent: "86724d", line: "fffabe f6e49c ecc97c ecc97c fbec8e",
    wheel: [
      "d9a951 e6c05f e3b957 cfa13c d1a240 e2af4e dcaf51 d3a74f dfb75f e3c06c e4c168 d9ad57 d9ab4e e0bb65 e2bd69 d8a84c",
      "be9546 cba14f dfba5c c0923b ab8139 ab8236 ab7f3b a1763b b78f4e dbb66d e7cd87 c6a75b a98244 b68b47 a0783c a1763b",
      "be954b dcba5f eeda7c c09943 976e2d 7d5727 7f5c28 79562e 9c7543 d3b371 ecd897 d4b36f 846534 816030 70522c 8f6630",
      "a87e43 dcbc68 e0c26f 9f7e3f 855f2f 664a28 714e24 876135 c09a5b e9d08c f6df9c e2c979 9b7a45 907244 876a3a 836036",
    ],
  },
  crimson: {
    at: [272.6, 847], ring: "2c161b", core: "ee4c5c", halo: "9c3c50", crescent: "7c3947", line: "ffdcd6 fbb0aa ec7a78 ec7a86 ffa6ae",
    wheel: [
      "e05961 e75e66 eb7073 df4f5b d53a4e da4251 d63f48 e14352 e85f6a e97480 e97c84 e75f74 e6566a ec7475 ea676c df4d5f",
      "b43a4e cf4b5c dd5463 c84253 a22e3b 942a38 b23041 b63241 cf5a6a e4848d e89094 cd5265 9a3043 9d2c3e a02d3e 9c293b",
      "b0394b e45871 f58795 cc475d 892535 76222f 862635 8a2937 b33f55 e27e8c eba3a7 d16370 8d2e3b 7b242f 82232e 892432",
      "9d3547 db5065 e76a78 ab394a 851f2f 6a1c2a 80222e 9a3342 cb5f6e e87e8e f18e93 d76b76 9a3a47 842d36 882b35 782832",
    ],
  },
  amber: {
    at: [663.3, 847], ring: "33261a", core: "ffb845", halo: "a8742f", crescent: "866842", line: "fff7c4 fbdc96 f6c47c f6c074 fff0a4",
    wheel: [
      "d99440 e0a848 e8b85a d99440 c87832 c87430 c8742f d0853c dca058 e2b070 e6bc80 dcac70 c08440 b87838 b47434 c08038",
      "c98632 d7993f f3d471 dea85a c87c38 b86a2c b8682c ae6a34 d29758 eaba76 edcc91 dcb684 a87038 a06830 98602a a4672b",
      "ca8a3b eec263 f9e49d d5943b ab6323 a96129 b57131 945a2e be884d e5bc76 f1d796 dbae6f 885b2e 865b2f 825427 965d26",
      "b27e41 dfaf5c e6b969 d29345 a56326 945526 995f2c a57240 ddac61 ecc979 f3d794 d9b577 a27143 8b5f36 906336 8e5e36",
    ],
  },
  cyan: {
    at: [775.8, 847], ring: "0e292b", core: "35c4bb", halo: "1f9797", crescent: "246f72", line: "a8feff 84f2f2 64d6da 6edcdc 84fdfa",
    wheel: [
      "30aaa6 2fb0aa 34b6b0 30b0aa 2eaca8 2ea8a4 32a8a2 38aaa6 3cb0aa 40b2ac 3eb0aa 34a8a4 30aaa8 38b0ac 3ab2ac 34b0ac",
      "1d9294 25aaa8 3ed1c7 27a6a1 1b8188 186f76 1a7c7e 1f747b 399ca0 47bdbc 4ac6c2 3ba7a6 1c777b 1a7a7e 1b757b 18747a",
      "1a8f93 2cc0bd 46e6da 27a4a6 126b75 0f5b64 155c64 19646c 2b999b 45c9c2 63dbd6 43b0af 15676e 14656d 155e67 126970",
      "1f7982 32aeb1 41c8c6 2c9297 1b6974 18525b 165c63 31878a 53c8c4 71e6de 85ece7 4bd0c7 238c95 206d77 18616a 1a5e65",
    ],
  },
};

/** Etched symbols, in artwork coordinates. `soft` parts are the faint small glyphs. */
const RUNES = {
  gold: `
    <g fill="none" stroke="#C07E22" stroke-width="2.4" opacity=".45"><path d="M157.3,826L140,847.5 157.6,867M162.4,826L180.6,847.3 163.4,868"/></g>
    <g fill="#FFF7A0">
      <path d="M157.4,825.8V832.4L145,846.6 157.8,859.6 158,868.4 154.8,864 138.8,847.5 142,844.3 142.5,842.2Z"/>
      <path d="M162,825.8L180.9,847.3 169.5,859.8 163.8,868.8 162.9,859.5 175.3,847.2 162,833Z"/>
      <path d="M159.6,841L161.5,842.2C163.6,843 164.8,845 165,847 164.6,849.8 162.5,851.4 160.2,851.4 157.6,851.2 156.3,849.4 155.9,847.9L154.7,846.7 156.6,844.9C157.2,843.4 158.6,842.6 159.4,842.2Z"/>
    </g>
    <g fill="#FFF0A0">
      <path opacity=".8" d="M140.5,827L142.5,824.3 145.5,826.2 148,823C150.5,824.5 149.5,829.5 147,831.5 144.5,832.3 143,830.5 142.8,828.6Z"/>
      <path opacity=".75" d="M171,828.5L172.7,827 174.3,828.4 177,826 176,828.8 177.6,830 175.3,833 172.5,831.6Z"/>
      <path d="M140.5,868L143.3,864.6 141.8,863.8 144.8,862.6 142.8,861.2 145.5,860 148.3,863.3 145.5,867 144.2,867.8 144.4,865.8Z"/>
    </g>
    <g fill="none" stroke="#FFF0A0" stroke-width="1.3" opacity=".9">
      <path d="M145,823.2C148.5,821 151,824 150,827" stroke-width="1" opacity=".6"/>
      <path d="M169.5,870L177.8,859.5M171.5,865.8L176.8,863M175,864L180,869.3"/>
    </g>`,
  crimson: `
    <g fill="none" stroke="#9A1830" stroke-width="2" opacity=".4"><path d="M269.8,826L253,845.5 269.8,868M276,830L293.5,847 276,866.5"/></g>
    <g fill="#FFE0B4">
      <path fill="#FFDFBC" d="M269.8,825.2V833.8L257.5,847.3 254.2,845.4 253.8,842.5 256,839.5Z"/>
      <path fill="#FFC48C" d="M251.4,847.6L257.6,847.9 269.8,860V868.4Z"/>
      <path fill="#FFC38E" d="M275.9,829.9L278.3,830.4 293.5,847.2 287.2,847.4 275.9,835.3Z"/>
      <path fill="#FFE0A6" d="M287.2,847.6L293.3,847.4 289,852.5 279.5,862.6 275.9,866.4V858.3Z"/>
      <path d="M272.4,840.4L279,847 276.6,848.9 272.4,844.6 269.2,847.4 273.3,851.6 271.6,852.7 265.2,847.3Z"/>
    </g>
    <g fill="none" stroke="#FFB0AC" stroke-width="1.3">
      <path opacity=".75" d="M251.5,829L255,826.5 255.8,828.8 254.5,830.6C256,832 260,829 260.8,826 261.2,823.5 259,822.5 257,823.6"/>
      <path stroke="#F8596A" d="M286.3,826.6C284.6,828.6 287,831.4 289.3,831 291,830 290,827.5 286.3,826.6ZM290.5,828.5L294.5,824.5"/>
      <path stroke="#F8596A" d="M251.3,865.6L252.6,867.4 257.4,862.5M255,861.2L256.8,864"/>
      <path opacity=".85" d="M283.8,870.3L286.3,864.5 289.2,861.2 290.5,865.5 283.8,870.3M286.3,865L289.3,867M290.5,868.3L294.5,873"/>
    </g>
    <circle cx="293.3" cy="825.8" r="1.1" fill="#FF8C90"/>`,
  amber: `
    <path d="M642.5,847.2L647.5,844.6V849.2ZM685.5,847.2L679,844.2V849.2Z" fill="#F0A85A" opacity=".8"/>
    <g stroke="#FFEFA0" stroke-width="1.15" stroke-linejoin="round">
      <path d="M664.3,820.3L677.6,834.2V848L674.5,848.5 663.5,836.9Z" fill="url(#${ID}crystal-tr)"/>
      <path d="M648.6,849L653.3,848.8 662.3,861.3 662.5,874.7 660.5,872 650,863.5Z" fill="url(#${ID}crystal-bl)"/>
      <path d="M663.5,837L675,848.3 662.5,861.5 653.5,848.8Z" fill="url(#${ID}crystal-mid)"/>
      <path d="M675,848.3L678.3,848.3 676.9,862.5 662.6,875 662.3,861.5Z" fill="url(#${ID}crystal-br)"/>
      <path d="M664.3,820.3L663.5,837 653,849H648.7L649.3,833.6Z" fill="url(#${ID}crystal-tl)" stroke="#FFFBE6"/>
    </g>
    <path d="M675,848.3L662.3,862V874.6L664.5,868Z" fill="#FFF8A8" opacity=".85"/>
    <g fill="none" stroke="#FFE2A0" stroke-width="1.2">
      <path opacity=".8" d="M642.3,824L647.3,829.2C651,829 652.4,825.5 651,823.8 649.5,822.6 647.5,823 646.5,824.6"/>
      <path opacity=".9" d="M637,862.5L643.5,869.3 648,864.6 646,863.3M644.6,863.5L643.6,862.5 648.5,859.8"/>
    </g>
    <path d="M678.8,828.6L680.4,828 682,822.5 685.2,826.2 681.2,829 680.3,831.8Z" fill="#FFE6B8" opacity=".8"/>`,
  cyan: `
    <g fill="none" stroke="#0C6E74" stroke-width="2.2" opacity=".45"><path d="M776.5,824L757.8,846.8 771,858M793,827L779,839 793.8,847 775.8,870"/></g>
    <g fill="#8CFFFA">
      <path d="M776.7,824V831.3L764.6,846.6 773.6,855.2 770.7,858.2 757.6,846.8Z"/>
      <path d="M778.3,838.8L788.4,831.4 790.2,833.2 784.8,838.5 793.8,847.3 779.6,862 775.7,870 774.9,869.8 775,860.6 787,847.4Z"/>
      <path d="M775.8,842.5C777,842.7 779.3,845.5 779.3,846.4 779,848 777,850 775.8,850 774.4,849.6 772,847.3 771.9,846.5 772.2,845 774.5,842.6 775.8,842.5Z"/>
      <circle cx="791.6" cy="830.4" r="3.4"/>
    </g>
    <g fill="#62EEE4">
      <path d="M760,859.6L763.3,856.9C765.5,858 766.3,860 765,862.4 763.5,864.4 761.5,864 760.4,861.4L758.4,861.6C758,864 756.3,864 755.8,862 756,859.4 757.5,858.6 760,859.6Z"/>
      <circle cx="790.7" cy="862.3" r="1.5"/>
    </g>
    <g fill="none" stroke="#7CF6F0" stroke-width="1.2">
      <path opacity=".55" d="M794.5,828L799,826.2 796.6,822.6"/>
      <path opacity=".75" d="M752.5,829L756,825.3 760.5,828C762.5,826.6 762,824 765,823.4M759.3,828.6C759,832.5 763.5,832 766,826.6"/>
      <path opacity=".6" d="M785.5,868.8L787,863.5 792,867 797.5,871.5M787.5,866.5L786,869"/>
      <path opacity=".25" d="M752.5,864L757.5,869"/>
    </g>`,
};

const CRYSTAL = { tl: "FFFDF0 FFF4DC FFE6C4", tr: "D89436 EE9E32", bl: "E0842A F0B43A", mid: "F2B440 F6DA5C FFF08A", br: "FFF08C F6C83C" };

/** Ring sector as a path, `i` counted clockwise from 3 o'clock. */
function sector(i, [r0, r1]) {
  const at = (r, a) => `${n(r * Math.cos(a))},${n(r * Math.sin(a))}`;
  const [a0, a1] = [i, i + 1.06].map((s) => (s * Math.PI) / 8);
  return `M${at(r0, a0)}L${at(r1, a0)}A${r1},${r1} 0 0 1 ${at(r1, a1)}L${at(r0, a1)}Z`;
}

/** The only filter in this module: a small blur shared by the four discs and the gem aura. */
const buildMelt = (id) =>
  el("filter", { id, x: "-15%", y: "-15%", width: "130%", height: "130%", "color-interpolation-filters": "sRGB" }, el("feGaussianBlur", { stdDeviation: 1.6 }));

/** Tilted diagonal ramp used by everything that is lit from the upper left. */
const LIT = { x1: 0.15, y1: 0.12, x2: 0.88, y2: 0.86 };

export function renderRoundKeycap(defs, keyId, k) {
  const c = ROUNDS[k.variant];
  const scale = k.r / 39.5;
  const centred = { transform: `translate(${k.cx} ${k.cy}) scale(${n(scale)})` };

  once(defs, "melt", buildMelt);
  once(defs, "disc", (id) => el("clipPath", { id }, el("circle", { r: 39.1 })));
  if (k.variant === "amber") {
    for (const [name, colors] of Object.entries(CRYSTAL)) linear(defs, `crystal-${name}`, { x1: 0.3, y1: 0, x2: 0.6, y2: 1 }, ramp(colors));
  }

  const halo = radial(defs, `halo-${k.variant}`, {}, [[0.71, `#${c.halo}`, 0.42], [0.78, `#${c.halo}`, 0.18], [0.88, `#${c.halo}`, 0.05], [1, `#${c.halo}`, 0]]);
  const crescent = linear(defs, `crescent-${k.variant}`, { x1: 0.3, y1: 0.25, x2: 0.85, y2: 0.85 }, [[0, `#${c.crescent}`, 0], [0.55, `#${c.crescent}`, 0.2], [0.9, `#${c.crescent}`, 0.8]]);
  const core = radial(defs, `core-${k.variant}`, {}, [[0, `#${c.core}`, 0.4], [0.6, `#${c.core}`, 0.22], [1, `#${c.core}`, 0]]);
  const dish = radial(defs, `dish-${k.variant}`, {}, [[0.6, `#${c.ring}`, 0], [0.84, `#${c.ring}`, 0.16], [0.87, `#${c.ring}`, 0], [0.94, `#${c.ring}`, 0], [1, `#${c.ring}`, 0.2]]);
  const spark = radial(defs, `spark-${k.variant}`, {}, [[0, `#${c.line.split(" ")[0]}`, 0.5], [0.5, `#${c.line.split(" ")[0]}`, 0.16], [1, `#${c.line.split(" ")[0]}`, 0]]);
  const line = linear(defs, `line-${k.variant}`, LIT, ramp(c.line));

  const wheel = c.wheel.flatMap((colors, ring) =>
    colors.split(" ").map((color, i) => el("path", { d: sector(i, WHEEL_RINGS[ring]), fill: `#${color}` })));

  return {
    well: el("g", centred,
      el("circle", { r: 60, fill: halo }),
      el("circle", { cx: 0.8, cy: 0.9, r: 44.3, fill: crescent }),
      el("circle", { r: 43.1, fill: `#${c.ring}` })),
    cap: el("g", {},
      el("g", centred,
        el("circle", { r: 39.1, fill: `#${c.wheel[3].split(" ")[4]}` }),
        el("g", { "clip-path": `url(#${ID}disc)` },
          el("g", { filter: `url(#${ID}melt)` }, wheel),
          el("circle", { cx: 18, cy: 22, r: 13, fill: spark }),
          el("circle", { cx: -24, cy: -24, r: 14, fill: spark })),
        el("circle", { r: 24, fill: core }),
        el("circle", { r: 39.1, fill: dish }),
        el("circle", { r: 34.2, fill: "none", stroke: line, "stroke-width": 1.05 })),
      svgFragment(RUNES[k.variant], "g", { transform: `translate(${n(k.cx - c.at[0])} ${n(k.cy - c.at[1])})` })),
  };
}

// ---------------------------------------------------------------------------------------------
// D-pad
// ---------------------------------------------------------------------------------------------

const HOUSING = "M467.5,786C480,786 489,789 499,794.5L573,838.5C595,853 606,873 606,896.5C606,917 598,934 582,945L497,1000.5C486,1007 478,1010.3 467.5,1010.3C455,1010.3 446,1007 436,1000L352,941.5C338,930 330.5,914 330.5,896.5C330.5,875 341,856 360,844L438,796C448,789.5 456,786 467.5,786Z";
const HOUSING_FLOOR = "M467.5,800L560,850 594,897 556,946 467.5,1000 380,946 342,897 378,850Z";

/**
 * Petal artwork. `body` is the silhouette painted with the outer bevel, `facets` are the other
 * slopes, `face` the top panel. Ramps follow `axis`: x = left to right, y = top to bottom.
 */
const PETALS = {
  KEY_UP: {
    axis: "x",
    body: "M405.4,828.2C406,826.3 408,824.3 411,822.4L444,801.5C452,797.3 460,796 467.5,796C475,796 483,797.8 490,801.5L525.5,822.6C530.5,825.8 531.7,829 529,832L499.5,863.3C498,865.3 496.5,865.5 494,864.3L475,854.2C470,852 465,852 461,854.2L441,864.5C439,865.5 437.5,865.2 436,863.7L407,833C405.2,831 404.8,829.8 405.4,828.2Z",
    rim: "f6e3ac f7eabb f4e4ae f0d69e d0ae71 a58052 9f815a 9b7f57 937a4c",
    facets: [
      ["404,829.5 413.5,831.5 434.5,854.5 439.5,866 434,866", "715936 7e6545 857157"],
      ["531,829 524.3,831 501.3,854.7 496.5,866 501,866", "7c6442 6f5535 5f4b2e"],
    ],
    inner: ["M434.5,854.5L459,843C465,840.8 471,840.8 478,843.5L501.3,854.7 496.5,866 475,854.2C470,852 465,852 461,854.2L439.5,866Z", [[0, "#6A7A70"], [0.12, "#598081"], [0.3, "#4B919E"], [0.42, "#579E9F"], [0.45, "#5F6F6A"], [0.5, "#5B5951"], [0.75, "#63584A"], [1, "#75603F"]]],
    face: "M413.5,831.5L448,809.5C455,805 461,802.8 468,802.8C475,802.8 481,804.5 487,808L524.3,831 501.3,854.7 478,843.5C471,840.8 465,840.8 459,843L434.5,854.5Z",
    faceRamp: "c1a76e c2a874 bfa16a b4935e a98254 8f704d 826544 755d40 735b3e 765b3e",
    lineRamp: "fff6d8 fff0cc f6dfae e0bd88 d9b480 dcb984",
    inEdge: ["M440,864.3L461,854.1C465,852 470,852 475,854.1L495.5,864.5", "8fd0cf 78c4cc 8f9d9a a39a8c"],
    arrow: "467.8,813.8 484.3,833.2 451,833.6",
    glow: [467.5, 828],
  },
  KEY_DOWN: {
    axis: "x",
    body: "M406,967.3C405.3,964.8 406.3,962.6 408,960.9L437,931C438.5,929.6 440.5,929.5 442.5,930.6L460,939.6C465,941.8 470.5,941.8 475,939.8L494,930.4C496,929.4 497.5,929.8 499,931.3L529,962.5C530.8,964.6 530.3,967.6 527.5,969.6C518,976 500,986 488,992.5C480,996.7 475,998.7 467.5,998.7C460,998.7 453,997.2 446,993.5L410,972C407.5,970.5 406.5,969.2 406,967.3Z",
    rim: "5b432b 5a422a 564020 664f30 5f462d 64482c 755835 907044 826238 6d5436",
    facets: [
      ["404,965.5 408,960 438,929 441.8,930 434.5,941.2 413,964.5", "bca472 c5a87c d9be8d"],
      ["531,965.5 524,964 501,940.3 495.6,929 500,929", "a08a67 8c7457 7a6142"],
    ],
    inner: ["M434.5,941.2L441.8,930 460,939.6C465,941.8 470.5,941.8 475,939.8L495.6,929 501,940.3 478,951.5C471,955 464,955 457,951.5Z", [[0, "#8A7656"], [0.25, "#7D6C54"], [0.38, "#A28A62"], [0.5, "#C6AE7C"], [0.6, "#E9D49F"], [0.75, "#F2E4B0"], [1, "#FBEDC4"]]],
    face: "M413,964.5L434.5,941.2 457,951.5C464,955 471,955 478,951.5L501,940.3 524,964 488,986C480,991 474,992 467.5,992C460,992 453,990 446,985.5Z",
    faceRamp: "927350 8a6c47 886946 8c6c48 a07c4d b6935c c5a66d ceb076 d6b97f dcc288",
    lineRamp: "c9a374 c59f6e cba674 d8b47e e0c088 f0d59c f6e0ac",
    inEdge: ["M441,930.6L460,939.9C465,942 470.5,942 475,940L495,930", "b9a37c c0aa80 e8d5a4 fff4d2"],
    lit: "M441.5,930.6L434.5,941.2 413,964.6 407.5,965",
    arrow: "451.8,962.8 484.3,962.8 467.8,982.2",
    glow: [467.5, 968],
  },
  KEY_LEFT: {
    axis: "y",
    body: "M380.5,844.9C382,843.3 384.5,843.3 386.3,844.8L416.5,873.5C417.8,875 417.6,876.5 416.5,878C413,884 409,890 409,897.5C409,905 413,911 416.8,917.5C417.6,919 417.4,920 416.3,921L388,950C386,952 383,952 380.5,950.5L357,934.5C348,927 342,912 342,897C342,882 347,869 358,861C365,856 374,849.5 380.5,844.9Z",
    rim: "f6e0a4 efe4b3 f3e8c0 f0e2b2 dec68e b49561 8f734d 6a502d 5e462d 5c462b",
    facets: [
      ["383.5,842 419,874.5 417.6,876.6 406.8,872.5 385.5,850.5", "a08659 8a7350 a58a5c"],
      ["383.5,953 419,920 417,918.6 407.8,921.5 385.5,945.5", "635035 6b5330 70562f"],
    ],
    inner: ["M406.8,872.5L417.6,876.6C413,884 409,890 409,897.5C409,905 413,911 417,918.6L407.8,921.5C401,914 396.3,906 396.3,897.5C396.3,888 400,881 406.8,872.5Z", [[0, "#627568"], [0.25, "#6B8279"], [0.5, "#729087"], [0.54, "#75664E"], [0.75, "#8A6E4A"], [1, "#A9895F"]]],
    face: "M385.5,850.5L406.8,872.5C400,881 396.3,888 396.3,897.5C396.3,906 401,914 407.8,921.5L385.5,945.5 365,930.5C355,921 350,910 350,897C350,885 353.5,875 362,867.5C368,862.5 378,856 385.5,850.5Z",
    faceRamp: "c4a872 bda26c b69a66 a78858 9c7b50 8c6c47 7e6142 7a5c3e 866944 93784d",
    lineRamp: "fff3d0 fff4d2 f8e6ba e6c898 dcb888 d8b284 e0bc8a",
    inEdge: null,
    arrow: "382.4,881.7 382.4,914.2 362.3,897.6",
    glow: [376, 898],
  },
  KEY_RIGHT: {
    axis: "y",
    body: "M547.3,845C549,843.2 552,843.2 554.5,844.8L582,864C591,872 594.4,884 594.4,897.5C594.4,911 590,923 580,931L555,950.3C553,952 550,952 548,950.3L518.5,920C517.5,918.7 517.6,917.7 518.6,916C523,910 527.3,904 527.3,897.5C527.3,890 523.5,883.5 519,877.5C518,876 518.3,875 519.5,873.8Z",
    rim: "a88b60 957d53 8a7050 8a7050 8f744e 876a41 6f5639 6b5236 684f33 705534",
    facets: [
      ["550.5,842 517,874.8 519,876.8 528.8,872.5 550,850.5", "cab37e b8a06e ad9564"],
      ["550.5,953 516,920 518,918.2 529.5,921.5 550,946.5", "6b5939 66543c 5c4a36"],
    ],
    inner: ["M528.8,872.5L519,876.8C523.5,883.5 527.3,890 527.3,897.5C527.3,904 523,910 518,918.2L529.5,921.5C536,914 540,906 540,897.5C540,888 535.5,880 528.8,872.5Z", [[0, "#6B5A3E"], [0.25, "#776343"], [0.48, "#876E4D"], [0.52, "#C6AF7B"], [0.75, "#DAC186"], [1, "#F4DCA6"]]],
    face: "M550,850.5L576,868.5C584,876 587.5,886 587.5,897.5C587.5,909 584,917 577,923L550,946.5 529.5,921.5C536,914 540,906 540,897.5C540,888 535.5,880 528.8,872.5Z",
    faceRamp: "7d6543 816644 826643 866845 94744a aa8a58 bd9e68 cbad74 d6b87f dec48c",
    lineRamp: "eccb98 dcb988 d8b684 e2c692 f0d9a8 ecd4a0 e8cc96",
    inEdge: null,
    lit: "M519,876L528.8,872.3 549.8,850.6",
    arrow: "553.9,882 553.9,913.8 573.5,897.6",
    glow: [560, 898],
  },
};

/** Slightly tilted so broad ramps read as brushed metal, not as stripes. */
const AXES = { x: { x1: 0, y1: 0, x2: 1, y2: 0.18 }, y: { x1: 0, y1: 0, x2: 0.12, y2: 1 } };

const STRAIGHT = { x: { x2: 1, y2: 0 }, y: { x2: 0, y2: 1 } };

function buildPetal(defs, keyId) {
  const p = PETALS[keyId];
  const name = keyId.slice(4).toLowerCase();
  const axis = AXES[p.axis];
  const cross = AXES[p.axis === "x" ? "y" : "x"];
  const paint = (part, stops, dir = axis) => linear(defs, `${name}-${part}`, dir, typeof stops === "string" ? ramp(stops) : stops);
  const clip = once(defs, `${name}-clip`, (id) => el("clipPath", { id }, el("path", { d: p.body })));
  const ember = radial(defs, "arrow-glow", {}, [[0, "#CC882E", 0.5], [0.5, "#C4832E", 0.28], [0.75, "#BC802F", 0.12], [1, "#B87A2C", 0]]);
  const arrowFill = linear(defs, "arrow", AXES.y, ramp("fff0b4 fde69f fbdb92"));

  return el("g", {},
    el("path", { d: p.body, fill: paint("rim", p.rim) }),
    el("g", { "clip-path": `url(#${clip})` },
      p.facets.map(([points, colors], i) => el("polygon", { points, fill: paint(`facet${i}`, colors, cross) })),
      el("path", { d: p.inner[0], fill: paint("inner", p.inner[1], STRAIGHT[p.axis]) }),
      p.inEdge && el("path", { d: p.inEdge[0], fill: "none", stroke: paint("in-edge", p.inEdge[1]), "stroke-width": 1 })),
    el("path", { d: p.face, fill: paint("face", p.faceRamp) }),
    el("ellipse", { cx: p.glow[0], cy: p.glow[1], rx: p.axis === "x" ? 24 : 21, ry: p.axis === "x" ? 16 : 24, fill: ember }),
    el("path", { d: p.face, fill: "none", stroke: paint("line", p.lineRamp), "stroke-width": 1, "stroke-linejoin": "round", opacity: 0.9 }),
    p.lit && el("path", { d: p.lit, fill: "none", stroke: "#FFF0C6", "stroke-width": 1.7, "stroke-linejoin": "round" }),
    el("polygon", { points: p.arrow, fill: arrowFill, stroke: "#FFEDB0", "stroke-width": 0.6, "stroke-linejoin": "round" }),
  );
}

/** Dark diamond housing: shaded ring, lighter channel floor, lit lower lip, blue spill from the gem. */
function buildHousing(defs) {
  const rim = linear(defs, "housing-rim", { x1: 0.2, y1: 0.1, x2: 0.75, y2: 0.9 }, ramp("29292b 1c1f25 141922 1a1f2a 232936"));
  const floor = linear(defs, "housing-floor", { x1: 0.3, y1: 0, x2: 0.6, y2: 1 }, ramp("29303c 262d39 20262f 1b1f29"));
  const lip = linear(defs, "housing-lip", { x1: 0.25, y1: 0.1, x2: 0.7, y2: 0.95 }, [[0, "#3A4250", 0.15], [0.45, "#3A4450", 0.4], [0.68, "#4A525E", 0.85], [1, "#7A838E", 1]]);
  const spill = radial(defs, "gem-spill", {}, [[0, "#2F8FE0", 1], [0.42, "#2468A4", 0.85], [0.62, "#235A8C", 0.5], [1, "#22466C", 0]]);
  const slab = linear(defs, "housing-slab", { x1: 0, y1: 0.8, x2: 1, y2: 0.2 }, [[0, "#565E69"], [0.5, "#707A84"], [1, "#5A636E", 0.5]]);
  const silhouettes = Object.values(PETALS).map((p) => el("path", { d: p.body }));
  return el("g", {},
    el("path", { d: HOUSING, fill: rim, stroke: lip, "stroke-width": 1.7 }),
    el("path", { d: HOUSING_FLOOR, fill: floor, filter: `url(#${once(defs, "melt", buildMelt)})` }),
    el("path", { d: "M533,969.5L549,957.5 561,960 535,977Z", fill: slab }),
    el("g", { fill: "#080B10", stroke: "#080B10", "stroke-width": 7.4, "stroke-linejoin": "round" }, silhouettes),
    el("ellipse", { cx: DPAD.cx, cy: DPAD.cy, rx: 66, ry: 54, fill: spill, "pointer-events": "none" }),
  );
}

/** Sapphire: crown facets between the outer and inner outline, a bright table, glowing edges. */
const GEM = {
  outline: "468.2,867.6 494.3,879.4 505,897.6 494.3,914.4 468.3,927 441.6,914.7 430.4,897.6 441.7,879.6",
  table: "468.2,883 483.3,889.6 491.8,897.5 479.5,907.6 468.6,912.7 455.4,906.8 444.8,896.8 454.2,889.6",
  facets: [
    ["tl", "441.7,879.6 468.2,867.6 468,883 454.2,889.6", "A8E4FA 84C8F2 C8F0FC F4FEFF D4F2FC"],
    ["tr", "468.2,867.6 494.3,879.4 483.3,889.6 468,883", "4A8ADC 3577CE 3C8EDC 56A6EA"],
    ["ur", "494.3,879.4 505,897.6 491.8,897.5 483.3,889.6", "3A86C6 2A7CB8 3C9CCC"],
    ["lr", "505,897.6 494.3,914.4 479.5,907.6 491.8,897.5", "3C9ED0 48AEDA 78D8F2"],
    ["br", "494.3,914.4 468.3,927 468.6,912.7 479.5,907.6", "58C4EC 4AB2E8 6CC6F2 86DCF8"],
    ["bl", "468.3,927 441.6,914.7 455.4,906.8 468.6,912.7", "3AA6EA 2E9CEC 2C94EC 3EB4F0"],
    ["ll", "441.6,914.7 430.4,897.6 444.8,896.8 455.4,906.8", "2A80CC 1C6CBC 2F88CC"],
    ["ul", "430.4,897.6 441.7,879.6 454.2,889.6 444.8,896.8", "9CC8F0 6CAAE8 86B6EC"],
  ],
};

function buildGem(defs) {
  const facets = GEM.facets.map(([name, points, colors]) =>
    el("polygon", { points, fill: linear(defs, `gem-${name}`, { x1: 0.3, y1: 0, x2: 0.55, y2: 1 }, ramp(colors)) }));
  const table = linear(defs, "gem-table", { x1: 0, y1: 0.3, x2: 1, y2: 0.6 }, ramp("44bdec 4acdf2 48dcf4 58eef4 52e4f4 40cfec"));
  const edge = linear(defs, "gem-edge", { x1: 0.2, y1: 0, x2: 0.8, y2: 1 }, ramp("b8fbff a0f0ff 7ce6fa 92f2fc"));
  const flare = radial(defs, "gem-flare", {}, [[0, "#FFF", 1], [0.45, "#FFF", 0.75], [1, "#FFF", 0]]);
  return el("g", { "pointer-events": "none" },
    el("g", { filter: `url(#${once(defs, "melt", buildMelt)})`, fill: "none", "stroke-linejoin": "round" },
      el("polygon", { points: GEM.outline, stroke: "#2A80C0", "stroke-width": 13, opacity: 0.42 })),
    el("polygon", { points: GEM.outline, fill: "none", stroke: "#0B4C80", "stroke-width": 6, "stroke-linejoin": "round", opacity: 0.55 }),
    el("polygon", { points: GEM.outline, fill: "none", stroke: "#35B4EE", "stroke-width": 2.6, "stroke-linejoin": "round", opacity: 0.4 }),
    facets,
    svgFragment(`
      <path d="M441.7,879.6L454.2,889.6 444.8,896.8Z" fill="#DCE6F8" opacity=".5"/>
      <path d="M494.3,879.4L487.3,887.3 479,884Z" fill="#7CC0F2" opacity=".55"/>
      <path d="M455.4,906.8L468.3,927V912.7Z" fill="#58CCF2" opacity=".5"/>`),
    el("polygon", { points: GEM.table, fill: table }),
    svgFragment(`
      <path d="M468.2,883L483.3,889.6 468.5,895Z" fill="#7CFFFA" opacity=".55"/>
      <path d="M468.4,904L491.8,897.5 479.5,907.6 468.6,912.7Z" fill="#5CF4F6" opacity=".45"/>
      <path d="M454.2,889.6L468.4,895V904L444.8,896.8Z" fill="#3CC4EE" opacity=".35"/>
      <g fill="none" stroke="#7CF8FC" stroke-linecap="round">
        <path d="M468.3,883.5V912M468.5,895L478,890.4M469,904L474,901" stroke-width=".8" opacity=".6"/>
        <path d="M443,913.2C447,909.5 451,909 456,907.4M456.5,909C461,913.5 465,919 467.6,925.5M480.5,907.8L488,909.4 493.5,913.6" stroke-width="1" opacity=".6"/>
        <path d="M468.5,913V926.4" stroke-width="1.7" stroke="#8CF0FC"/>
        <path d="M468,868.5C468,876 467.8,880 464,883.3" stroke-width="1.1" stroke="#D8FBFF"/>
        <path d="M431.5,897.5L444.8,896.9" stroke-width="1.3" stroke="#B4DCFF"/>
        <path d="M492,897.5L504,897.7M493.6,880.4L487.5,887.2 484,889.5" stroke-width="1" opacity=".65"/>
      </g>`),
    el("ellipse", { cx: 455, cy: 884.5, rx: 9, ry: 4.6, transform: "rotate(-14 455 884.5)", fill: flare }),
    el("polygon", { points: GEM.table, fill: "none", stroke: "#74FAFC", "stroke-width": 1, "stroke-linejoin": "round" }),
    el("polygon", { points: GEM.outline, fill: "none", stroke: edge, "stroke-width": 1.2, "stroke-linejoin": "round" }),
  );
}

export function renderDpad(defs) {
  return {
    well: buildHousing(defs),
    petals: Object.fromEntries(DPAD.keys.map((keyId) => [keyId, buildPetal(defs, keyId)])),
    gem: buildGem(defs),
  };
}
