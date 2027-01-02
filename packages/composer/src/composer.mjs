/**
 * @casio/composer — CalcComposer
 *
 * Orchestrates 4 completely independent plugins:
 *   Shell -> Faceplate (exposes lcdSlot) -> LCD (+ optional Presenter LCD) <-> Backend
 *
 * Supports stateful hot-swap on every axis without losing calculation state:
 *   - swapLcd(id)       : swaps primary + presenter LCD, re-renders current DisplayFrame
 *   - swapFaceplate(id) : swaps faceplate cleanly, remounts active LCD into new lcdSlot
 *   - swapShell(id)     : swaps outer device shell, keeps live Backend untouched
 *   - swapBackend(id)   : transfers state via exportState() -> importState()
 *   - swapModel(id)     : switches active model in super-app mode, updates compatible axes
 */

import {
  PLUGIN_KINDS,
  assertBackendContract,
  assertFaceplateContract,
  assertLcdContract,
  assertShellContract,
  validateDisplayFrame,
} from "../../contracts/src/index.mjs";
import { resolvePublishTarget } from "./preset-loader.mjs";

/** True when the host forbids WebAssembly (strict CSP) or lacks it, as opposed to a broken module. */
function isWasmBlocked() {
  try {
    new WebAssembly.Module(new Uint8Array([0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]));
    return false;
  } catch {
    return true;
  }
}

export class CalcComposer {
  /**
   * @param {{
   *   rootEl: any,
   *   registry: import("./registry.mjs").PluginRegistry,
   *   targetConfig: import("../../contracts/src/types.mjs").PublishTargetConfig,
   *   backendOptions?: Record<string, any>,
   *   faceplateOptions?: Record<string, any>,
   *   lcdOptions?: Record<string, any>,
   *   shellOptions?: Record<string, any>,
   * }} opts
   */
  constructor(opts) {
    if (!opts || !opts.rootEl) {
      throw new TypeError("CalcComposer requires 'rootEl'");
    }
    if (!opts.registry) {
      throw new TypeError("CalcComposer requires 'registry'");
    }
    if (!opts.targetConfig) {
      throw new TypeError("CalcComposer requires 'targetConfig'");
    }

    this._rootEl = opts.rootEl;
    this._registry = opts.registry;
    this._resolved = resolvePublishTarget(opts.targetConfig, opts.registry);
    this._selection = { ...this._resolved.initialSelection };

    this._pluginOpts = {
      backend: opts.backendOptions || {},
      faceplate: opts.faceplateOptions || {},
      lcd: opts.lcdOptions || {},
      shell: opts.shellOptions || {},
    };

    this._backend = null;
    this._shell = null;
    this._faceplate = null;
    this._primaryLcd = null;
    this._presenterLcd = null;
    this._lastFrame = null;
    this._mounted = false;
    this._destroyed = false;

    this._listeners = new Map([
      ["frame", new Set()],
      ["key", new Set()],
      ["swap", new Set()],
      ["error", new Set()],
    ]);
  }

  get targetConfig() {
    return this._resolved.config;
  }

  get uiFlags() {
    return this._resolved.effectiveUi;
  }

  get selection() {
    return { ...this._selection };
  }

  get lastFrame() {
    return this._lastFrame;
  }

  get availableOptions() {
    return this._resolved.getAvailableOptionsForModel(this._selection.model);
  }

  on(event, handler) {
    const set = this._listeners.get(event);
    if (!set) throw new Error(`Unknown CalcComposer event '${event}'`);
    set.add(handler);
    return () => set.delete(handler);
  }

  _emit(event, payload) {
    const set = this._listeners.get(event);
    if (!set) return;
    for (const fn of set) {
      fn(payload);
    }
  }

  _assertAlive() {
    if (this._destroyed) {
      throw new Error("CalcComposer has been destroyed");
    }
  }

  _assertMounted() {
    this._assertAlive();
    if (!this._mounted) {
      throw new Error("CalcComposer is not mounted yet; call mount() first");
    }
  }

  _composerApiForShell() {
    return {
      getSelection: () => this.selection,
      getAvailableOptions: () => this.availableOptions,
      getUiFlags: () => this.uiFlags,
      pressKey: (keyId) => this.pressKey(keyId),
      setMode: (modeCode) => this.setMode(modeCode),
      resetAll: () => this.resetAll(),
      swapModel: (modelId, overrides) => this.swapModel(modelId, overrides),
      swapBackend: (backendId) => this.swapBackend(backendId),
      swapFaceplate: (faceplateId) => this.swapFaceplate(faceplateId),
      swapLcd: (lcdId) => this.swapLcd(lcdId),
      swapShell: (shellId) => this.swapShell(shellId),
    };
  }

