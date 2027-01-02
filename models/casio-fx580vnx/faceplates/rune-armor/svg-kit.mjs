/** Tiny SVG helpers shared by the Rune Armor modules. */

export const SVG_NS = "http://www.w3.org/2000/svg";

/** el("rect", { x: 1 }, child, child...) — null/undefined attributes and children are skipped. */
export function el(tag, attrs = {}, ...children) {
  const node = document.createElementNS(SVG_NS, tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v !== null && v !== undefined) node.setAttribute(k, String(v));
  }
  node.append(...children.flat().filter((c) => c !== null && c !== undefined));
  return node;
}

/** Parses an SVG fragment string into a <g> (or any wrapper tag). For static artwork only. */
export function svgFragment(markup, tag = "g", attrs = {}) {
  const node = el(tag, attrs);
  node.innerHTML = markup;
  return node;
}

export const n = (v) => Number(v.toFixed(2));

/** Linear / radial gradient from [[offset, color, opacity?], ...]. */
export function gradient(kind, id, attrs, stops) {
  return el(
    kind === "radial" ? "radialGradient" : "linearGradient",
    { id, ...attrs },
    stops.map(([offset, color, opacity]) => el("stop", { offset, "stop-color": color, "stop-opacity": opacity }))
  );
}
