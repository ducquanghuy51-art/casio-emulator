/**
 * Plugin: casio-fx580vnx/backend/rust-wasm-v1
 *
 * Wraps the production Rust/WASM `casio-core` engine (`@casio/web-sdk`) into the
 * immutable `@casio/contracts` CalcBackend interface (DES-004).
 */

import { CONTRACT_VERSION, validateDisplayFrame } from "../../../../packages/contracts/src/index.mjs";
import { CasioEmulator } from "../../../../packages/web-sdk/src/index.mjs";

export const PLUGIN_ID = "casio-fx580vnx/backend/rust-wasm-v1";
export const MODEL_ID = "casio-fx580vnx";
export const CONTRACT = CONTRACT_VERSION;

/** casio-core reports the cursor as a UTF-8 byte offset; DisplayFrame consumers index characters. */
function byteOffsetToCharIndex(text, byteOffset) {
  let bytes = 0;
  let index = 0;
  for (const ch of text) {
    if (bytes >= byteOffset) break;
    bytes += new TextEncoder().encode(ch).length;
    index += 1;
  }
  return index;
}

const MENU_ORDER = "123456789ABC";

function normalizeFrame(raw) {
  const frame = raw?.frame ?? raw ?? {};
  const normalized = {
    screen: frame.screen || "NormalInput",
    mode: frame.mode || "Calculate",
    modeCode: frame.modeCode || "1",
    inputLine: frame.inputLine ?? "",
    cursorIndex: Number.isInteger(frame.cursorIndex)
      ? byteOffsetToCharIndex(frame.inputLine ?? "", frame.cursorIndex)
      : (frame.inputLine ?? "").length,
    overwrite: Boolean(frame.overwrite),
    lineNearlyFull: Boolean(frame.lineNearlyFull),
    showingResult: Boolean(frame.showingResult),
    resultScroll: frame.resultScroll ?? 0,
    display: frame.display ?? null,
    outputLines: Array.isArray(frame.outputLines) ? frame.outputLines : [],
    indicators: Array.isArray(frame.indicators) ? frame.indicators : ["IND_MATH", "IND_DEG"],
    scroll: frame.scroll || undefined,
    error: frame.error ?? null,
    // LCDs that do not read `view` highlight this mode of MENU
    selectedIndex: frame.view?.kind === "menu" ? MENU_ORDER.indexOf(frame.view.selected) : undefined,
    baseNRadix: frame.baseNRadix ?? null,
    ioFormat: frame.ioFormat,
    contrast: frame.contrast,
    view: frame.view ?? null,
  };
  const check = validateDisplayFrame(normalized);
  if (!check.ok) {
    throw new Error(`[${PLUGIN_ID}] Invalid DisplayFrame: ${check.errors.join("; ")}`);
  }
  return normalized;
}

/**
 * Factory implementing the @casio/contracts CalcBackend interface.
 */
export async function createBackend(opts = {}) {
  const wasmUrl =
    opts.wasmUrl ?? new URL("../../../../packages/web-sdk/dist/casio_wasm.wasm", import.meta.url);
  const emu = await CasioEmulator.create({
    wasmUrl,
    wasmBytes: opts.wasmBytes,
    wasmModule: opts.wasmModule,
    worker: Boolean(opts.runtime?.worker ?? opts.worker),
    workerUrl: opts.workerUrl,
  });

  let modeCode = "1";
  let keyHistory = [];
  let disposed = false;

  async function refreshFrame() {
    return normalizeFrame(await emu.getFrame());
  }

  return {
    id: PLUGIN_ID,
    modelId: MODEL_ID,

    async pressKey(keyId) {
      if (disposed) throw new Error(`${PLUGIN_ID} has been disposed`);
      keyHistory.push(keyId);
      if (keyHistory.length > 512) keyHistory = keyHistory.slice(-512);
      const resp = await emu.pressKey(keyId);
      const frame = normalizeFrame(resp);
      if (frame.modeCode) modeCode = frame.modeCode;
      return frame;
    },

    async setMode(nextModeCode) {
      if (disposed) throw new Error(`${PLUGIN_ID} has been disposed`);
      modeCode = String(nextModeCode);
      keyHistory = [];
      const resp = await emu.setMode(modeCode);
      return normalizeFrame(resp);
    },

    async getFrame() {
      if (disposed) throw new Error(`${PLUGIN_ID} has been disposed`);
      return refreshFrame();
    },

    async exportState() {
      if (disposed) throw new Error(`${PLUGIN_ID} has been disposed`);
      const frame = await refreshFrame();
      return {
        modelId: MODEL_ID,
        sourceBackend: PLUGIN_ID,
        modeCode: frame.modeCode || modeCode,
        keyHistory: [...keyHistory],
        lastFrame: frame,
      };
    },

    async importState(snapshot) {
      if (disposed) throw new Error(`${PLUGIN_ID} has been disposed`);
      if (!snapshot || typeof snapshot !== "object") return;
      await emu.resetAll();
      keyHistory = [];
      modeCode = snapshot.modeCode ? String(snapshot.modeCode) : "1";
      if (modeCode !== "1") {
        await emu.setMode(modeCode);
      }
      if (Array.isArray(snapshot.keyHistory) && snapshot.keyHistory.length > 0) {
        for (const k of snapshot.keyHistory) {
          await emu.pressKey(k);
          keyHistory.push(k);
        }
      }
    },

    async resetAll() {
      if (disposed) throw new Error(`${PLUGIN_ID} has been disposed`);
      keyHistory = [];
      modeCode = "1";
      await emu.resetAll();
      return refreshFrame();
    },

    async dispose() {
      if (!disposed) {
        disposed = true;
        await emu.dispose();
      }
    },
  };
}

export default createBackend;
