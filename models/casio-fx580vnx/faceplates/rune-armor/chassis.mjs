/**
 * Rune Armor chassis: everything that is not a key, a legend or a brand word.
 *
 * The body is mirror symmetric about x = 467.5, so most parts are authored once in left-half
 * coordinates and painted twice by `both()`. The artwork is lit from the top left, hence each
 * part gets a side flag ("l" | "r") and picks its tones with `pick(side, left, right)`.
 */

import { LCD } from "./geometry.mjs";
import { gradient, svgFragment } from "./svg-kit.mjs";

const AXIS = 467.5;
/** For strokes that meet their mirrored twin on the axis. */
const JOIN = { "stroke-linecap": "square" };
const ID = "rune-ch-";

/* ---------- markup helpers ---------- */

const attrs = (extra) => Object.entries(extra).map(([k, v]) => ` ${k}="${v}"`).join("");
/** Filled polygon; points is an "x,y x,y" string. */
const poly = (points, fill, extra = {}) => `<polygon points="${points}" fill="${fill}"${attrs(extra)}/>`;
/** Filled path. */
const shape = (d, fill, extra = {}) => `<path d="${d}" fill="${fill}"${attrs(extra)}/>`;
/** Open stroked path. */
const line = (d, stroke, width = 1.5, extra = {}) =>
  `<path d="${d}" fill="none" stroke="${stroke}" stroke-width="${width}"${attrs(extra)}/>`;
const group = (markup, extra = {}) => `<g${attrs(extra)}>${markup}</g>`;

const mirrorX = (markup) => group(markup, { transform: `matrix(-1 0 0 1 ${2 * AXIS} 0)` });
/** Paints both halves; the left one overlaps the axis by a hair so no antialiasing seam shows. */
const both = (draw) => draw("l").replaceAll("467.5", "468.2") + mirrorX(draw("r"));
/** Covers the hairline left on the axis where stacked antialiased edges meet. */
const axisPatch = (y0, y1, fill) => shape(`M464 ${y0}H471V${y1}H464Z`, fill);
const pick = (side, left, right) => (side === "l" ? left : right);

/** Gradient / filter factory bound to <defs>; every paint is in user space and returns url(#...). */
function createPaints(defs) {
  const add = (kind, name, geo, stops) => {
    defs.append(gradient(kind, ID + name, { gradientUnits: "userSpaceOnUse", ...geo }, stops));
    return `url(#${ID}${name})`;
  };
  return {
    linear: (name, [x1, y1, x2, y2], stops) => add("linear", name, { x1, y1, x2, y2 }, stops),
    radial: (name, [cx, cy, r], stops, transform) =>
      add("radial", name, { cx, cy, r, gradientTransform: transform }, stops),
    blur: (name, [x, y, width, height], deviation) => {
      defs.append(svgFragment(`<feGaussianBlur stdDeviation="${deviation}"/>`, "filter", {
        id: ID + name, filterUnits: "userSpaceOnUse", x, y, width, height,
        "color-interpolation-filters": "sRGB",
      }));
      return `url(#${ID}${name})`;
    },
    clip: (name, markup) => {
      defs.append(svgFragment(markup, "clipPath", { id: ID + name }));
      return `url(#${ID}${name})`;
    },
  };
}

/* ---------- navy body ---------- */

const BODY = "M140 87L187 83.5L340 74.5L467.5 73L595 74.5L748 83.5L795 87L849 150L880 446V1640L878 1870L812 1942L652 1950Q467 1957 283 1950L123 1942L57 1870L55 1640V446L86 150Z";

function drawBody(p) {
  const base = p.linear("body", [90, 0, 850, 0], [[0, "#4b5b6a"], [0.3, "#3d4b5a"], [0.5, "#323f4e"], [0.72, "#29333f"], [1, "#212935"]]);
  const dusk = p.linear("dusk", [0, 300, 0, 1900], [[0, "#171c27", 0], [0.28, "#171c27", 0.38], [0.5, "#171d28", 0.62], [0.7, "#161c27", 0.8], [1, "#161b25", 0.97]]);
  const shine = p.radial("shine", [0, 0, 1], [[0, "#3a4657", 0.4], [1, "#3a4657", 0]], "matrix(210 0 0 330 860 1740)");
  const warm = p.radial("warm", [0, 0, 1], [[0, "#8a4a2e", 0.34], [0.55, "#6b3c33", 0.13], [1, "#5a3836", 0]], "matrix(190 0 0 42 270 1368)");

  return shape(BODY, "#1f2732") + shape("M143 91L187 87.5H748L792 91L845 160L862 446V1640L855 1865L805 1915H130L80 1865L72 1640V446L90 160Z", base)
    + shape("M72 300H862V1640L855 1865L805 1915H130L80 1865L72 1640Z", dusk)
    + poly("640,1380 862,1380 862,1640 855,1865 805,1915 640,1915", shine)
    + both((s) => drawRail(p, s) + drawHeaderRim(p, s) + drawSidePanels(p, s) + drawLowerPanels(p, s))
    + both(() => `<ellipse cx="270" cy="1368" rx="190" ry="42" fill="${warm}"/>`);
}

/** Steel side rail. */
function drawRail(p, s) {
  const steel = p.linear(`rail-${s}`, [0, 440, 0, 1640], s === "l"
    ? [[0, "#7a7f87"], [0.25, "#7f848b"], [0.55, "#767b83"], [1, "#5c6268"]]
    : [[0, "#5c6167"], [0.4, "#5f646b"], [0.75, "#5a5f66"], [1, "#4f545b"]]);
  const lit = pick(s, "#8d939b", "#70757d");
  return poly("54.5,440 72.5,430 72.5,1640 54.5,1615", pick(s, "#343b45", "#31373f"))
    + poly("58,446 67,435 67,1628 58,1617", steel)
    + line("M65.5 437V1626", lit, 2.6, { opacity: 0.55 })
    + line("M70.3 433V1634", "#262d38", 3.4);
}

