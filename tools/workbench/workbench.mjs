/**
 * Component Workbench — Standalone Isolated Dev & Test Harness (DES-004 §4, PLAN-004 P2)
 *
 * Allows developing and testing ANY single plugin part completely independently:
 *   - ?part=lcd       -> Mounts ONLY LcdPlugin with 8 DisplayFrame fixtures (0 Faceplate, 0 Backend)
 *   - ?part=faceplate -> Mounts ONLY FaceplatePlugin with green <lcd-slot> stub + key log (0 LCD, 0 Backend)
 *   - ?part=shell     -> Mounts ONLY ShellPlugin with dummy calculator box on 4 viewports (0 Model)
 *   - ?smoke=1        -> Runs automated Gate P3 headless mount/interact/destroy smoke suite
 */

import {
  assertFaceplateContract,
  assertLcdContract,
  assertShellContract,
  validateDisplayFrame,
} from "../../packages/contracts/src/index.mjs";
import { DISPLAY_FRAME_FIXTURES, getFixtureById } from "./fixtures/display-frames.mjs";

const SVG_NS = "http://www.w3.org/2000/svg";

// Dynamic plugin catalog (extended cleanly as new variants are added in P3/P4)
export const WORKBENCH_CATALOG = {
  lcd: [
    {
      id: "casio-fx580vnx/lcd/stn-pixel-exact-192x63",
      label: "fx-580VN X · STN Pixel-Exact 194×73 (0-Diff ROM)",
      load: () => import("../../models/casio-fx580vnx/lcds/stn-pixel-exact-192x63/index.mjs"),
    },
    {
      id: "casio-fx580vnx/lcd/stn-classic-192x63",
      label: "fx-580VN X · STN Classic 192×63",
      load: () => import("../../models/casio-fx580vnx/lcds/stn-classic-192x63/index.mjs"),
    },
    {
      id: "casio-fx580vnx/lcd/stn-math2d-svg",
      label: "fx-580VN X · STN Math2D SVG (2D Phân số / Căn thức)",
      load: () => import("../../models/casio-fx580vnx/lcds/stn-math2d-svg/index.mjs"),
    },
    {
      id: "casio-fx580vnx/lcd/high-contrast-oled",
      label: "fx-580VN X · High-Contrast OLED (Pixel-Exact Dark Mode)",
      load: () => import("../../models/casio-fx580vnx/lcds/high-contrast-oled/index.mjs"),
    },
  ],
  faceplate: [
    {
      id: "casio-fx580vnx/faceplate/hybrid-signature",
      label: "fx-580VN X · Hybrid Signature (Carbon + Chrome)",
      load: () => import("../../models/casio-fx580vnx/faceplates/hybrid-signature/index.mjs"),
    },
    {
      id: "casio-fx580vnx/faceplate/emulator-clean",
      label: "fx-580VN X · Emulator Clean (Matte #4B4D4A)",
      load: () => import("../../models/casio-fx580vnx/faceplates/emulator-clean/index.mjs"),
    },
    {
      id: "casio-fx580vnx/faceplate/rune-armor",
      label: "fx-580VN X · Rune Armor (Gold + Cyan Glow)",
      load: () => import("../../models/casio-fx580vnx/faceplates/rune-armor/index.mjs"),
    },
  ],
  shell: [
    {
      id: "shell/desktop-studio",
      label: "Shell · Desktop Studio",
      load: () => import("../../shells/desktop-studio/index.mjs"),
    },
    {
      id: "shell/tablet-split",
      label: "Shell · Tablet Split",
      load: () => import("../../shells/tablet-split/index.mjs"),
    },
    {
      id: "shell/mobile-onehand",
      label: "Shell · Mobile One-Hand",
      load: () => import("../../shells/mobile-onehand/index.mjs"),
    },
    {
      id: "shell/compact-widget",
      label: "Shell · Compact Widget",
      load: () => import("../../shells/compact-widget/index.mjs"),
    },
  ],
};

