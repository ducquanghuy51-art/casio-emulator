/**
 * @casio/web-sdk — Zero-dependency WebAssembly wrapper for Casio fx-580VN X (`casio-core`).
 *
 * Works identically in:
 *   - Browser Main Thread (`WebAssembly.instantiate`)
 *   - Browser Web Worker (`CasioEmulator.create({ worker: true })` so heavy ∫/SOLVE never blocks UI)
 *   - Node.js ESM (`conformance-adapter.mjs`, `golden-adapter.mjs`, `check-parity.mjs`)
 */

const textEncoder = new TextEncoder();
const textDecoder = new TextDecoder("utf-8");

let cachedModulePromise = null;

async function loadDefaultWasmBytes(wasmUrl) {
  const url = wasmUrl ?? new URL("../dist/casio_wasm.wasm", import.meta.url);
  if (typeof process !== "undefined" && process.versions?.node) {
    const fs = await import("node:fs");
    const { fileURLToPath } = await import("node:url");
    const filePath = url instanceof URL ? fileURLToPath(url) : url;
    return fs.readFileSync(filePath);
  }
  const resp = await fetch(url);
  if (!resp.ok) {
    throw new Error(`Failed to fetch casio_wasm.wasm (${resp.status} ${resp.statusText})`);
  }
  return new Uint8Array(await resp.arrayBuffer());
}

async function compileWasmModule(options = {}) {
  if (options.wasmModule instanceof WebAssembly.Module) {
    return options.wasmModule;
  }
  if (options.wasmBytes) {
    return WebAssembly.compile(options.wasmBytes);
  }
  if (!options.wasmUrl && cachedModulePromise) {
    return cachedModulePromise;
  }
  const promise = loadDefaultWasmBytes(options.wasmUrl).then((bytes) =>
    WebAssembly.compile(bytes)
  );
  if (!options.wasmUrl) {
    cachedModulePromise = promise;
  }
  return promise;
}

/**
 * Low-level synchronous handle over an instantiated `casio_wasm.wasm` module.
 */
export class WasmCasioInstance {
  constructor(instance) {
    this._instance = instance;
    this._exports = instance.exports;
    this._handle = this._exports.casio_wasm_new();
    this._disposed = false;
  }

  _assertAlive() {
    if (this._disposed || !this._handle) {
      throw new Error("CasioEmulator instance has been disposed");
    }
  }

  _readResponse(len) {
    if (len === 0) {
      return { status: "error", errorCode: "Argument ERROR", detail: "empty WASM response" };
    }
    const respPtr = this._exports.casio_wasm_response_ptr(this._handle);
    const bytes = new Uint8Array(this._exports.memory.buffer, respPtr, len);
    const text = textDecoder.decode(bytes);
    return JSON.parse(text);
  }

  dispatchRaw(reqJsonString) {
    this._assertAlive();
    const encoded = textEncoder.encode(reqJsonString);
    const reqPtr = this._exports.casio_wasm_alloc(encoded.length);
    if (encoded.length > 0 && reqPtr === 0) {
      throw new Error("WASM linear-memory allocation failed");
    }
    try {
      if (encoded.length > 0) {
        new Uint8Array(this._exports.memory.buffer, reqPtr, encoded.length).set(encoded);
      }
      const respLen = this._exports.casio_wasm_dispatch(this._handle, reqPtr, encoded.length);
      if (respLen === 0) {
        return '{"status":"error","errorCode":"Argument ERROR","detail":"empty WASM response"}';
      }
      const respPtr = this._exports.casio_wasm_response_ptr(this._handle);
      return textDecoder.decode(new Uint8Array(this._exports.memory.buffer, respPtr, respLen));
    } finally {
      if (encoded.length > 0) {
        this._exports.casio_wasm_dealloc(reqPtr, encoded.length);
      }
    }
  }

  dispatch(payload) {
    return JSON.parse(this.dispatchRaw(JSON.stringify(payload)));
  }

  resetAll() {
    this._assertAlive();
    this._exports.casio_wasm_reset_all(this._handle);
  }

  applySetup(setup) {
    return this.dispatch({ cmd: "apply_setup", setup });
  }

  setMode(mode) {
    return this.dispatch({ cmd: "set_mode", mode });
  }