/** Bevelled steel strips showing between the gold plates along the top edge. */
function drawHeaderRim(p, s) {
  const plate = pick(s, "#727a84", "#525a65");
  const edge = pick(s, "#8f9cad", "#48535f");
  const step = p.linear(`step-${s}`, [0, 100, 0, 113], [[0, pick(s, "#495969", "#3f4c5b")], [1, pick(s, "#718194", "#5c6b7d")]]);
  return poly("139,85 190,82 236,118.5 146,122", "#171e28")
    + poly("142.5,90 186,86.5 209,104 149,108.5", plate)
    + poly("150,111 216,107 231,119 190,120.5 149,124.5 143,120", pick(s, "#707c89", "#3b4653"))
    + poly("143,118 149,124.5 105,169 101.5,180 92.5,171", pick(s, "#687684", "#2c3643"))
    + poly("149,124.5 105,169 101.5,180 97.5,176 101,167 147,120.5", pick(s, "#8b98a9", "#35404d"))
    + poly("231,119 190,120.5 149,124.5 147,120.5 190,117 228,116", edge)
    // panel between the wing and the centre crest
    + poly("336,73 384,73 467.5,160 467.5,210 380,118", "#171f29")
    + poly("346,77.5 383,76.5 404,98.5 366,98.5", pick(s, "#374655", "#303c4a"))
    + line("M366 98.8H404", pick(s, "#4d5d6d", "#435160"), 1.2)
    + poly("368,100.5 405,100.5 418,113.5 380,113.5", step)
    + poly("380,113.5 417,113.5 436,124.5 467.5,173 467.5,205", pick(s, "#374655", "#25303d"))
    + line("M380 113.2H416L435 124L467.5 174", pick(s, "#6d7d90", "#5d6b7e"), 1.8, JOIN)
    + line("M378 116L467.5 207.5", "#171e29", 5, JOIN)
    + poly("384,119 424,136 447.5,182 400,142", "#131a24", { opacity: 0.22 })
    + line("M385 120.5L424.5 135.5L449 181.5", "#161d28", 1.7)
    + line("M396 127L423 138L446 181", pick(s, "#56657a", "#4d5b70"), 1.2);
}

/** Panels left and right of the LCD, behind the glow channels. */
function drawSidePanels(p, s) {
  const face = p.linear(`side-${s}`, [0, 270, 0, 520], s === "l"
    ? [[0, "#5b6c7c"], [1, "#4f5e6e"]] : [[0, "#202a35"], [1, "#1e2630"]]);
  const edge = pick(s, "#738294", "#33404c");
  return poly("82,262 87,274 130,322 210,322 210,338 123,338 106,356 106,522 101,521 73,488 73,420 82,412", face)
    + poly("124,320 257,322 268,338 123,339", pick(s, "#4a5665", "#27323d"))
    + line("M123 315V335L109 352", pick(s, "#68798a", "#27323d"), 1.2)
    + line("M74.5 432V489L101.5 518", edge, 2.6, { opacity: 0.75 })
    // channel that carries the gold studs and the lower glow line
    + poly("71,491 103,525 107,540 107,684 130,709 467.5,711 467.5,735 330,742 316,728 121,728 71,674", pick(s, "#26343d", "#1a262e"));
}

/** Bevel lines of the key panels below the LCD. */
function drawLowerPanels(p, s) {
  const edge = p.linear(`edge-${s}`, [0, 670, 0, 1650], s === "l"
    ? [[0, "#6b7b8d"], [0.3, "#5a687a"], [0.65, "#4d5a69"], [1, "#35414d"]]
    : [[0, "#46525f"], [0.3, "#333d4a"], [0.65, "#2f3a46"], [1, "#26303b"]]);
  const lit = p.linear(`facet-${s}`, [90, 690, 110, 850], [[0, pick(s, "#56687a", "#323e4a"), 0.75], [1, pick(s, "#4a5b69", "#2a343f"), 0.35]]);
  return poly("73,677 120,729 92,842 91,806 75,778", lit)
    // recessed notch beside the function keys
    + poly("72.5,780 89,806 89,1172 72.5,1201", pick(s, "#28333d", "#151c26"))
    + line("M73 783L86.5 807V1171L73 1196", pick(s, "#19222d", "#10161e"), 4.5)
    + line("M74.8 678V778L90 806V1173L75 1200V1312L117 1356", edge, 2.8)
    + line("M73 1311L118 1357", "#1a202a", 5)
    + line("M74.8 1646V1424L119 1377", edge, 3.2)
    // dark trough around the bottom guards
    + poly("76,1640 88,1648 92.5,1760 93.5,1850 135,1897.5 300,1904.5 467.5,1908 467.5,1926 240,1922 125,1912 78,1862", "#11161e", { opacity: 0.8 })
    // steel lip along the bottom edge
    + shape("M240 1911L467.5 1917V1954L283 1950.5L270 1950Z", "#171c24")
    + shape("M254 1919Q360 1923.5 467.5 1924V1948.5Q370 1948 280 1946.5Z", pick(s, "#393e46", "#383d46"))
    + shape("M254 1919Q360 1923.5 467.5 1924V1929Q360 1928 258 1924Z", "#585f67")
    + line("M258 1923.7Q360 1928 467.5 1928.6", "#7d848c", 1.3)
    + (s === "r" ? axisPatch(1918, 1924, "#171c24") + axisPatch(1924, 1928, "#585f67") + axisPatch(1929.2, 1948.3, "#393e46") : "");
}

/* ---------- LCD bezel, glass and HUD ---------- */

const { glass } = LCD;
const GLASS = `M${glass.x + 22} 365H${glass.x + glass.w - 21}Q802.5 367 802.5 390V650Q802 673 780 675H156Q134 673 133.5 650V390Q134 367 156 365Z`;