function renderDecoupledLcdSlotStub(svgSlot, lastKeyText = "Press any key...") {
  svgSlot.replaceChildren();
  const mk = (tag, attrs, text = null) => {
    const n = document.createElementNS(SVG_NS, tag);
    for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, String(v));
    if (text !== null) n.textContent = text;
    return n;
  };
  svgSlot.append(
    mk("rect", { x: 0, y: 0, width: 192, height: 63, fill: "#064E3B" }),
    mk("rect", {
      x: 2,
      y: 2,
      width: 188,
      height: 59,
      fill: "none",
      stroke: "#34D399",
      "stroke-width": 1.4,
      "stroke-dasharray": "4 2.5",
    }),
    mk(
      "text",
      {
        x: 96,
        y: 22,
        "text-anchor": "middle",
        fill: "#A7F3D0",
        "font-family": "ui-monospace, Menlo, monospace",
        "font-size": 9.5,
        "font-weight": "700",
      },
      "<lcd-slot> 192×63 STUB"
    ),
    mk(
      "text",
      {
        x: 96,
        y: 38,
        "text-anchor": "middle",
        fill: "#6EE7B7",
        "font-family": "ui-monospace, Menlo, monospace",
        "font-size": 8.0,
      },
      "0 LCD Plugin · 0 Backend"
    ),
    mk(
      "text",
      {
        x: 96,
        y: 54,
        "text-anchor": "middle",
        fill: "#FDE68A",
        "font-family": "ui-monospace, Menlo, monospace",
        "font-size": 9.2,
        "font-weight": "700",
      },
      lastKeyText
    )
  );
}

/**
 * Headless Gate P3 Smoke Test Runner (?smoke=1)
 * Mounts, exercises, and cleanly destroys EVERY isolated plugin type with 0 cross-dependencies.
 */
