/**
 * Data-driven Casio fx-580VN X 192x63 STN Monochrome LCD Renderer.
 * Reads all layout tokens, 17 status indicators, and 12 mode icon metadata
 * directly from 02-extracted-blueprint/lcd-layout-tokens.json + geometry.json.
 */

const SVG_NS = "http://www.w3.org/2000/svg";

function el(tag, attrs = {}, text = null) {
  const node = document.createElementNS(SVG_NS, tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v !== null && v !== undefined) node.setAttribute(k, String(v));
  }
  if (text !== null) node.textContent = text;
  return node;
}

/**
 * Renders the 10-unit tall Casio status bar at the top of the 192x63 logical LCD.
 */
function renderStatusBar(container, indicators, scroll, ink, bg) {
  const active = new Set(indicators || []);
  const g = el("g", { class: "lcd-status-bar" });

  // Slot 1: SHIFT [S] inverted
  if (active.has("IND_SHIFT")) {
    g.append(
      el("rect", { x: 2, y: 1, width: 9.5, height: 8.2, fill: ink, rx: 0.7 }),
      el("text", { x: 6.75, y: 7.7, "text-anchor": "middle", fill: bg, "font-family": "Arial, sans-serif", "font-size": "7.5", "font-weight": "700" }, "S")
    );
  }
  // Slot 2: ALPHA [A] inverted
  if (active.has("IND_ALPHA")) {
    g.append(
      el("rect", { x: 13.5, y: 1, width: 9.5, height: 8.2, fill: ink, rx: 0.7 }),
      el("text", { x: 18.25, y: 7.7, "text-anchor": "middle", fill: bg, "font-family": "Arial, sans-serif", "font-size": "7.5", "font-weight": "700" }, "A")
    );
  }
  // Slot 3: M
  if (active.has("IND_MEM")) {
    g.append(el("text", { x: 28, y: 7.8, "text-anchor": "middle", fill: ink, "font-family": "Arial, sans-serif", "font-size": "7.6", "font-weight": "700" }, "M"));
  }
  // Slot 4: STO
  if (active.has("IND_STO")) {
    g.append(el("text", { x: 42, y: 7.8, "text-anchor": "middle", fill: ink, "font-family": "Arial, sans-serif", "font-size": "6.8", "font-weight": "700" }, "STO"));
  }
  // Slot 5: MathI radical + square + diagonal pencil icon √□✎ (authentic ClassWiz glyph from faceplate-emulator-hires.png)
  if (active.has("IND_MATH")) {
    g.append(
      el("use", { href: "#lcd-ind-math", x: 52.5, y: 0.4, width: 17.5, height: 9.6, color: ink })
    );
  }
  // Slot 6: Angle unit [D] / [R] / [G] crisp outlined box
  const angleGlyph = active.has("IND_DEG") ? "D" : (active.has("IND_RAD") ? "R" : (active.has("IND_GRA") ? "G" : null));
  if (angleGlyph) {
    g.append(
      el("rect", { x: 72.5, y: 1.0, width: 8.8, height: 8.2, fill: "none", stroke: ink, "stroke-width": "1.2", rx: 0.4, "shape-rendering": "crispEdges" }),
      el("text", { x: 76.9, y: 7.75, "text-anchor": "middle", fill: ink, "font-family": "Arial, Helvetica, sans-serif", "font-size": "7.3", "font-weight": "800" }, angleGlyph)
    );
  }
  // Slot 7: FIX / SCI
  const numFmt = active.has("IND_FIX") ? "FIX" : (active.has("IND_SCI") ? "SCI" : null);
  if (numFmt) {
    g.append(
      el("rect", { x: 83, y: 1.0, width: 16.5, height: 8.2, fill: "none", stroke: ink, "stroke-width": "0.95", rx: 0.7 }),
      el("text", { x: 91.25, y: 7.5, "text-anchor": "middle", fill: ink, "font-family": "Arial, sans-serif", "font-size": "6.5", "font-weight": "700" }, numFmt)
    );
  }
  // Slot 8: ENG symbol [E]
  if (active.has("IND_ENG_SYM")) {
    g.append(
      el("rect", { x: 102, y: 1.0, width: 8.5, height: 8.2, fill: "none", stroke: ink, "stroke-width": "0.95", rx: 0.7 }),
      el("text", { x: 106.25, y: 7.6, "text-anchor": "middle", fill: ink, "font-family": "Arial, sans-serif", "font-size": "7.1", "font-weight": "700" }, "E")
    );
  }
  // Slot 9: Complex i / ∠
  if (active.has("IND_COMPLEX_RECT") || active.has("IND_COMPLEX_POLAR")) {
    const cSym = active.has("IND_COMPLEX_POLAR") ? "∠" : "i";
    g.append(el("text", { x: 116, y: 7.8, "text-anchor": "middle", fill: ink, "font-family": "Georgia, serif", "font-style": cSym === "i" ? "italic" : "normal", "font-size": "8.2", "font-weight": "700" }, cSym));
  }
  // Slot 10: VERIFY
  if (active.has("IND_VERIFY")) {
    g.append(
      el("rect", { x: 122, y: 1.0, width: 28, height: 8.2, fill: "none", stroke: ink, "stroke-width": "0.9", rx: 0.7 }),
      el("text", { x: 136, y: 7.5, "text-anchor": "middle", fill: ink, "font-family": "Arial, sans-serif", "font-size": "6.2", "font-weight": "700" }, "VERIFY")
    );
  }
  // Slot 11: Disp
  if (active.has("IND_DISP")) {
    g.append(el("text", { x: 162, y: 7.6, "text-anchor": "middle", fill: ink, "font-family": "Arial, sans-serif", "font-size": "6.8", "font-weight": "700" }, "Disp"));
  }
  // Slot 12-13: Scroll arrows ▲▼ ◀▶
  if (scroll?.up || active.has("IND_SCROLL_V")) {
    g.append(el("polygon", { points: "178,7.6 181.5,2.2 185,7.6", fill: ink, opacity: scroll?.up ? "1" : "0.28" }));
  }
  if (scroll?.down) {
    g.append(el("polygon", { points: "185.5,2.4 189,7.8 192.5,2.4", fill: ink }));
  }
  if (scroll?.left || active.has("IND_SCROLL_H")) {
    g.append(el("polygon", { points: "167,5.0 171,2.2 171,7.8", fill: ink, opacity: scroll?.left ? "1" : "0.35" }));
  }
  if (scroll?.right) {
    g.append(el("polygon", { points: "176,5.0 172,2.2 172,7.8", fill: ink }));
  }

  container.append(g);
}

