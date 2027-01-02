import test from "node:test";
import assert from "node:assert/strict";

import { CONTRACT_VERSION, PLUGIN_KINDS } from "../../contracts/src/index.mjs";
import { CalcComposer, PluginRegistry } from "../src/index.mjs";
import { createBackend as createWasmBackend } from "../../../models/casio-fx580vnx/backends/rust-wasm-v1/index.mjs";

const WASM = "m/backend/wasm";
const JS = "m/backend/js";

function makeBackend(id, name) {
  const frame = { screen: "NormalInput", mode: "Calculate", display: name };
  const ret = () => frame;
  return { id, modelId: "m", pressKey: ret, setMode: ret, getFrame: ret, exportState: () => ({}), importState() {}, resetAll: ret, dispose() {} };
}

function setup({ allowCspFallback, wasmFactory, glass = [], shellSelections = [] }) {
  const registry = new PluginRegistry();
  const base = { schemaVersion: "1.0.0", contractVersion: CONTRACT_VERSION };
  registry.registerModel({
    ...base, modelId: "m", displayName: "M", vendor: "V", lcdLogicalSize: { width: 192, height: 63 },
    defaultPlugins: { backend: WASM, faceplate: "m/faceplate/f", lcd: "m/lcd/dark" },
    plugins: { backends: [WASM, JS], faceplates: ["m/faceplate/f"], lcds: ["m/lcd/dark", "m/lcd/plain"] },
  });
  const reg = (id, kind, factory, capabilities = []) =>
    registry.registerPlugin(
      { ...base, version: "1.0.0", id, kind, modelId: kind === "shell" ? "*" : "m", displayName: id, entry: "./index.mjs", capabilities },
      factory
    );
  reg(WASM, PLUGIN_KINDS.BACKEND, wasmFactory, ["wasm"]);
  reg(JS, PLUGIN_KINDS.BACKEND, () => makeBackend(JS, "js"), ["csp-safe"]);
  reg("m/faceplate/f", PLUGIN_KINDS.FACEPLATE, () => ({
    lcdSlot: {}, lcdLogicalSize: { width: 192, height: 63 }, flashKey() {}, destroy() {},
    setLcdBackground: (hex) => glass.push(hex),
  }));
  reg("m/lcd/dark", PLUGIN_KINDS.LCD, (slot, ctx) => {
    ctx.onBackgroundChange("#060a10");
    return { render() {}, destroy() {} };
  });
  reg("m/lcd/plain", PLUGIN_KINDS.LCD, () => ({ render() {}, destroy() {} }));
  reg("shell/s", PLUGIN_KINDS.SHELL, () => ({
    faceplateSlot: {}, presenterLcdSlot: null, onFrame() {}, onKeyEvent() {}, destroy() {},
    onSelectionChange: ({ selection }) => shellSelections.push(selection.backend),
  }));
  return new CalcComposer({
    rootEl: {}, registry,
    targetConfig: {
      schemaVersion: "1.0.0", targetId: "t", appName: "T", mode: "multi-config",
      defaultSelection: { model: "m", backend: WASM, faceplate: "m/faceplate/f", lcd: "m/lcd/dark", shell: "shell/s" },
      include: { models: ["m"], backends: [WASM, JS], faceplates: ["m/faceplate/f"], lcds: ["m/lcd/dark", "m/lcd/plain"], shells: ["shell/s"] },
      ui: { showModelSwitcher: false, showFaceplateSwitcher: false, showLcdSwitcher: true, showShellSwitcher: false, showBackendSwitcher: true },
      runtime: { allowCspFallback },
    },
  });
}

async function withWasmBlocked(fn) {
  const original = WebAssembly.Module;
  const { warn } = console;
  WebAssembly.Module = function Blocked() { throw new WebAssembly.CompileError("blocked by CSP"); };
  console.warn = () => {};
  try {
    await fn();
  } finally {
    WebAssembly.Module = original;
    console.warn = warn;
  }
}

const failing = () => { throw new Error("cannot start"); };

test("blocked WebAssembly + allowCspFallback boots the csp-safe backend and tells the shell", async () => {
  await withWasmBlocked(async () => {
    const shellSelections = [];
    const composer = setup({ allowCspFallback: true, wasmFactory: failing, shellSelections });
    const frame = await composer.mount();
    assert.equal(frame.display, "js");
    assert.equal(composer.selection.backend, JS);
    assert.deepEqual(shellSelections, [JS]);
    await composer.swapBackend(WASM);
    assert.equal(composer.selection.backend, JS);
  });
});

test("no fallback when the target forbids it, or when WebAssembly works and the backend itself is broken", async () => {
  await withWasmBlocked(() =>
    assert.rejects(setup({ allowCspFallback: false, wasmFactory: failing }).mount(), /cannot start/)
  );
  await assert.rejects(setup({ allowCspFallback: true, wasmFactory: failing }).mount(), /cannot start/);
});

test("faceplate glass follows the LCD background and resets when the LCD is swapped", async () => {
  const glass = [];
  const composer = setup({ allowCspFallback: false, wasmFactory: () => makeBackend(WASM, "wasm"), glass });
  await composer.mount();
  assert.deepEqual(glass, ["#060a10"]);
  await composer.swapLcd("m/lcd/plain");
  assert.equal(glass.at(-1), null);
});

test("rust-wasm-v1 reports the cursor in characters, not UTF-8 bytes", async () => {
  const backend = await createWasmBackend();
  const cursorAfter = async (...keys) => {
    let frame;
    for (const k of keys) frame = await backend.pressKey(`KEY_${k}`);
    return [frame.inputLine, frame.cursorIndex];
  };
  assert.deepEqual(await cursorAfter("SQRT"), ["√()", 2]);
  assert.deepEqual(await cursorAfter("2"), ["√(2)", 3]);
  assert.deepEqual(await cursorAfter("RIGHT", "SQR", "MUL"), ["√(2)²×", 6]);
  await backend.dispose();
});