async function runGateP3SmokeSuite() {
  const stage = document.getElementById("wb-stage");
  const checks = [];
  const errors = [];

  const record = (name, ok, detail = "") => {
    checks.push({ name, ok, detail });
    if (!ok) errors.push(`${name}: ${detail}`);
  };

  try {
    // 1. Isolated LCD smoke test across all 8 DisplayFrame fixtures
    for (const item of WORKBENCH_CATALOG.lcd) {
      const mod = await item.load();
      const host = document.createElement("div");
      host.style.width = "384px";
      host.style.height = "126px";
      stage.replaceChildren(host);

      const lcd = await mod.mountLcd(host, { logicalSize: { width: 192, height: 63 }, role: "workbench" });
      assertLcdContract(lcd, item.id);

      let renderedCount = 0;
      for (const fx of DISPLAY_FRAME_FIXTURES) {
        if (!validateDisplayFrame(fx.frame).ok) throw new Error(`Invalid fixture ${fx.id}`);
        lcd.render(fx.frame);
        const svg = host.querySelector("svg");
        const canvas = host.querySelector("canvas[data-lcd-canvas='true']");
        const hasVector = Boolean(svg && svg.querySelectorAll("text, rect, path, use, polygon").length > 0);
        const hasPixelCanvas = Boolean(canvas && canvas.width === 582 && canvas.height === 219);
        if (!hasVector && !hasPixelCanvas) {
          throw new Error(`LCD ${item.id} rendered empty DOM for fixture ${fx.id}`);
        }
        renderedCount += 1;
      }
      const isPixelExact = Boolean(host.querySelector('svg[data-pixel-exact="true"] canvas[data-lcd-canvas="true"]'));
      const hasMathSymbol = isPixelExact || Boolean(host.querySelector("symbol#lcd-ind-math"));
      lcd.destroy();
      const cleanAfterDestroy = host.children.length === 0;
      record(
        `lcd:${item.id}`,
        renderedCount === 8 && hasMathSymbol && cleanAfterDestroy,
        `fixtures=${renderedCount}/8, pixelExact=${isPixelExact}, selfContainedMathIcon=${hasMathSymbol}, cleanDestroy=${cleanAfterDestroy}`
      );
    }

    // 2. Isolated Faceplate smoke test (0 LCD, 0 Backend)
    for (const item of WORKBENCH_CATALOG.faceplate) {
      const mod = await item.load();
      const host = document.createElement("div");
      host.style.width = "360px";
      stage.replaceChildren(host);

      const pressedKeys = [];
      const fp = await mod.mountFaceplate(host, {
        model: { modelId: "casio-fx580vnx", lcdLogicalSize: { width: 192, height: 63 } },
        onKeyPress: (k) => pressedKeys.push(k),
      });
      assertFaceplateContract(fp, item.id);
      renderDecoupledLcdSlotStub(fp.lcdSlot, "SMOKE STUB");

      const keysMounted = host.querySelectorAll("[data-key-id]").length;
      const hasSlot = Boolean(host.querySelector('[data-lcd-slot="true"]'));
      const heavyFonts = Array.from(host.querySelectorAll("svg text")).filter(
        (t) => Number(t.getAttribute("font-weight") || 0) >= 800
      ).length;

      for (const k of ["KEY_7", "KEY_PLUS", "KEY_EQ"]) {
        const node = host.querySelector(`[data-key-id="${k}"]`);
        if (!node) throw new Error(`Missing key ${k}`);
        node.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true, cancelable: true }));
      }
      fp.flashKey("KEY_EQ");
      fp.setHighlight("KEY_EQ", true);
      fp.destroy();
      const cleanAfterDestroy = host.children.length === 0;

      record(
        `faceplate:${item.id}`,
        keysMounted === 50 && hasSlot && heavyFonts === 0 && pressedKeys.join(",") === "KEY_7,KEY_PLUS,KEY_EQ" && cleanAfterDestroy,
        `keys=${keysMounted}/50, lcdSlot=${hasSlot}, heavyFonts=${heavyFonts}, pressed=[${pressedKeys.join(",")}], cleanDestroy=${cleanAfterDestroy}`
      );
    }

    // 3. Isolated Shell smoke tests across ALL 4 shells (0 Model, 0 Faceplate, 0 LCD)
    for (const item of WORKBENCH_CATALOG.shell) {
      const mod = await item.load();
      const host = document.createElement("div");
      stage.replaceChildren(host);

      // Test single-config (all switchers hidden)
      const singleShell = await mod.mountShell(host, {
        targetConfig: { appName: "Single Smoke" },
        uiFlags: {
          showModelSwitcher: false,
          showFaceplateSwitcher: false,
          showLcdSwitcher: false,
          showShellSwitcher: false,
          showBackendSwitcher: false,
        },
        selection: { model: "dummy", backend: "b", faceplate: "f", lcd: "l", shell: item.id },
        availableOptions: { models: [], backends: [], faceplates: [], lcds: [], shells: [] },
        composerApi: {},
      });
      assertShellContract(singleShell, item.id);
      const singleSelects = host.querySelectorAll("select").length;
      const hasFaceplateSlot = Boolean(singleShell.faceplateSlot);
      singleShell.destroy();
      const cleanSingle = host.children.length === 0;

      // Test super-app (all switchers visible)
      const superShell = await mod.mountShell(host, {
        targetConfig: { appName: "Super Smoke" },
        uiFlags: {
          showModelSwitcher: true,
          showFaceplateSwitcher: true,
          showLcdSwitcher: true,
          showShellSwitcher: true,
          showBackendSwitcher: true,
        },
        selection: { model: "m1", backend: "b1", faceplate: "f1", lcd: "l1", shell: item.id },
        availableOptions: {
          models: [{ modelId: "m1", displayName: "M1" }, { modelId: "m2", displayName: "M2" }],
          backends: [{ id: "b1", displayName: "B1" }, { id: "b2", displayName: "B2" }],
          faceplates: [{ id: "f1", displayName: "F1" }, { id: "f2", displayName: "F2" }],
          lcds: [{ id: "l1", displayName: "L1" }, { id: "l2", displayName: "L2" }],
          shells: [{ id: "s1", displayName: "S1" }, { id: "s2", displayName: "S2" }],
        },
        composerApi: {
          swapModel() {},
          swapBackend() {},
          swapFaceplate() {},
          swapLcd() {},
          swapShell() {},
        },
      });
      const superSelects = host.querySelectorAll("select").length;
      superShell.destroy();
      const cleanSuper = host.children.length === 0;

      record(
        `shell:${item.id}`,
        hasFaceplateSlot && singleSelects === 0 && superSelects === 5 && cleanSingle && cleanSuper,
        `singleSelects=${singleSelects}, superSelects=${superSelects}, cleanDestroy=${cleanSingle && cleanSuper}`
      );
    }
  } catch (err) {
    errors.push(`Uncaught smoke exception: ${err?.stack || err?.message || String(err)}`);
  }

  const out = document.createElement("script");
  out.id = "p3-smoke-result";
  out.type = "application/json";
  out.textContent = JSON.stringify({ ok: errors.length === 0, checks, errors }, null, 2);
  document.body.appendChild(out);
}