/**
 * Renders the authentic Casio ClassWiz 4x2 paginated MENU screen with 12 official 1:1 icons.
 * Matches z2-lcd-frame.png (`8:Table`) identically when activeCode="8".
 */
export function renderMainMenuGrid(container, lcdTokens, activeCode = "1", indicators = [], ink = "#000100", bg = "#D6E5DA") {
  const menuSpec = lcdTokens.screen_archetypes.main_menu_grid;
  const modesByCode = new Map(menuSpec.modes.map((m) => [m.code, m]));
  const pageIdx = ["9", "A", "B", "C"].includes(activeCode) ? 1 : 0;
  const pageCodes = menuSpec.pages[pageIdx];

  // Authentic Casio MainMenu status bar: active indicators + page scroll arrow above Col 4 left
  renderStatusBar(container, indicators, { up: false, down: false }, ink, bg);
  if (pageIdx === 0) {
    container.append(el("polygon", { points: "149.0,2.2 152.6,7.0 156.2,2.2", fill: ink }));
  } else {
    container.append(el("polygon", { points: "149.0,7.0 152.6,2.2 156.2,7.0", fill: ink }));
  }

  const gridTop = 9.0;
  const cellW = 46.8;
  const cellH = 18.8;
  const gapX = 1.6;
  const gapY = 1.6;

  pageCodes.forEach((code, idx) => {
    const col = idx % 4;
    const row = Math.floor(idx / 4);
    const x = 0.8 + col * (cellW + gapX);
    const y = gridTop + row * (cellH + gapY);
    const mode = modesByCode.get(code);
    const isSel = code === activeCode;

    const tile = el("g", { class: "lcd-menu-tile", "data-mode-code": code });
    if (isSel) {
      // Selected tile: solid dark fill, inverted icon, light bottom-right badge
      tile.append(
        el("rect", { x, y, width: cellW, height: cellH, fill: ink, rx: 0.5 }),
        el("use", { href: `#${mode.svg_glyph_id}`, x: x + 4.0, y: y + 0.8, width: 35.5, height: 16.8, color: bg }),
        el("rect", { x: x + cellW - 8.8, y: y + cellH - 8.2, width: 7.8, height: 7.2, fill: bg, rx: 0.3 }),
        el("text", { x: x + cellW - 4.9, y: y + cellH - 2.2, "text-anchor": "middle", fill: ink, "font-family": "Arial, sans-serif", "font-size": "6.8", "font-weight": "700" }, code)
      );
    } else {
      // Standard Casio L-border (bottom + right) + solid inverted corner badge
      tile.append(
        el("path", { d: `M ${x + cellW},${y + 0.8} V ${y + cellH} H ${x + 0.8}`, fill: "none", stroke: ink, "stroke-width": "1.05" }),
        el("use", { href: `#${mode.svg_glyph_id}`, x: x + 4.0, y: y + 0.8, width: 35.5, height: 16.8, color: ink }),
        el("rect", { x: x + cellW - 8.8, y: y + cellH - 8.2, width: 8.8, height: 8.2, fill: ink }),
        el("text", { x: x + cellW - 4.4, y: y + cellH - 1.8, "text-anchor": "middle", fill: bg, "font-family": "Arial, sans-serif", "font-size": "6.8", "font-weight": "700" }, code)
      );
    }
    container.append(tile);
  });

  // Footer mode name bar (authentic wide monospace Casio ClassWiz pixel typography)
  const activeMode = modesByCode.get(activeCode) || menuSpec.modes[0];
  container.append(
    el("text", {
      x: 2.0,
      y: 60.8,
      fill: ink,
      "font-family": "'Liberation Mono', 'Courier New', Courier, monospace",
      "font-size": "13.2",
      "font-weight": "700",
      "letter-spacing": "2.4",
    }, `${activeMode.code}:${activeMode.en}`)
  );
}