  async _mountShell(shellId) {
    const { factory, manifest } = this._registry.getPlugin(shellId, PLUGIN_KINDS.SHELL);
    const shell = await factory(this._rootEl, {
      manifest,
      targetConfig: this.targetConfig,
      uiFlags: this.uiFlags,
      selection: this.selection,
      availableOptions: this.availableOptions,
      composerApi: this._composerApiForShell(),
      options: this._pluginOpts.shell,
    });
    assertShellContract(shell, shellId);
    this._shell = shell;
  }

  async _mountFaceplate(faceplateId) {
    const { factory, manifest } = this._registry.getPlugin(
      faceplateId,
      PLUGIN_KINDS.FACEPLATE,
      this._selection.model
    );
    const faceplate = await factory(this._shell.faceplateSlot, {
      manifest,
      model: this._registry.getModel(this._selection.model),
      onKeyPress: (keyId) => {
        void this.pressKey(keyId);
      },
      options: this._pluginOpts.faceplate,
    });
    assertFaceplateContract(faceplate, faceplateId);
    this._faceplate = faceplate;
  }

  async _mountLcds(lcdId) {
    const { factory, manifest } = this._registry.getPlugin(
      lcdId,
      PLUGIN_KINDS.LCD,
      this._selection.model
    );
    const model = this._registry.getModel(this._selection.model);
    const logicalSize = this._faceplate.lcdLogicalSize || model.lcdLogicalSize;

    const primary = await factory(this._faceplate.lcdSlot, {
      manifest,
      model,
      logicalSize,
      role: "primary",
      options: this._pluginOpts.lcd,
      onBackgroundChange: (hex) => this._faceplate?.setLcdBackground?.(hex),
    });
    assertLcdContract(primary, `${lcdId} (primary)`);
    this._primaryLcd = primary;

    if (this._shell.presenterLcdSlot) {
      const presenter = await factory(this._shell.presenterLcdSlot, {
        manifest,
        model,
        logicalSize,
        role: "presenter",
        options: this._pluginOpts.lcd,
      });
      assertLcdContract(presenter, `${lcdId} (presenter)`);
      this._presenterLcd = presenter;
    } else {
      this._presenterLcd = null;
    }
  }

  /**
   * Mounts `backendId`. When the host blocks WebAssembly and the target sets
   * `runtime.allowCspFallback`, mounts an included "csp-safe" backend instead.
   */
  async _mountBackend(backendId, initialState = null) {
    try {
      await this._createBackend(backendId, initialState);
      this._selection.backend = backendId;
    } catch (err) {
      const fallbackId = this.targetConfig.runtime?.allowCspFallback && isWasmBlocked()
        ? this._findCspSafeBackend(backendId)
        : null;
      if (!fallbackId) throw err;
      console.warn(`[CalcComposer] WebAssembly is blocked here; '${backendId}' replaced by '${fallbackId}'.`, err);
      await this._createBackend(fallbackId, initialState);
      this._selection.backend = fallbackId;
    }
  }

  _findCspSafeBackend(excludedId) {
    const candidate = this.availableOptions.backends.find(({ id }) => {
      if (id === excludedId) return false;
      const { manifest } = this._registry.getPlugin(id, PLUGIN_KINDS.BACKEND, this._selection.model);
      return manifest.capabilities?.includes("csp-safe");
    });
    return candidate?.id ?? null;
  }

  async _createBackend(backendId, initialState) {
    const { factory, manifest } = this._registry.getPlugin(
      backendId,
      PLUGIN_KINDS.BACKEND,
      this._selection.model
    );
    const backend = await factory({
      manifest,
      model: this._registry.getModel(this._selection.model),
      initialState,
      runtime: this.targetConfig.runtime || {},
      ...this._pluginOpts.backend,
    });
    assertBackendContract(backend, backendId);
    if (initialState !== null && initialState !== undefined) {
      await backend.importState(initialState);
    }
    this._backend = backend;
  }

  _destroyLcds() {
    if (this._presenterLcd) {
      this._presenterLcd.destroy();
      this._presenterLcd = null;
    }
    if (this._primaryLcd) {
      this._primaryLcd.destroy();
      this._primaryLcd = null;
      this._faceplate?.setLcdBackground?.(null);
    }
  }