/**
 * Interactive Workbench UI
 */
async function initInteractiveWorkbench() {
  const params = new URLSearchParams(window.location.search);
  if (params.get("smoke") === "1") {
    await runGateP3SmokeSuite();
    return;
  }

  const partTabs = document.getElementById("wb-tabs");
  const pluginSelect = document.getElementById("wb-plugin-select");
  const stage = document.getElementById("wb-stage");
  const inspector = document.getElementById("wb-inspector");

  let activePart = params.get("part") || "lcd";
  if (!WORKBENCH_CATALOG[activePart]) activePart = "lcd";
  let activeId = params.get("id") || WORKBENCH_CATALOG[activePart][0].id;
  let activeCleanup = null;

  function setStatus(msg) {
    const el = document.getElementById("wb-status");
    if (el) el.textContent = msg;
  }

  function populatePluginSelect() {
    pluginSelect.replaceChildren();
    const list = WORKBENCH_CATALOG[activePart];
    if (!list.some((x) => x.id === activeId)) activeId = list[0].id;
    for (const item of list) {
      const opt = document.createElement("option");
      opt.value = item.id;
      opt.textContent = item.label;
      if (item.id === activeId) opt.selected = true;
      pluginSelect.appendChild(opt);
    }
    for (const btn of partTabs.querySelectorAll("button[data-part]")) {
      btn.classList.toggle("active", btn.dataset.part === activePart);
    }
  }

  async function mountActive() {
    if (activeCleanup) {
      activeCleanup();
      activeCleanup = null;
    }
    stage.replaceChildren();
    inspector.replaceChildren();

    const item = WORKBENCH_CATALOG[activePart].find((x) => x.id === activeId) || WORKBENCH_CATALOG[activePart][0];
    const mod = await item.load();

    if (activePart === "lcd") {
      const frameHost = document.createElement("div");
      frameHost.className = "wb-lcd-frame";
      stage.appendChild(frameHost);

      const lcd = await mod.mountLcd(frameHost, { logicalSize: { width: 192, height: 63 }, role: "workbench" });
      let curFx = getFixtureById(params.get("fixture") || "calc-idle");
      lcd.render(curFx.frame);
      setStatus(`Isolated LCD: ${item.id} · 0 Faceplate · 0 Backend`);

      const fxGroup = document.createElement("div");
      fxGroup.className = "wb-btn-grid";
      const jsonBox = document.createElement("textarea");
      jsonBox.className = "wb-json";
      jsonBox.value = JSON.stringify(curFx.frame, null, 2);

      for (const fx of DISPLAY_FRAME_FIXTURES) {
        const b = document.createElement("button");
        b.className = "wb-pill";
        b.textContent = fx.label;
        b.addEventListener("click", () => {
          curFx = fx;
          jsonBox.value = JSON.stringify(fx.frame, null, 2);
          lcd.render(fx.frame);
        });
        fxGroup.appendChild(b);
      }

      const themeRow = document.createElement("div");
      themeRow.className = "wb-row";
      for (const t of ["stn-classic", "stn-mint", "stn-amber"]) {
        const b = document.createElement("button");
        b.className = "wb-pill";
        b.textContent = `Theme: ${t}`;
        b.addEventListener("click", () => lcd.setTheme?.(t));
        themeRow.appendChild(b);
      }

      const applyBtn = document.createElement("button");
      applyBtn.className = "wb-pill primary";
      applyBtn.textContent = "Render Custom DisplayFrame JSON";
      applyBtn.addEventListener("click", () => {
        try {
          const parsed = JSON.parse(jsonBox.value);
          const check = validateDisplayFrame(parsed);
          if (!check.ok) throw new Error(check.errors.join("; "));
          lcd.render(parsed);
          setStatus(`Custom DisplayFrame rendered (${parsed.screen})`);
        } catch (err) {
          setStatus(`Invalid JSON: ${err.message}`);
        }
      });

      inspector.append(fxGroup, themeRow, jsonBox, applyBtn);
      activeCleanup = () => lcd.destroy();
    } else if (activePart === "faceplate") {
      const fpWrap = document.createElement("div");
      fpWrap.className = "wb-fp-frame";
      stage.appendChild(fpWrap);

      const logList = document.createElement("div");
      logList.className = "wb-keylog";
      let count = 0;

      let fpHandle = null;
      fpHandle = await mod.mountFaceplate(fpWrap, {
        model: { modelId: "casio-fx580vnx", lcdLogicalSize: { width: 192, height: 63 } },
        onKeyPress: (keyId) => {
          count += 1;
          renderDecoupledLcdSlotStub(fpHandle.lcdSlot, `LAST KEY: ${keyId} (#${count})`);
          const chip = document.createElement("span");
          chip.className = "wb-chip";
          chip.textContent = `${count}. ${keyId}`;
          logList.prepend(chip);
        },
      });
      renderDecoupledLcdSlotStub(fpHandle.lcdSlot, "Click any key -> logs here");
      setStatus(`Isolated Faceplate: ${item.id} (${fpHandle.keyCount} keys) · 0 LCD · 0 Backend`);

      const info = document.createElement("div");
      info.className = "wb-note";
      info.textContent = `Mounted ${fpHandle.keyCount} physical keys. The green rectangle inside Z2 is a decoupled <lcd-slot> diagnostic stub proving 0 LCD dependency.`;
      inspector.append(info, logList);
      activeCleanup = () => fpHandle.destroy();
    } else if (activePart === "shell") {
      let modePreset = "super-app";
      let viewportW = "100%";
      let shellHandle = null;

      const shellBox = document.createElement("div");
      shellBox.className = "wb-shell-frame";
      stage.appendChild(shellBox);

      const remountShell = async () => {
        if (shellHandle) shellHandle.destroy();
        shellBox.style.maxWidth = viewportW;
        const uiFlags =
          modePreset === "single-config"
            ? { showModelSwitcher: false, showFaceplateSwitcher: false, showLcdSwitcher: false, showShellSwitcher: false, showBackendSwitcher: false }
            : modePreset === "multi-config"
              ? { showModelSwitcher: false, showFaceplateSwitcher: true, showLcdSwitcher: true, showShellSwitcher: true, showBackendSwitcher: false }
              : { showModelSwitcher: true, showFaceplateSwitcher: true, showLcdSwitcher: true, showShellSwitcher: true, showBackendSwitcher: true };

        shellHandle = await mod.mountShell(shellBox, {
          targetConfig: { appName: `Shell Workbench (${modePreset})` },
          uiFlags,
          selection: { model: "dummy-a", backend: "b1", faceplate: "f1", lcd: "l1", shell: item.id },
          availableOptions: {
            models: [{ modelId: "dummy-a", displayName: "Dummy Model A" }, { modelId: "dummy-b", displayName: "Dummy Model B" }],
            backends: [{ id: "b1", displayName: "Dummy Backend 1" }, { id: "b2", displayName: "Dummy Backend 2" }],
            faceplates: [{ id: "f1", displayName: "Dummy Faceplate 1" }, { id: "f2", displayName: "Dummy Faceplate 2" }],
            lcds: [{ id: "l1", displayName: "Dummy LCD 1" }, { id: "l2", displayName: "Dummy LCD 2" }],
            shells: WORKBENCH_CATALOG.shell.map((s) => ({ id: s.id, displayName: s.label })),
          },
          composerApi: {
            swapModel: (v) => setStatus(`Shell emitted swapModel("${v}")`),
            swapBackend: (v) => setStatus(`Shell emitted swapBackend("${v}")`),
            swapFaceplate: (v) => setStatus(`Shell emitted swapFaceplate("${v}")`),
            swapLcd: (v) => setStatus(`Shell emitted swapLcd("${v}")`),
            swapShell: (v) => setStatus(`Shell emitted swapShell("${v}")`),
          },
        });

        // Fill slots with dummy boxes (0 real Model/Faceplate/LCD!)
        shellHandle.faceplateSlot.innerHTML =
          '<div style="width:100%;max-width:320px;aspect-ratio:268/569;border:2px dashed #38BDF8;border-radius:16px;background:rgba(56,189,248,0.08);display:flex;align-items:center;justify-content:center;text-align:center;padding:16px;color:#BAE6FD;font-family:monospace;font-size:13px;">DUMMY FACEPLATE SLOT<br/>(0 Real Model Loaded)</div>';
        if (shellHandle.presenterLcdSlot) {
          shellHandle.presenterLcdSlot.innerHTML =
            '<div style="width:100%;height:100%;display:flex;align-items:center;justify-content:center;background:#064E3B;color:#A7F3D0;font-family:monospace;font-size:12px;">DUMMY PRESENTER LCD SLOT</div>';
        }
        setStatus(`Isolated Shell: ${item.id} · mode=${modePreset} · viewport=${viewportW}`);
      };

      const vpRow = document.createElement("div");
      vpRow.className = "wb-row";
      for (const [lbl, w] of [["Desktop (100%)", "100%"], ["Tablet (820px)", "820px"], ["Mobile (390px)", "390px"], ["Compact (310px)", "310px"]]) {
        const b = document.createElement("button");
        b.className = "wb-pill";
        b.textContent = lbl;
        b.addEventListener("click", () => {
          viewportW = w;
          void remountShell();
        });
        vpRow.appendChild(b);
      }

      const modeRow = document.createElement("div");
      modeRow.className = "wb-row";
      for (const m of ["single-config", "multi-config", "super-app"]) {
        const b = document.createElement("button");
        b.className = "wb-pill";
        b.textContent = `Publish Mode: ${m}`;
        b.addEventListener("click", () => {
          modePreset = m;
          void remountShell();
        });
        modeRow.appendChild(b);
      }

      inspector.append(vpRow, modeRow);
      await remountShell();
      activeCleanup = () => shellHandle?.destroy();
    }
  }

  partTabs.addEventListener("click", (e) => {
    const btn = e.target.closest("button[data-part]");
    if (!btn) return;
    activePart = btn.dataset.part;
    populatePluginSelect();
    void mountActive();
  });

  pluginSelect.addEventListener("change", () => {
    activeId = pluginSelect.value;
    void mountActive();
  });

  populatePluginSelect();
  await mountActive();
}

void initInteractiveWorkbench();