function drawBezel(p) {
  const top = p.linear("bezel-top", [107, 0, 829, 0], [[0, "#1a202c"], [0.3, "#161e27"], [0.5, "#111e27"], [0.75, "#10171f"], [1, "#12171f"]]);
  const left = p.linear("bezel-left", [0, 350, 0, 700], [[0, "#1a212c"], [1, "#1d2731"]]);
  const right = p.linear("bezel-right", [0, 360, 0, 690], [[0, "#37424f"], [0.5, "#3c4755"], [1, "#434f5d"]]);
  const lip = p.linear("bezel-lip", [130, 0, 805, 0], [[0, "#6b7a8a"], [0.25, "#5f6c7c"], [0.5, "#4e5a69"], [0.75, "#404d5d"], [1, "#3e4a58"]]);
  const spec = p.linear("bezel-spec", [793, 693, 819, 670], [[0, "#434f5d"], [0.35, "#838c99"], [0.55, "#a4acb6"], [0.8, "#a1a9b3"], [1, "#717c8b"]]);
  const rim = p.linear("bezel-rim", [0, 365, 0, 677], [[0, "#2c3b48"], [0.3, "#52636f"], [1, "#5d6f7c"]]);
  return shape("M107 364Q108 352 121 342Q128 337.5 140 337.5H795Q808 337.5 815 342Q827 350 828.5 364V682L806 708.5Q467 713 130 708.5L107 683Z", top)
    + shape("M107 362L112 352L146 374L134 400V658L107 683Z", left)
    + shape("M828.5 364L803 388V660L828.5 683Z", right)
    + line("M107 358V683L130 708", "#33424e", 1.6)
    + poly("111,352 121,343 158,368 138,384", "#2a323d", { opacity: 0.6 })
    + shape("M152 676H786L806 708.5Q467 713 130 708.5Z", lip)
    + poly("107,683 134,654 154,676 130,708.5", "#323c47")
    + shape("M781 676L803 654L828.5 682L806 708.5Z", spec)
    + line("M131 707.5Q467 712 805 707.5", p.linear("bezel-sill", [130, 0, 805, 0], [[0, "#8191a1"], [0.5, "#66727f"], [1, "#647080"]]), 2.6)
    + line("M824 353Q827.3 359 827.3 368V680", "#64717e", 1.8, { opacity: 0.8 })
    + shape(GLASS, "none", { stroke: "#21313c", "stroke-width": 5 })
    + line("M804.5 392V657", rim, 2.4)
    + line("M132 600V650Q133 676 157 677.5H785", p.linear("bezel-inlip", [131, 0, 785, 0], [[0, "#2a3843"], [0.05, "#7f92a1"], [1, "#5c6c7c"]]), 2.6)
    + line("M783 676Q800 674 804 657", "#b9c2ca", 1.6);
}

function drawGlass(p) {
  const base = p.linear("glass", [180, 380, 420, 760], [[0, "#294c51"], [0.35, "#1d393f"], [0.7, "#13292f"], [1, "#12272e"]]);
  const sheen = p.linear("glass-dark", [500, 400, 420, 640], [[0, "#11262d", 0.96], [0.45, "#11272e", 0.85], [0.85, "#12282f", 0.1], [1, "#12282f", 0]]);
  const depth = p.linear("glass-depth", [460, 0, 640, 0], [[0, "#11262d", 0], [1, "#11262d", 0.7]]);
  const aura = p.radial("glass-aura", [0, 0, 1], [[0, "#4d858b", 0.5], [1, "#3c6c72", 0]], "matrix(190 0 0 130 160 395)");
  const clip = p.clip("glass-clip", `<path d="${GLASS}"/>`);
  return group(
    shape(GLASS, base)
    + `<rect x="130" y="360" width="250" height="180" fill="${aura}"/>`
    + poly("556,360 810,360 810,680 340,680", sheen)
    + poly("556,360 810,360 810,680 340,680", depth)
    // vignette: the glass sits deep inside the recess
    + shape(GLASS, "none", { stroke: "#04141a", "stroke-width": 17, opacity: 0.92, filter: p.blur("vignette", [110, 340, 716, 360], 5) })
    + drawHud(p),
    { "clip-path": clip });
}

/** HUD frame on the glass. Drawn for the top-left quarter and mirrored about (468, 520). */
function drawHud(p) {
  const INK = "#7fd6d9";
  const triangle = "M149 391L160.5 380H194L149 424ZM153 392.7V414.5L184.5 384H162Z";
  const bars = "M200 380H255.5L251 384H196ZM149 427L153 423V453L149 457ZM149 459L152 456V470L149 474Z";
  const ticks = "M194 388H198.5L194.5 392H190ZM201 388H214L210 392H197ZM217.5 388H232L227 392H213.5ZM157 423L161 419V442L157 446ZM157 450.5L161 446.5V459L157 463Z";
  const quarter = shape(triangle, INK, { "fill-rule": "evenodd" })
    + shape(bars, INK)
    + shape(ticks, INK, { opacity: 0.5 })
    + shape("M157 393.5L162.5 388H176.5L157 407Z", INK);
  const half = quarter
    + group(quarter, { transform: "matrix(1 0 0 -1 0 1040)" })
    // tiny sigils punched out of the corner triangles
    + shape("M160 392L163 389.5L168 390.5L166 393L168.5 396.5L164.5 395.5L161 396ZM158.5 397L161 397.5L160 400.5Z", "#2f5b61")
    + shape("M160.5 640L163.5 644L168 644.5L165.5 648L166.5 651L163 650L160.5 652L161 647.5L158.5 645Z", "#1f4a50")
    + line("M152 474.5L160.5 483V559L152 567.5", INK, 1.3, { opacity: 0.42 });
  const glowShape = `<path d="${triangle}${bars}" fill="#2fa6ab" stroke="#2fa6ab" stroke-width="7"/>`;
  const glowHalf = glowShape + group(glowShape, { transform: "matrix(1 0 0 -1 0 1040)" });
  const mirror = { transform: "matrix(-1 0 0 1 936 0)" };

  return group(glowHalf + group(glowHalf, mirror), { opacity: 0.3, filter: p.blur("hud-glow", [110, 340, 716, 360], 5.5) })
    + half + group(half, mirror)
    + drawHudDetails(INK);
}