  _destroyFaceplate() {
    if (this._faceplate) {
      this._faceplate.destroy();
      this._faceplate = null;
    }
  }

  _destroyShell() {
    if (this._shell) {
      this._shell.destroy();
      this._shell = null;
    }
  }

  async _disposeBackend() {
    if (this._backend) {
      await this._backend.dispose();
      this._backend = null;
    }
  }

  _renderFrame(frame) {
    const check = validateDisplayFrame(frame);
    if (!check.ok) {
      const err = new Error(`Invalid DisplayFrame from '${this._selection.backend}': ${check.errors.join("; ")}`);
      this._emit("error", err);
      throw err;
    }
    this._lastFrame = frame;
    if (this._primaryLcd) this._primaryLcd.render(frame, { role: "primary" });
    if (this._presenterLcd) this._presenterLcd.render(frame, { role: "presenter" });
    if (this._shell && typeof this._shell.onFrame === "function") {
      this._shell.onFrame(frame);
    }
    this._emit("frame", frame);
    return frame;
  }

  /**
   * Initial full mount: Shell -> Faceplate -> LCD(s) -> Backend -> Initial Frame Render.
   */
  async mount() {
    this._assertAlive();
    if (this._mounted) return this._lastFrame;

    await this._mountShell(this._selection.shell);
    await this._mountFaceplate(this._selection.faceplate);
    await this._mountLcds(this._selection.lcd);
    const requestedBackend = this._selection.backend;
    await this._mountBackend(requestedBackend, null);

    this._mounted = true;
    const frame = this._renderFrame(await this._backend.getFrame());
    // The shell was mounted before a CSP fallback could change the backend: refresh its switcher
    if (this._selection.backend !== requestedBackend) {
      this._notifySwap("backend", this._selection.backend);
    }
    return frame;
  }

  async pressKey(keyId) {
    this._assertMounted();
    if (this._faceplate && typeof this._faceplate.flashKey === "function") {
      this._faceplate.flashKey(keyId);
    }
    const frame = await this._backend.pressKey(keyId);
    const rendered = this._renderFrame(frame);
    if (this._shell && typeof this._shell.onKeyEvent === "function") {
      this._shell.onKeyEvent(keyId, rendered);
    }
    this._emit("key", { keyId, frame: rendered });
    return rendered;
  }

  async setMode(modeCode) {
    this._assertMounted();
    const frame = await this._backend.setMode(modeCode);
    return this._renderFrame(frame);
  }

  async resetAll() {
    this._assertMounted();
    const maybeFrame = await this._backend.resetAll();
    const frame = maybeFrame || (await this._backend.getFrame());
    return this._renderFrame(frame);
  }

  /**
   * Hot-swaps only the LCD plugin (preserving live Backend, Faceplate, and Shell).
   */
  async swapLcd(lcdId) {
    this._assertMounted();
    if (!this._resolved.isAllowed(PLUGIN_KINDS.LCD, lcdId)) {
      throw new Error(`LCD '${lcdId}' is not included in target '${this.targetConfig.targetId}'`);
    }
    this._registry.getPlugin(lcdId, PLUGIN_KINDS.LCD, this._selection.model);

    this._destroyLcds();
    this._selection.lcd = lcdId;
    await this._mountLcds(lcdId);

    if (this._lastFrame) {
      this._renderFrame(this._lastFrame);
    }
    this._notifySwap("lcd", lcdId);
    return this._lastFrame;
  }

  /**
   * Hot-swaps only the Faceplate plugin (preserving live Backend and Shell, remounting LCD into new lcdSlot).
   */
  async swapFaceplate(faceplateId) {
    this._assertMounted();
    if (!this._resolved.isAllowed(PLUGIN_KINDS.FACEPLATE, faceplateId)) {
      throw new Error(`Faceplate '${faceplateId}' is not included in target '${this.targetConfig.targetId}'`);
    }
    this._registry.getPlugin(faceplateId, PLUGIN_KINDS.FACEPLATE, this._selection.model);

    this._destroyLcds();
    this._destroyFaceplate();
    this._selection.faceplate = faceplateId;
    await this._mountFaceplate(faceplateId);
    await this._mountLcds(this._selection.lcd);

    if (this._lastFrame) {
      this._renderFrame(this._lastFrame);
    }
    this._notifySwap("faceplate", faceplateId);
    return this._lastFrame;
  }

