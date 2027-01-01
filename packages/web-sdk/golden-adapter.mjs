/**
 * Node.js Golden Keystroke Test Adapter backed by WebAssembly (`packages/web-sdk/dist/casio_wasm.wasm`).
 *
 * Usage:
 *   node scripts/run-golden-tests.mjs --adapter ./packages/web-sdk/golden-adapter.mjs
 */

import { CasioEmulator } from "./src/index.mjs";

export async function createGoldenAdapter() {
  const emu = await CasioEmulator.create();
  return {
    async resetAll() {
      emu.resetAll();
    },
    async applySetup(setup) {
      return emu.applySetup(setup);
    },
    async setMode(mode) {
      return emu.setMode(mode);
    },
    async runKeystrokes(keystrokes) {
      return emu.pressSequence(keystrokes);
    },
    async close() {
      emu.dispose();
    },
  };
}
