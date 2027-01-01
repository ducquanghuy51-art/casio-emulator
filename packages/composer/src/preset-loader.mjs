/**
 * @casio/composer — Publish Target / Preset Loader (3-mode: single-config / multi-config / super-app)
 */

import {
  PLUGIN_KINDS,
  PUBLISH_MODES,
  validatePublishTarget,
} from "../../contracts/src/index.mjs";

/**
 * Validates a PublishTargetConfig against a populated PluginRegistry and resolves
 * the exact allowed options per axis + effective UI switcher flags.
 */
export function resolvePublishTarget(targetConfig, registry) {
  const schemaCheck = validatePublishTarget(targetConfig);
  if (!schemaCheck.ok) {
    throw new Error(
      `Invalid PublishTargetConfig '${targetConfig?.targetId ?? "unknown"}': ${schemaCheck.errors.join("; ")}`
    );
  }

  const { include, defaultSelection, mode } = targetConfig;

  // 1. Verify every included model exists
  for (const modelId of include.models) {
    registry.getModel(modelId);
  }

  // 2. Verify every included plugin exists, matches its axis kind, and belongs to an included model
  const includedModels = new Set(include.models);
  const checkAxis = (ids, kind) => {
    for (const id of ids) {
      const { manifest } = registry.getPlugin(id, kind);
      if (kind !== PLUGIN_KINDS.SHELL && !includedModels.has(manifest.modelId)) {
        throw new Error(
          `Target '${targetConfig.targetId}' includes ${kind} '${id}' for model '${manifest.modelId}' which is not in include.models`
        );
      }
    }
  };
  checkAxis(include.backends, PLUGIN_KINDS.BACKEND);
  checkAxis(include.faceplates, PLUGIN_KINDS.FACEPLATE);
  checkAxis(include.lcds, PLUGIN_KINDS.LCD);
  checkAxis(include.shells, PLUGIN_KINDS.SHELL);

  // 3. Verify every included model has at least 1 backend, faceplate, and lcd in this target
  for (const modelId of include.models) {
    const b = registry.listPlugins({ kind: PLUGIN_KINDS.BACKEND, modelId, allowedIds: include.backends });
    const f = registry.listPlugins({ kind: PLUGIN_KINDS.FACEPLATE, modelId, allowedIds: include.faceplates });
    const l = registry.listPlugins({ kind: PLUGIN_KINDS.LCD, modelId, allowedIds: include.lcds });
    if (b.length === 0) throw new Error(`Target '${targetConfig.targetId}' has no backend for model '${modelId}'`);
    if (f.length === 0) throw new Error(`Target '${targetConfig.targetId}' has no faceplate for model '${modelId}'`);
    if (l.length === 0) throw new Error(`Target '${targetConfig.targetId}' has no lcd for model '${modelId}'`);
  }

  // 4. Verify defaultSelection compatibility with defaultSelection.model
  registry.getPlugin(defaultSelection.backend, PLUGIN_KINDS.BACKEND, defaultSelection.model);
  registry.getPlugin(defaultSelection.faceplate, PLUGIN_KINDS.FACEPLATE, defaultSelection.model);
  registry.getPlugin(defaultSelection.lcd, PLUGIN_KINDS.LCD, defaultSelection.model);
  registry.getPlugin(defaultSelection.shell, PLUGIN_KINDS.SHELL, defaultSelection.model);

  // 5. Effective UI switcher flags (enforce hard lock on single-config & multi-config)
  const effectiveUi = Object.freeze({
    showModelSwitcher: mode === PUBLISH_MODES.SUPER_APP && Boolean(targetConfig.ui.showModelSwitcher),
    showFaceplateSwitcher: mode !== PUBLISH_MODES.SINGLE_CONFIG && Boolean(targetConfig.ui.showFaceplateSwitcher),
    showLcdSwitcher: mode !== PUBLISH_MODES.SINGLE_CONFIG && Boolean(targetConfig.ui.showLcdSwitcher),
    showShellSwitcher: mode !== PUBLISH_MODES.SINGLE_CONFIG && Boolean(targetConfig.ui.showShellSwitcher),
    showBackendSwitcher: mode !== PUBLISH_MODES.SINGLE_CONFIG && Boolean(targetConfig.ui.showBackendSwitcher),
  });

  function getAvailableOptionsForModel(modelId) {
    if (!includedModels.has(modelId)) {
      throw new Error(`Model '${modelId}' is not allowed by target '${targetConfig.targetId}'`);
    }
    return {
      models: include.models.map((id) => registry.getModel(id)),
      backends: registry.listPlugins({ kind: PLUGIN_KINDS.BACKEND, modelId, allowedIds: include.backends }),
      faceplates: registry.listPlugins({ kind: PLUGIN_KINDS.FACEPLATE, modelId, allowedIds: include.faceplates }),
      lcds: registry.listPlugins({ kind: PLUGIN_KINDS.LCD, modelId, allowedIds: include.lcds }),
      shells: registry.listPlugins({ kind: PLUGIN_KINDS.SHELL, allowedIds: include.shells }),
    };
  }

  return {
    config: Object.freeze({ ...targetConfig }),
    effectiveUi,
    initialSelection: { ...defaultSelection },
    getAvailableOptionsForModel,
    isAllowed(kind, id) {
      if (kind === "model") return includedModels.has(id);
      if (kind === PLUGIN_KINDS.BACKEND) return include.backends.includes(id);
      if (kind === PLUGIN_KINDS.FACEPLATE) return include.faceplates.includes(id);
      if (kind === PLUGIN_KINDS.LCD) return include.lcds.includes(id);
      if (kind === PLUGIN_KINDS.SHELL) return include.shells.includes(id);
      return false;
    },
  };
}