  /**
   * Hot-swaps only the Device Shell (preserving live Backend untouched!).
   */
  async swapShell(shellId) {
    this._assertMounted();
    if (!this._resolved.isAllowed(PLUGIN_KINDS.SHELL, shellId)) {
      throw new Error(`Shell '${shellId}' is not included in target '${this.targetConfig.targetId}'`);
    }
    this._registry.getPlugin(shellId, PLUGIN_KINDS.SHELL);

    this._destroyLcds();
    this._destroyFaceplate();
    this._destroyShell();

    this._selection.shell = shellId;
    await this._mountShell(shellId);
    await this._mountFaceplate(this._selection.faceplate);
    await this._mountLcds(this._selection.lcd);

    if (this._lastFrame) {
      this._renderFrame(this._lastFrame);
    }
    this._notifySwap("shell", shellId);
    return this._lastFrame;
  }

  /**
   * Hot-swaps the Backend plugin while preserving state via exportState() -> importState().
   */
  async swapBackend(backendId) {
    this._assertMounted();
    if (!this._resolved.isAllowed(PLUGIN_KINDS.BACKEND, backendId)) {
      throw new Error(`Backend '${backendId}' is not included in target '${this.targetConfig.targetId}'`);
    }
    this._registry.getPlugin(backendId, PLUGIN_KINDS.BACKEND, this._selection.model);

    const snapshot = await this._backend.exportState();
    await this._disposeBackend();

    await this._mountBackend(backendId, snapshot);

    const frame = await this._backend.getFrame();
    this._renderFrame(frame);
    this._notifySwap("backend", this._selection.backend);
    return frame;
  }

  /**
   * Switches active calculator model (Super-App mode), resolving compatible backend/faceplate/lcd
   * while keeping the active shared Device Shell.
   */
  async swapModel(modelId, overrides = {}) {
    this._assertMounted();
    if (!this._resolved.isAllowed("model", modelId)) {
      throw new Error(`Model '${modelId}' is not included in target '${this.targetConfig.targetId}'`);
    }

    const opts = this._resolved.getAvailableOptionsForModel(modelId);
    const modelManifest = this._registry.getModel(modelId);

    const pick = (overrideId, defaultId, list, kind) => {
      if (overrideId) {
        if (!this._resolved.isAllowed(kind, overrideId)) {
          throw new Error(`Override ${kind} '${overrideId}' is not allowed in target '${this.targetConfig.targetId}'`);
        }
        this._registry.getPlugin(overrideId, kind, modelId);
        return overrideId;
      }
      if (list.some((p) => p.id === defaultId)) return defaultId;
      return list[0].id;
    };

    const nextBackend = pick(overrides.backend, modelManifest.defaultPlugins.backend, opts.backends, PLUGIN_KINDS.BACKEND);
    const nextFaceplate = pick(overrides.faceplate, modelManifest.defaultPlugins.faceplate, opts.faceplates, PLUGIN_KINDS.FACEPLATE);
    const nextLcd = pick(overrides.lcd, modelManifest.defaultPlugins.lcd, opts.lcds, PLUGIN_KINDS.LCD);

    this._destroyLcds();
    this._destroyFaceplate();
    await this._disposeBackend();

    this._selection.model = modelId;
    this._selection.backend = nextBackend;
    this._selection.faceplate = nextFaceplate;
    this._selection.lcd = nextLcd;

    await this._mountFaceplate(nextFaceplate);
    await this._mountLcds(nextLcd);
    await this._mountBackend(nextBackend, null);

    const frame = await this._backend.getFrame();
    this._renderFrame(frame);
    this._notifySwap("model", modelId);
    return frame;
  }

  _notifySwap(axis, value) {
    const payload = {
      axis,
      value,
      selection: this.selection,
      availableOptions: this.availableOptions,
    };
    if (this._shell && typeof this._shell.onSelectionChange === "function") {
      this._shell.onSelectionChange(payload);
    }
    this._emit("swap", payload);
  }

  /**
   * Tears down all mounted plugins in strict reverse order (LCDs -> Faceplate -> Shell -> Backend).
   */
  async destroy() {
    if (this._destroyed) return;
    this._destroyLcds();
    this._destroyFaceplate();
    this._destroyShell();
    await this._disposeBackend();
    this._mounted = false;
    this._destroyed = true;
    for (const set of this._listeners.values()) {
      set.clear();
    }
  }
}
