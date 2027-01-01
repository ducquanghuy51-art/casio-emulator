/**
 * Web Worker entrypoint for `@casio/web-sdk`.
 * Runs `casio_wasm.wasm` off the UI thread so heavy numerical operations
 * (Gauss-Kronrod ∫, Richardson d/dx, SOLVE, 45-row Table) never block rendering.
 */

import { CasioEmulator } from "./index.mjs";

let engine = null;

self.onmessage = async (event) => {
  const { id, method, args = {} } = event.data;
  try {
    if (method === "init") {
      if (engine) engine.dispose();
      engine = await CasioEmulator.create({
        worker: false,
        wasmUrl: args.wasmUrl,
        wasmBytes: args.wasmBytes,
      });
      self.postMessage({ id, ok: true, result: { ready: true } });
      return;
    }

    if (!engine) {
      throw new Error("Casio Web Worker not initialized; send 'init' first");
    }

    let result;
    switch (method) {
      case "resetAll":
        engine.resetAll();
        result = { ok: true };
        break;
      case "applySetup":
        result = engine.applySetup(args.setup);
        break;
      case "setMode":
        result = engine.setMode(args.mode);
        break;
      case "getState":
        result = engine.getState();
        break;
      case "getFrame":
        result = engine.getFrame();
        break;
      case "pressKey":
        result = engine.pressKey(args.keyId);
        break;
      case "pressKeyCode":
        result = engine.pressKeyCode(args.code);
        break;
      case "pressSequence":
        result = engine.pressSequence(args.keyIds);
        break;
      case "evaluateExpression":
        result = engine.evaluateExpression(args.expr);
        break;
      case "executeConformance":
        result = engine.executeConformance(args.testCase);
        break;
      case "dispatch":
        result = engine.dispatch(args.payload);
        break;
      default:
        throw new Error(`Unknown Casio Web Worker method '${method}'`);
    }

    self.postMessage({ id, ok: true, result });
  } catch (err) {
    self.postMessage({
      id,
      ok: false,
      error: err instanceof Error ? err.message : String(err),
    });
  }
};