  getState() {
    return this.dispatch({ cmd: "get_state" });
  }

  getFrame() {
    return this.dispatch({ cmd: "get_frame" });
  }

  pressKey(keyId) {
    return this.dispatch({ cmd: "press_key", key: keyId });
  }

  pressKeyCode(code) {
    this._assertAlive();
    const respLen = this._exports.casio_wasm_press_key(this._handle, code & 0xff);
    return this._readResponse(respLen);
  }

  pressSequence(keyIds) {
    return this.dispatch({ cmd: "run_keystrokes", keystrokes: keyIds });
  }

  evaluateExpression(expr) {
    return this.dispatch({ cmd: "evaluate", expression: expr });
  }

  executeConformance(testCase) {
    return this.dispatch({ cmd: "execute_conformance", testCase });
  }

  dispose() {
    if (!this._disposed && this._handle) {
      this._exports.casio_wasm_free(this._handle);
      this._handle = 0;
      this._disposed = true;
    }
  }
}

/**
 * Asynchronous Web Worker client (offloads ∫ / SOLVE / Table off the browser Main Thread,
 * supports hard cancellation via `dispose()` / `restart()`).
 */
export class CasioWorkerClient {
  constructor(worker) {
    this._worker = worker;
    this._nextId = 1;
    this._pending = new Map();
    this._disposed = false;

    this._worker.onmessage = (event) => {
      const { id, ok, result, error } = event.data;
      const entry = this._pending.get(id);
      if (!entry) return;
      this._pending.delete(id);
      if (ok) entry.resolve(result);
      else entry.reject(new Error(error || "Worker command failed"));
    };

    this._worker.onerror = (err) => {
      const msg = err?.message || "Casio Web Worker error";
      for (const [, entry] of this._pending) {
        entry.reject(new Error(msg));
      }
      this._pending.clear();
    };
  }

  static async create(options = {}) {
    if (typeof Worker === "undefined") {
      throw new Error("Web Worker API is unavailable in this environment");
    }
    const workerUrl = options.workerUrl ?? new URL("./worker.mjs", import.meta.url);
    const worker = new Worker(workerUrl, { type: "module" });
    const client = new CasioWorkerClient(worker);
    await client._call("init", {
      wasmUrl: options.wasmUrl ? String(options.wasmUrl) : undefined,
      wasmBytes: options.wasmBytes,
    });
    return client;
  }

  _call(method, args = {}) {
    if (this._disposed) {
      return Promise.reject(new Error("CasioWorkerClient has been disposed"));
    }
    const id = this._nextId++;
    return new Promise((resolve, reject) => {
      this._pending.set(id, { resolve, reject });
      this._worker.postMessage({ id, method, args });
    });
  }

  resetAll() {
    return this._call("resetAll");
  }
  applySetup(setup) {
    return this._call("applySetup", { setup });
  }
  setMode(mode) {
    return this._call("setMode", { mode });
  }
  getState() {
    return this._call("getState");
  }
  getFrame() {
    return this._call("getFrame");
  }
  pressKey(keyId) {
    return this._call("pressKey", { keyId });
  }
  pressKeyCode(code) {
    return this._call("pressKeyCode", { code });
  }
  pressSequence(keyIds) {
    return this._call("pressSequence", { keyIds });
  }
  evaluateExpression(expr) {
    return this._call("evaluateExpression", { expr });
  }
  executeConformance(testCase) {
    return this._call("executeConformance", { testCase });
  }
  dispatch(payload) {
    return this._call("dispatch", { payload });
  }

  dispose() {
    if (!this._disposed) {
      this._disposed = true;
      for (const [, entry] of this._pending) {
        entry.reject(new Error("CasioWorkerClient terminated"));
      }
      this._pending.clear();
      this._worker.terminate();
    }
  }
}

/**
 * Primary facade matching DES-001 §4.2 (`CasioEmulator`).
 */
export class CasioEmulator {
  static async create(options = {}) {
    if (options.worker) {
      return CasioWorkerClient.create(options);
    }
    const module = await compileWasmModule(options);
    const instance = await WebAssembly.instantiate(module, {});
    return new WasmCasioInstance(instance);
  }
}

export default CasioEmulator;