/** Thin frame lines and instrument marks; anything inside LCD.slot stays at or below 15% opacity. */
function drawHudDetails(INK) {
  let hatch = "";
  for (let i = 0; i < 10; i++) hatch += `M${263.5 + i * 7.6} 654L${269.5 + i * 7.6} 646H${274 + i * 7.6}L${268 + i * 7.6} 654Z`;
  let ruler = "";
  for (let i = 0; i < 33; i++) ruler += `M${388.5 + i * 6.2} ${[0, 5, 10, 15].includes(i % 19) ? 397.5 : 402}V406`;
  return line("M263 381H379L388 389.8H548.5L557.5 381H673", INK, 1.3, { opacity: 0.38 })
    + line("M263 658.6H369L381 646H556L568 658.6H673M340 654L343.5 649.6H366L371 645M566 644.5L571.5 651.5H645", INK, 1.3, { opacity: 0.3 })
    + shape(hatch, INK, { opacity: 0.28 })
    + shape("M566 386H597L592 389.6H561ZM644 385.5L649 388L644 390.5ZM654 650H658L656 654ZM662 651H664V653H662ZM668 651H670V653H668Z", "#5fb3bb", { opacity: 0.4 })
    + line("M601 390V386.5H640", INK, 1, { opacity: 0.2 })
    // inside the live slot: barely visible
    + group(
      line(ruler, INK, 1.3)
      + line("M316 413.4H658V395.5M208 413.4H278L269 397M166.5 500V530M166.5 535V544M153 556L156.5 552.5M769 510V517M779.5 489L783 486M779 506H783", INK, 1.5)
      + shape("M667 396H678V399H667ZM667 403H678V411H667ZM681 396H688V411H681Z", INK)
      + line("M210 398V408M214 398V408H219M223 398H227V408H223M232 398V408M236 403H240M244 398H250V403H244V408H250M255 398V409", INK, 1.2, { opacity: 0.55 })
      + line("M704 402V408H709V402ZM704 405H709M712 402V408M712 405H716V402M722 402H718V408H722M718 405H721M728 402H724V405H728V408H724M731 408V402L735 408V402M742 402H738V408H742M738 405H741M748 402H744V405H748V408H744", INK, 1.1)
      + line("M190 625H185V631H190M193 625H198V631H193ZM202 625V631H207V625M214 625H210V631H214V628M217 625H221L219 628L221 631M185 636H190L187 641M193 636H198L194 638.5L198 641M206 636H202V641H206M209 641V636H214V638.5H209M217 636H223M220 636V641M226 636V641M230 636V641M226 638.5H230", INK, 1.1, { opacity: 0.8 }),
      { opacity: 0.15 });
}

/* ---------- glowing cyan channels ---------- */

const HEADER_GLOW = "94.5,180 102.5,188 102.5,267.5 141,310 266.5,310 280,324 467.5,324 467.5,332 271.5,332 258,317.5 134.5,317.5 94.5,272";
const LCD_GLOW = "92.5,517 99.5,525 99.5,687 128,716.5 302,716.5 309.5,724 124,724 92.5,690";

function drawGlowLines(p) {
  const seat = (s) => p.linear(`seat-${s}`, [0, 176, 0, 225], [[0, "#18222c"], [1, pick(s, "#235059", "#12383f")]]);
  const channel = (s) => poly("88,174 93,176 107,190 107,265 142,303 269,303 282,317 467.5,317 467.5,338 268,338 257,322 131,322 88,274", seat(s))
    + line("M87.5 276L131 323H257L268 337.3H467.5", pick(s, "#8597a8", "#5b6f7e"), 2.2)
    + line("M107 189V265.5L142 303.5H269L282 317.5H467.5", pick(s, "#587080", "#2d4550"), 1.5)
    + line("M89.5 174.5L106.5 191", "#18222c", 4)
    + line("M74 677L121 729.5H315", pick(s, "#697b8b", "#525f6f"), 2.4)
    + line("M314.5 729.5L332.5 746H435", pick(s, "#566474", "#46525f"), 2)
    + line("M100.5 518L103.5 524V685.5L129 712H309", pick(s, "#1f414b", "#17343c"), 6)
    + (s === "r" ? toneBlend : "");
  // The lit left tone fades into the shaded right one instead of stepping at the axis.
  const fade = (name, color) => p.linear(name, [300, 0, AXIS, 0], [[0, color, 0], [1, color]]);
  const toneBlend = poly("300,317 467.5,317 467.5,338 300,338", fade("seat-fade", "#235059"))
    + line("M300 337.3H467.5", fade("seat-fade-lower", "#8597a8"), 2.2)
    + line("M300 317.5H467.5", fade("seat-fade-upper", "#587080"), 1.5);
  const hot = (name, geo, stops) => p.linear(name, geo, stops.map(([o, v]) => [o, ["#52b4bc", "#79e3e2", "#9dfffb"][v]]));
  const head = hot("glow-head", [94, 180, 94, 272], [[0, 0], [0.25, 0], [0.38, 2], [0.55, 1], [1, 0]]);
  const headH = hot("glow-head-h", [100, 0, 467.5, 0], [[0, 0], [0.1, 1], [0.2, 0], [0.28, 1], [0.35, 2], [0.42, 2], [0.485, 0], [0.58, 0], [0.68, 1], [1, 2]]);
  const side = hot("glow-side", [0, 518, 0, 724], [[0, 0], [0.18, 0], [0.28, 2], [0.5, 1], [0.65, 2], [0.8, 1], [1, 2]]);
  const sideH = hot("glow-side-h", [124, 0, 309, 0], [[0, 1], [0.1, 0], [0.45, 2], [0.7, 2], [1, 0]]);
  const aura = poly(HEADER_GLOW, "#1fb5bd") + poly(LCD_GLOW, "#1fb5bd");
  const core = poly(HEADER_GLOW, headH) + poly("94.5,180 102.5,188 102.5,267.5 94.5,272", head)
    + poly(LCD_GLOW, sideH) + poly("92.5,517 99.5,525 99.5,687 92.5,690", side)
    + [HEADER_GLOW, LCD_GLOW].map((pts) => poly(pts, "none", { stroke: "#97fbf7", "stroke-width": 1.3, "stroke-opacity": 0.75 })).join("");
  return both(channel)
    + group(both(() => aura), { opacity: 0.45, filter: p.blur("cyan-glow", [60, 150, 815, 610], 7) })
    + both(() => core)
    + axisPatch(324.8, 331.2, "#9dfffb");
}

/* ---------- gold armour ---------- */

