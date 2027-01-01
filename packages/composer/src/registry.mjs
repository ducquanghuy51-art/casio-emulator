/**
 * @casio/composer — PluginRegistry
 *
 * Central registry for Models and 4-axis Plugins (backend, faceplate, lcd, shell).
 * Enforces contractVersion compatibility and strict modelId isolation.
 */

import {
  PLUGIN_KINDS,
  isCompatibleContract,
  validateModelManifest,
  validatePluginManifest,
} from "../../contracts/src/index.mjs";

export class PluginRegistry {
  constructor() {
    /** @type {Map<string, import("../../contracts/src/types.mjs").ModelManifest>} */
    this._models = new Map();
    /** @type {Map<string, { manifest: import("../../contracts/src/types.mjs").PluginManifest, factory: Function }>} */
    this._plugins = new Map();
  }

  /**
   * Registers a model manifest.
   */
  registerModel(manifest) {
    const check = validateModelManifest(manifest);
    if (!check.ok) {
      throw new Error(`Invalid ModelManifest '${manifest?.modelId ?? "unknown"}': ${check.errors.join("; ")}`);
    }
    if (this._models.has(manifest.modelId)) {
      throw new Error(`Duplicate model registration: '${manifest.modelId}'`);
    }
    this._models.set(manifest.modelId, Object.freeze({ ...manifest }));
    return this;
  }

  /**
   * Registers a plugin along with its mount/create factory function.
   * Factory signature by kind:
   *  - backend:   (opts) => CalcBackendInstance | Promise<CalcBackendInstance>
   *  - faceplate: (hostEl, ctx) => FaceplateInstance | Promise<FaceplateInstance>
   *  - lcd:       (lcdSlotEl, ctx) => LcdInstance | Promise<LcdInstance>
   *  - shell:     (rootEl, ctx) => ShellInstance | Promise<ShellInstance>
   */
  registerPlugin(manifest, factory) {
    const check = validatePluginManifest(manifest);
    if (!check.ok) {
      throw new Error(`Invalid PluginManifest '${manifest?.id ?? "unknown"}': ${check.errors.join("; ")}`);
    }
    if (typeof factory !== "function") {
      throw new TypeError(`Plugin '${manifest.id}' must provide a factory function`);
    }
    if (!isCompatibleContract(manifest.contractVersion)) {
      throw new Error(
        `Plugin '${manifest.id}' has incompatible contractVersion '${manifest.contractVersion}'`
      );
    }
    if (this._plugins.has(manifest.id)) {
      throw new Error(`Duplicate plugin registration: '${manifest.id}'`);
    }
    this._plugins.set(manifest.id, {
      manifest: Object.freeze({ ...manifest }),
      factory,
    });
    return this;
  }

  hasModel(modelId) {
    return this._models.has(modelId);
  }

  getModel(modelId) {
    const m = this._models.get(modelId);
    if (!m) throw new Error(`Model '${modelId}' is not registered`);
    return m;
  }

  listModels() {
    return Array.from(this._models.values());
  }

  hasPlugin(pluginId) {
    return this._plugins.has(pluginId);
  }

  getPlugin(pluginId, expectedKind = null, expectedModelId = null) {
    const entry = this._plugins.get(pluginId);
    if (!entry) {
      throw new Error(`Plugin '${pluginId}' is not registered`);
    }
    if (expectedKind && entry.manifest.kind !== expectedKind) {
      throw new Error(
        `Plugin '${pluginId}' has kind '${entry.manifest.kind}', expected '${expectedKind}'`
      );
    }
    if (expectedModelId) {
      const mId = entry.manifest.modelId;
      const isSharedShell = entry.manifest.kind === PLUGIN_KINDS.SHELL && mId === "*";
      if (!isSharedShell && mId !== expectedModelId) {
        throw new Error(
          `Plugin '${pluginId}' belongs to model '${mId}', incompatible with active model '${expectedModelId}'`
        );
      }
    }
    return entry;
  }

  /**
   * Lists plugins filtered by kind and (for non-shells) modelId.
   */
  listPlugins({ kind = null, modelId = null, allowedIds = null } = {}) {
    const allowSet = allowedIds ? new Set(allowedIds) : null;
    const out = [];
    for (const { manifest } of this._plugins.values()) {
      if (kind && manifest.kind !== kind) continue;
      if (allowSet && !allowSet.has(manifest.id)) continue;
      if (modelId && manifest.kind !== PLUGIN_KINDS.SHELL && manifest.modelId !== modelId) continue;
      out.push(manifest);
    }
    return out;
  }
}
