/**
 * Node.js Conformance Test Adapter backed by WebAssembly (`packages/web-sdk/dist/casio_wasm.wasm`).
 *
 * Usage:
 *   node tests/conformance/runner.mjs --adapter ./packages/web-sdk/conformance-adapter.mjs
 */

import { CasioEmulator } from "./src/index.mjs";

export async function createAdapter() {
  const emu = await CasioEmulator.create();
  process.on("exit", () => emu.dispose());

  return {
    resetAll() {
      emu.resetAll();
    },
    applySetup(setup) {
      emu.applySetup(setup);
    },
    setMode(mode) {
      emu.setMode(mode);
    },
    async execute(testCase) {
      return emu.executeConformance(testCase);
    },
    dispose() {
      emu.dispose();
    },
  };
}