/** Soft dark contact shadow under the gold plates. */
const shadow = (d, width) => line(d, "#141a23", width, { "stroke-linejoin": "round", "stroke-linecap": "round" });

function drawTopGuard(p, s) {
  const OUTER = "M140.5 86.5L128.5 77Q126 75.5 123 77Q84 104 50 148Q47.5 151 47 156Q44 300 42.5 445L55 467.5V445L82 413.5L84 260L86.5 170L145.5 111Z";
  const band = p.linear(`tg-band-${s}`, [125, 82, 60, 158], s === "l"
    ? [[0, "#eedaa3"], [0.45, "#f6e4ae"], [1, "#fbf0c8"]] : [[0, "#a8895a"], [0.85, "#a38557"], [0.96, "#b09366"], [1, "#c9ad7c"]]);
  const wall = p.linear(`tg-wall-${s}`, [70, 160, -30, 432], s === "l"
    ? [[0, "#dcc38f"], [0.035, "#ab8f5d"], [0.3, "#bfa26e"], [1, "#b69968"]] : [[0, "#a98b5c"], [0.07, "#6f5537"], [0.2, "#705638"], [0.6, "#896d47"], [1, "#98794f"]]);
  const bevel = p.linear(`tg-bevel-${s}`, [0, 168, 0, 410], s === "l"
    ? [[0, "#94795a"], [0.25, "#9f845b"], [0.6, "#a98f62"], [1, "#b99b6b"]] : [[0, "#a0855a"], [0.15, "#ad9469"], [0.6, "#c4a97a"], [1, "#dabb88"]]);
  const ridge = pick(s, "#fdeec3", "#ecd3a0");
  return shadow("M146 112.5L88 171L85.3 262L83 414.5L60 441", 5.5)
    + shape(OUTER, pick(s, "#5f4629", "#523d28"))
    + shape("M126.5 80Q88 106 52 149.5L50 156L78.5 166.5L135.5 107.5Z", band)
    + poly("127.5,80 139,88.5 145,110 135,107.5", pick(s, "#a68458", "#bf9f6f"))
    + poly("135,107.5 145.5,111 86.5,170 78,164.5", pick(s, "#846a48", "#705739"))
    + poly("50,154 78.5,164.5 74,258 72.5,408 45.5,442 46.5,260", wall)
    + poly("78.5,164.5 86.5,170 84,260 82,413 73,408 74.5,258", bevel)
    + poly("73,408 82,413.5 55.5,443 55,465 44.5,444.5", pick(s, "#634a30", "#5c432a"))
    // engraved swoosh
    + line("M73 325Q62 358 45.5 381M73 353Q62 382 45.5 404", pick(s, "#82623a", "#5f462b"), 2.6)
    // ridges catching the light
    + line("M78.3 164Q76.5 166 76.3 180Q76 250 73.2 300V408", pick(s, "#f3dca6", "#e3c690"), pick(s, 3, 2.2))
    + line("M127 81L135 107.5L78 164.5", ridge, 2)
    + line("M73 408L46 442", pick(s, "#ecd09a", "#c6a572"), 1.6);
}

function drawBottomGuard(p, s) {
  const OUTER = "M55 1595L43 1619.5L48 1850L49.5 1868Q50.5 1878 57 1886L112 1940Q117 1945 123 1946.5L272 1959.5L284 1950L247 1914.5L134 1907Q131 1906.5 128 1904L89 1861Q86.5 1858 86 1850L80 1651L55.5 1618Z";
  const wall = p.linear(`bg-wall-${s}`, [0, 1640, 0, 1870], s === "l"
    ? [[0, "#ab8b5d"], [0.5, "#a98a5a"], [1, "#a58459"]] : [[0, "#755a3c"], [0.5, "#886d49"], [1, "#9e8057"]]);
  const diag = p.linear(`bg-diag-${s}`, [70, 1872, 118, 1936], [[0, pick(s, "#533e28", "#60492f")], [0.5, "#654e35"], [1, "#876d4e"]]);
  const floor = p.linear(`bg-floor-${s}`, [180, 1916, 176, 1952], [[0, "#543f29"], [0.45, "#5a432b"], [1, "#6f5439"]]);
  const lip = p.linear(`bg-lip-${s}`, [85, 1860, 243, 1915], s === "l"
    ? [[0, "#7c6344"], [0.2, "#8a6e50"], [0.38, "#b09061"], [0.7, "#ceb07c"], [1, "#d3b482"]]
    : [[0, "#c9ac7b"], [0.25, "#d9bd8c"], [0.4, "#dcc092"], [0.6, "#b79869"], [1, "#b79a6e"]]);
  const ridge = pick(s, "#dcbd88", "#e6cb98");
  return shadow("M59.5 1618L83 1650L89 1700L90.5 1856L134 1906", 7)
    + line("M247 1911L282 1948", "#141a23", 9)
    + shape(OUTER, pick(s, "#4f3923", "#48331f"))
    + poly("55,1600 55.5,1618.5 47,1621 45,1619.5", pick(s, "#a08458", "#6b5033"))
    + poly("46,1621.5 55.5,1618.5 80,1651 71.5,1655.5", pick(s, "#dfc087", "#d9b87e"))
    + poly("46,1622 71.5,1655 76.5,1854 79,1862 55.5,1876.5 52,1864 49,1750", wall)
    + poly("72,1655 80,1651 86,1852 88,1860 79,1862 77,1850", pick(s, "#785f41", "#8c7049"))
    + poly("79,1861 127,1914.5 115,1941 59,1885 55.5,1876", diag)
    + poly("127,1914.5 241,1922 271,1957 123,1944 115,1941", floor)
    + shape("M79 1862L88.5 1860L128 1904Q131 1906.5 134 1907L245 1914L241 1922L130 1914.5Q127 1914 124 1911Z", lip)
    + poly("243,1914 247.5,1914.8 281,1950.5 271,1957 241,1922", pick(s, "#674e31", "#6c5236"))
    + line("M72 1656L77.8 1852Q78 1859 82 1864L124 1910.5Q127 1914 131 1914.3L241 1921.5", ridge, 2.2)
    + line("M46.5 1621.5L71.5 1655L80 1651", "#f5dca6", 1.6)
    + line("M241 1921.5L269 1955", pick(s, "#c6ab80", "#c2a67a"), 1.5)
    + line("M241 1921.5L246 1915", "#ead0a0", 1.3);
}