/**
 * Main live LCD frame renderer driven by casio-core DisplayFrame JSON. `options.renderBody` draws
 * what is below the status bar of every screen but MENU; without it the text is
 * written in the browser's font.
 */
export function renderDisplayFrame(svgContainer, frame, lcdTokens, options = {}) {
  svgContainer.replaceChildren();
  const ink = lcdTokens.hardware_matrix.pixel_ink_hex;
  const bg = lcdTokens.hardware_matrix.background_hex;

  // Verification reference mode:
  //   - true   -> 8:Table MENU matching faceplate-ortho-raw.png (Gate V4)
  //   - "calc" -> idle Calculate status bar (IND_MATH + IND_DEG) matching faceplate-emulator-hires.png
  if (options.verifyRefScreen === "calc") {
    renderStatusBar(svgContainer, ["IND_MATH", "IND_DEG"], { up: false, down: false }, ink, bg);
    return;
  }
  if (options.verifyRefScreen) {
    renderMainMenuGrid(svgContainer, lcdTokens, "8", [], ink, bg);
    return;
  }

  if (!frame) return;

  // 1. Main 12-Mode Icon Grid Menu
  if (frame.screen === "MainMenu") {
    const activeCode = options.menuCursorCode || frame.modeCode || "1";
    renderMainMenuGrid(svgContainer, lcdTokens, activeCode, frame.indicators, ink, bg);
    return;
  }

  // Always draw status bar for all other screens
  renderStatusBar(svgContainer, frame.indicators, frame.scroll, ink, bg);

  if (options.renderBody) {
    options.renderBody(svgContainer, frame, ink);
    return;
  }

  // 2. Error Screen (Math ERROR / Syntax ERROR / etc.): plain text from the left edge
  if (frame.screen === "ErrorScreen") {
    const title = frame.errorCode || frame.display || "ERROR";
    svgContainer.append(
      el("text", { x: 3.5, y: 20, fill: ink, "font-family": "monospace", "font-size": "10.2", "font-weight": "700" }, title),
      el("text", { x: 3.5, y: 45, fill: ink, "font-family": "monospace", "font-size": "8.4", "font-weight": "700" }, "[AC]  :Cancel"),
      el("text", { x: 3.5, y: 56.5, fill: ink, "font-family": "monospace", "font-size": "8.4", "font-weight": "700" }, "[◀][▶]:Goto")
    );
    return;
  }

  // 3. Normal Input & Result Screen (Calculate / Complex / Base-N / Verify)
  if (frame.screen === "NormalInput") {
    const rawIn = frame.inputLine || "";
    const cur = Math.max(0, Math.min(frame.cursorIndex ?? rawIn.length, rawIn.length));
    const before = rawIn.slice(0, cur);
    const after = rawIn.slice(cur);

    // Subtle divider under status bar
    svgContainer.append(el("line", { x1: 1, y1: 10.6, x2: 191, y2: 10.6, stroke: ink, "stroke-width": "0.35", opacity: "0.25" }));

    // Show active non-default mode tag quietly when in Complex/Base-N/Verify
    if (frame.modeCode && frame.modeCode !== "1") {
      const tag = frame.modeCode === "3" ? `${frame.baseNRadix || "DEC"}` : frame.mode;
      svgContainer.append(
        el("text", { x: 190, y: 18.2, "text-anchor": "end", fill: ink, opacity: "0.65", "font-family": "monospace", "font-size": "6.6", "font-weight": "700" }, tag)
      );
    }

    // Input line (top-left) with blinking cursor when editing: a block when the line is nearly full, else the one of INS
    const inText = el("text", {
      x: 3.5,
      y: 25.5,
      fill: ink,
      "font-family": "ui-monospace, 'Cascadia Mono', 'SFMono-Regular', Menlo, monospace",
      "font-size": rawIn.length > 18 ? "9.5" : "12.0",
      "font-weight": "700",
    });

    if (frame.showingResult) {
      inText.textContent = rawIn;
      svgContainer.append(inText);
    } else {
      const ins = frame.indicators?.includes("IND_MATH") ? "▸" : "▁";
      const cursor = frame.lineNearlyFull ? "█" : frame.overwrite ? ins : "│";
      const displayExpr = rawIn.length === 0 ? "" : before;
      inText.append(
        el("tspan", {}, displayExpr),
        el("tspan", { class: "lcd-cursor-blink", fill: ink }, cursor),
        el("tspan", {}, after)
      );
      svgContainer.append(inText);
    }

    // Result line (bottom-right)
    const outStr = frame.showingResult ? (frame.display ?? frame.outputLines?.[0] ?? "0") : (rawIn.length === 0 ? "0" : "");
    if (outStr !== "") {
      const fSize = outStr.length > 16 ? "11.0" : (outStr.length > 12 ? "13.2" : "16.0");
      svgContainer.append(
        el("text", {
          x: 189.5,
          y: 57.5,
          "text-anchor": "end",
          fill: ink,
          "font-family": "ui-monospace, 'Cascadia Mono', 'SFMono-Regular', Menlo, monospace",
          "font-size": fSize,
          "font-weight": "700",
        }, outStr)
      );
    }
    return;
  }

  // 4. List / Setup / OPTN / Equation / Matrix / Table / Recall / MultiScreenResult
  const header = frame.inputLine || frame.mode || frame.screen;
  svgContainer.append(
    el("rect", { x: 1.5, y: 10.6, width: 189, height: 10.2, fill: ink, opacity: "0.14" }),
    el("line", { x1: 1.5, y1: 20.8, x2: 190.5, y2: 20.8, stroke: ink, "stroke-width": "0.7" }),
    el("text", {
      x: 4.0,
      y: 18.2,
      fill: ink,
      "font-family": "Arial, Helvetica, sans-serif",
      "font-size": "8.0",
      "font-weight": "700",
    }, header.slice(0, 28))
  );

  const lines = (frame.outputLines && frame.outputLines.length > 0)
    ? frame.outputLines
    : (frame.display ? [frame.display] : []);
  const visible = lines.slice(0, 4);
  visible.forEach((line, i) => {
    svgContainer.append(
      el("text", {
        x: 4.0,
        y: 30.2 + i * 9.8,
        fill: ink,
        "font-family": "ui-monospace, 'Cascadia Mono', monospace",
        "font-size": line.length > 26 ? "7.2" : "8.3",
        "font-weight": "700",
      }, line.slice(0, 32))
    );
  });
}