function drawWing(p, s) {
  const OUTER = "M187 83.5L190.5 75Q191.5 73 194 72.8L325 66Q328 65.8 330.5 67.5L341 75.5Q354 86 363.5 99.5L419.5 169L385 159.5L343 119.5L300 115L233 114.5Z";
  const roof = p.linear(`wg-roof-${s}`, [0, 72, 0, 99], s === "l" ? [[0, "#d4b67c"], [1, "#e6cc92"]] : [[0, "#b49463"], [0.8, "#ad8c5d"], [1, "#b79868"]]);
  const sweep = p.linear(`wg-sweep-${s}`, [235, 100, 400, 155], s === "l"
    ? [[0, "#dcc08a"], [0.45, "#c8ac77"], [0.75, "#b59a65"], [1, "#b99d6a"]] : [[0, "#b09163"], [0.5, "#a98b5d"], [0.8, "#a58759"], [1, "#b0925f"]]);
  const under = p.linear(`wg-under-${s}`, [190, 80, 400, 160], [[0, pick(s, "#a07a4c", "#7f6241")], [0.5, pick(s, "#86673f", "#7c5c3a")], [1, pick(s, "#866a48", "#7f6343")]]);
  const blade = p.linear(`wg-blade-${s}`, [318, 130, 352, 126], s === "l" ? [[0, "#d3b47e"], [0.55, "#c6a470"], [1, "#bb9a66"]] : [[0, "#b49663"], [0.6, "#a98a5a"], [1, "#8f6e47"]]);
  const ridge = pick(s, "#f2dcab", "#e6ca96");
  return shadow("M187 86L233 116H300L326 140.5L372 148.5L386 159.5L415 168", 5.5)
    + line("M344 79Q356 90 365 101L419 168", "#141a23", 4)
    // small blade tucked under the wing
    + poly("300,115 345,115 377,149.5 325,141", "#8c6c46")
    + poly("306,118.5 343,120.5 368,145 326.5,137", blade)
    + line("M306 120L326.5 137.5L368 145", ridge, 1.6)
    + line("M305 117.8L342 121.5L376 152", "#4a331f", 3)
    // wing plate
    + shape(OUTER, under)
    + line("M187.5 83L191.5 74.5L327 67.5L338.5 75.5", pick(s, "#674b2d", "#5a4128"), 3.4, { "stroke-linejoin": "round" })
    + poly("194,76.5 327.5,69.5 339,78 351,88 363,100 353,95 224,101", roof)
    + poly("194,76.5 217,75.5 250,100 224,101", pick(s, "#e9d09a", "#b89a69"), { opacity: 0.75 })
    + poly("226,103.5 358,97.5 374,113 412.5,162 386.5,156 345,115 300,112.5 236,111", sweep)
    + poly("222.5,99.5 290,96.5 353,93 363,100 357,99 290,101 227.5,104", pick(s, "#fff2cb", "#f2d9a5"))
    + line("M194 76.5L236 111H264L300 112L344.5 114.5L386.5 155.5L412.5 162", ridge, 1.8)
    + line("M339 77.5Q353 88 362 100L413 162.5", ridge, 1.6)
    + line("M218 74.5L266.5 112", pick(s, "#8f6b3f", "#6f5233"), 2.2)
    + line("M220.5 74.5L268 111", pick(s, "#f0d8a2", "#c9ab78"), 0.9);
}

function drawCrest(p, s) {
  const core = p.linear(`cr-core-${s}`, [0, 68, 0, 122], s === "l"
    ? [[0, "#c5a46e"], [0.48, "#dfc088"], [0.54, "#f8ecbd"], [0.75, "#f7eabb"], [1, "#fff6d2"]] : [[0, "#b59361"], [0.48, "#c5a46d"], [0.54, "#ecd49d"], [0.75, "#dcc08c"], [1, "#eed9a4"]]);
  const strip = p.linear(`cr-strip-${s}`, [0, 70, 0, 118], s === "l"
    ? [[0, "#dfc38e"], [0.48, "#dbbd84"], [0.62, "#fbefc6"], [1, "#eedcae"]] : [[0, "#b6976a"], [0.5, "#bd9e6e"], [0.62, "#e6cc98"], [1, "#d9be8b"]]);
  return shadow("M384 77.5L412 105L437 118L467.5 167", 5.5)
    + poly("381,74 385,67.5 467.5,65.3 467.5,167 438,117.5 412.5,104", pick(s, "#9a7549", "#876844"))
    + line("M382.3 73.5L386 68.3L467.5 67", pick(s, "#674b2d", "#5a4128"), 3.4)
    + poly("386,70.5 403,69.8 467.5,122 467.5,128 453,114 440,114 415,98.5", strip)
    + poly("403,69.8 467.5,68.5 467.5,121.5", core)
    + poly("441,114.5 453,113.5 467.5,127 467.5,161", pick(s, "#c5a672", "#80633f"))
    + line("M402 69L432 95L467.5 123.5", pick(s, "#94713f", "#7c5e39"), 2.4)
    + line("M386 70L415 99L440.5 114.5L467.5 161", pick(s, "#f4deab", "#dabd88"), 1.7)
    + line("M452 112L467.5 126.5V161", pick(s, "#f5e0b0", "#d8bb86"), 1.5);
}

/** Gold studs beside the LCD. */
function drawStuds(p, s) {
  const face = p.linear(`stud-${s}`, [73, 0, 88, 0], s === "l"
    ? [[0, "#e7cb95"], [0.22, "#d8bb88"], [0.3, "#c4a777"], [0.75, "#cfb281"], [0.82, "#ecd29e"], [1, "#d4b47e"]]
    : [[0, "#a98a5e"], [0.25, "#a58659"], [0.32, "#8b6e49"], [0.72, "#8a6c46"], [0.8, "#bd9d6b"], [1, "#d0b07a"]]);
  return [[496, 510], [522, 569], [581, 671]].map(([top, bottom]) =>
    poly(`73.2,${top} 88,${top + 17} 88,${bottom + 17} 73.2,${bottom}`, face, { stroke: "#1b232c", "stroke-width": 1.6 })
    + line(`M74.2 ${top + 2.4}L87 ${top + 17.1}`, pick(s, "#fdeac0", "#dfc08a"), 1.8)).join("");
}

/** Chevron and brackets hanging below the LCD. */
function drawChevron(p, s) {
  const gold = p.linear(`chev-${s}`, [0, 719, 0, 766], [[0, pick(s, "#c6a877", "#a98a5c")], [1, pick(s, "#a98a5b", "#8b6d46")]]);
  const ridge = pick(s, "#f8ddab", "#ecd09a");
  return poly("310,711.5 467.5,712.3 467.5,765 440,744 333,744 314,727", "#1e2832")
    + line("M317 725L334 741H426M414 724L467.5 768.5", "#131922", 5, JOIN)
    + poly("312.5,718.5 327,718.5 340,732 415.5,732 427,739.5 335,739.5", gold)
    + line("M314 719.2H326.5L339.5 732.5H415.5L425 739", ridge, 1.7)
    + line("M335 740H424", "#4b3822", 1.4)
    + poly("412,719.5 429,719.5 467.5,752 467.5,767", gold)
    + line("M413 720.3H428.7L467.5 752.5", ridge, 1.8)
    + line("M412 720L467.5 767", pick(s, "#6c5230", "#5b4429"), 1.2)
    + poly("443.5,720 453.5,720 467.5,732 467.5,740.5", pick(s, "#fbe79b", "#f5da8c"));
}

/* ---------- glowing gold divider ---------- */

const DIVIDER_BAR = "118,1366.5 121,1363 330,1363 343.5,1375 421,1375 431,1375 417,1366.5 381,1366.5 373,1361 427,1361 447,1383 340,1383 325,1371 121,1371";

function drawDivider(p) {
  const bar = p.linear("bar", [118, 0, 447, 0], [[0, "#a08253"], [0.14, "#9f8152"], [0.25, "#e5be6b"], [0.34, "#fae693"], [0.55, "#fcefa0"], [0.62, "#f0bf6e"], [0.68, "#f8d27c"], [0.8, "#faf1a8"], [0.87, "#f8e69b"], [0.91, "#e6c67a"], [0.95, "#bc9456"], [1, "#d0ab6a"]]);
  const bevel = p.linear("bar-bevel", [118, 0, 453, 0], [[0, "#5a6473"], [0.35, "#75686c"], [0.9, "#6e6268"], [1, "#4d4c56"]]);
  const glow = `<path d="M150 1366.5H328L342 1379H430" fill="none" stroke="#c8782f" stroke-width="12"/>`
    + shape("M467.5 1348L445 1356L456 1372L467.5 1388Z", "#b0662c");

  const half = (s) => {
    const up = p.linear(`tri-up-${s}`, [73, 1325, 112, 1366], [[0, pick(s, "#d2b279", "#a98b5b")], [0.5, pick(s, "#c9a86f", "#d5b67f")], [1, pick(s, "#f0d595", "#dfc18a")]]);
    const down = p.linear(`tri-down-${s}`, [110, 1368, 76, 1410], [[0, pick(s, "#6f5631", "#5f482c")], [0.5, pick(s, "#8a6b40", "#7b6040")], [1, pick(s, "#c09a62", "#94784f")]]);
    return poly("73,1313 76,1313 122,1361 122,1372 74,1421 73,1421", "#181b21", { opacity: 0.8 })
      + poly("73,1320 117.5,1367 99,1367 73,1338", up)
      + poly("117.5,1367 73,1416.5 73,1398 99,1367", down)
      + poly("73,1338 99,1367 73,1398", pick(s, "#b6945f", "#8a6c45"))
      + poly("77,1344 95,1367 77,1390", pick(s, "#7f6440", "#5d472d"))
      + poly("77,1352 90.5,1367 77,1383", pick(s, "#b59a67", "#8b6e47"))
      + line("M75 1339.5L99 1367L75 1396.5", pick(s, "#f3d99f", "#cfae78"), 2)
      + line("M99 1367H116.5", pick(s, "#f8dfa3", "#e5c78e"), 1.5)
      + line("M73.6 1322L116 1366.5", pick(s, "#f4dca6", "#cdae79"), 1.3)
      + line("M119 1377.3H322L337 1388.8H451", bevel, 3)
      // bar: dark seat, gold body, hot edges
      + poly(DIVIDER_BAR, "#4a2e18", { stroke: "#4a2e18", "stroke-width": 3, "stroke-linejoin": "round" })
      + line("M121 1372.5H325L340 1384.3H446", p.linear(`bar-foot-${s}`, [118, 0, 447, 0], [[0, "#70532c"], [0.4, "#936827"], [1, "#8f6c38"]]), 3)
      + poly(DIVIDER_BAR, bar)
      + line("M121 1364.2H329.5L343 1376H421M340 1382H443", "#fff4b4", 1.7, { opacity: 0.75 })
      + line("M121 1370.4H325.5L340 1382", "#ffeaa0", 1.2, { opacity: 0.7 })
      + line("M374.5 1361.9H426.5L445 1382", "#f3dba4", 1.8)
      + line("M380 1365.8H417", "#9b7d4f", 1.8)
      + poly("417,1367 424,1367 433,1376 424,1376", "#73562f")
      + `<circle cx="120" cy="1366.5" r="2.4" fill="#d9b981"/>`;
  };
  return group(both(() => glow), { opacity: 0.7, filter: p.blur("gold-glow", [110, 1325, 715, 85], 6) })
    + both(half) + drawEmblem(p);
}

function drawEmblem(p) {
  const gold = p.linear("emblem", [0, 1344, 0, 1393], [[0, "#ead8ac"], [0.14, "#f9d583"], [0.3, "#fbe3a0"], [0.5, "#fff3bb"], [0.68, "#f5d98a"], [0.85, "#cb9a4f"], [1, "#d8b981"]]);
  const shade = p.linear("emblem-r", [0, 1344, 0, 1393], [[0, "#d08f3c", 0], [0.25, "#d08f3c", 0.6], [0.42, "#d08f3c", 0.1], [0.6, "#d08f3c", 0.15], [0.85, "#c08a42", 0.3], [1, "#c08a42", 0]]);
  const upper = "467.5,1343.5 457.8,1361.5 458,1359.5 444.5,1355 455,1364.8 462,1367 467.5,1354.5";
  const lower = "450.5,1366 467.5,1393.5 467.5,1383.5 460.5,1369.5";
  const seat = { stroke: "#3a2413", "stroke-width": 2, "stroke-linejoin": "round" };
  return both(() => poly(upper, "#3a2413", seat) + poly(lower, "#3a2413", seat))
    + poly("467.5,1354 475,1369 467.5,1384 460,1369", "#3a2413")
    + both(() => poly(upper, gold) + poly(lower, gold)
      + poly("458,1359.5 452,1361.8 461,1366.5 463,1364", "#e0a24c", { opacity: 0.6 }))
    + poly("467.5,1343.5 477.2,1361.5 473,1367 467.5,1354.5", shade)
    + poly("467.5,1360 472.8,1369 467.5,1378.5 462.5,1369", "#fdf0b0");
}

/* ---------- engraved ornament ---------- */

/** Filigree left of CLASSWIZ (mirrored on the right). */
function drawFiligree(p, s) {
  const tone = pick(s, "#c8a776", "#aa8b61");
  const needle = p.linear(`needle-${s}`, [148, 0, 215, 0], [[0, tone, 0], [0.35, pick(s, "#cfb88c", "#aa8b61"), 0.9], [1, tone]]);
  return poly("148,278 175,276.9 207,276.6 210,278.4 175,279", needle)
    + poly("214,276.8 249,276.8 249,279.4 217,279.4", tone)
    // braided strands
    + shape("M192 271.9H205Q209 272 212.5 276Q217 280 224 282Q236 286 249 281L248 284Q237 288.5 226 286.5Q216 284 210 278Q206 273.4 203 273.2H192ZM200 282.8H212.5L215 284.2H200Z", tone)
    + shape("M221 274.8Q227 269.5 233 269.6Q240 270 249.5 277Q255 269.5 262 268Q270 266.5 281 267.2Q285.5 268.5 288 273.5L283.5 273Q281.5 270.4 279 270H269Q261 270 257.5 273.5L252.5 279Q257 287 263 288.4H278Q281.5 288 284 284L288.5 282.5Q286 289 281 291.6H270Q261 291.5 256 286.5Q251 281 247 278.5Q238 272 232 271.8Q226 272 221 274.8Z", tone)
    // centre rune
    + shape("M271 271.5L279.8 279L271.5 285.8L266 281L260 279L266.5 276ZM270.8 274.3L268 277.3L264.5 279L268 280.6L271.3 283.2L276.3 279Z", tone, { "fill-rule": "evenodd" })
    + `<ellipse cx="270.7" cy="278.9" rx="2.4" ry="1.1" fill="${tone}"/>`
    // spearhead
    + shape("M282.5 274.5L288.8 276.7L299 269.5Q304.5 262.8 307 262.5H315.5L312 265.5H308.5Q306 266 302 271L291.5 279L303 288Q306.5 291.5 309 291.4L313 291.6L318 297L312 295.5H307.5Q305 295 300.5 290L288.5 280.8L283.5 281.5L286 278.5Z", tone)
    + shape("M293 277.9L311 277.7L315 274.5L312.5 273.5L317.5 272L317 275L322.5 279L315.5 283.8L313 283L317 279.5L313 279.6L293 279.4ZM300.5 277L307.5 270.4L311.5 271.5L309.5 273.6ZM300.5 280.5L311.5 286.8L309 288.2L306.5 288Z", tone)
    + shape("M312.5 271.8Q316 264 327.5 258.6Q323 264.5 318.5 268L316 272ZM312 284.3L316.5 286.5Q320 293 327.5 300Q316 295.5 312 284.3Z", tone);
}

/** Row of abstract rune strokes under the CASIO word. */
const RUNES = "M151.8 217H143.5L142.5 221.5H151.3V227.3H142M155 227.5L155.5 218L161 220.5L166 227M166 217V226M156 221.5H162M169 216.5V221L172 225.5L175 227.3H179.5L180.5 221.5H170M170 218L178 216.5M181 217H188.7V228M182 217L185 220"
  + "M203 217H199C192.5 217 192.5 227.3 199 227.3H203ZM195 221.7H203M205.5 225.5L207.5 227.5M208.5 219.5V217H216V228M220.3 222V217H225.5L235 227.3M220 223.5H226L222 227.5M230.5 216.8H234.5L244.3 229L254 217H258.5M238 217L244 222.3L249 217"
  + "M252.5 227.3H257L266 217H270V221.5H264L262.5 224.5L266 227.3H270.5M274 217H281L273 226M276.5 221L282.5 228M281 220.5L286.5 217L290 221L293.5 217M284 222L290 227.5L295.8 220V217.5M306 217.3H302C296 219 296 226 302 227.3H306M298.5 221.8H305.5M309 217H318.7V227.3H310L309.3 224L311.5 221.8H318.7";

/* ---------- entry point ---------- */

export function renderChassis(defs) {
  const p = createPaints(defs);
  const under = drawBody(p)
    + drawGlowLines(p)
    + drawBezel(p) + drawGlass(p)
    + both((s) => drawStuds(p, s) + drawChevron(p, s))
    + both((s) => drawTopGuard(p, s) + drawBottomGuard(p, s) + drawWing(p, s))
    + both((s) => drawCrest(p, s))
    + drawDivider(p)
    + both((s) => drawFiligree(p, s))
    + line(RUNES, "#b9a586", 1.3, { opacity: 0.72 });
  const gloss = p.linear("gloss", [0, 380, 0, 560], [[0, "#bff3f2", 0.05], [1, "#bff3f2", 0]]);
  return {
    under: svgFragment(under, "g", { class: "rune-chassis" }),
    over: svgFragment(shape("M156 365H552L430 575H134V390Q134 367 156 365Z", gloss), "g", { "pointer-events": "none" }),
  };
}
