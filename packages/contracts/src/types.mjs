/**
 * @casio/contracts — Immutable 4-axis plugin contracts & runtime validators (DES-004 v1.0.0).
 *
 * ZERO external dependencies; works identically in Browser ESM and Node.js ESM.
 * Every Backend, Faceplate, LCD, and Shell plugin MUST import ONLY from this package
 * (or its own private folder) — enforced statically by Gate P2.
 */

export const CONTRACT_VERSION = "1.0.0";

export const PLUGIN_KINDS = Object.freeze({
  BACKEND: "backend",
  FACEPLATE: "faceplate",
  LCD: "lcd",
  SHELL: "shell",
});

export const VALID_PLUGIN_KINDS = Object.freeze(Object.values(PLUGIN_KINDS));

export const PUBLISH_MODES = Object.freeze({
  SINGLE_CONFIG: "single-config",
  MULTI_CONFIG: "multi-config",
  SUPER_APP: "super-app",
});

export const VALID_PUBLISH_MODES = Object.freeze(Object.values(PUBLISH_MODES));

const SEMVER_RE = /^\d+\.\d+\.\d+$/;
const SLUG_RE = /^[a-z0-9-]+$/;
const PLUGIN_ID_RE = /^[a-z0-9-]+(?:\/[a-z0-9-]+){1,2}$/;
const ENTRY_RE = /^\.\/.+\.m?js$/;

/**
 * @typedef {Object} DisplayFrame
 * @property {string} screen
 * @property {string} mode
 * @property {string} [modeCode]
 * @property {string} [inputLine]
 * @property {number} [cursorIndex]
 * @property {boolean} [overwrite] the cursor is the one of INS: `_` in LineI, `▸` in MathI
 * @property {boolean} [lineNearlyFull] 10 bytes or less are left in the line: the cursor is a block
 * @property {boolean} [showingResult]
 * @property {string|null} [display]
 * @property {string[]} [outputLines]
 * @property {string[]} [indicators]
 * @property {{ up?: boolean, down?: boolean, left?: boolean, right?: boolean }} [scroll]
 * @property {{ code: string, message?: string, actions?: string[] }|null} [error]
 * @property {number} [selectedIndex]
 * @property {string|null} [baseNRadix]
 * @property {Object|null} [math2d]
 * @property {Object|null} [resultMath2d]
 * @property {string} [ioFormat]
 * @property {number} [resultScroll] presses of ▶ a wide result has been scrolled by
 * @property {number} [contrast]        LCD darkness: -1 lightest, 0 or absent default, 1 darkest
 * @property {boolean} [cursorVisible]
 * @property {boolean} [canGoBack]
 * @property {number} [pageIndex]
 * @property {number} [totalPages]
 * @property {Array<any>} [rows]
 * @property {Array<Array<string>>} [cells]
 * @property {string[]} [headers]
 * @property {string[]} [fields]
 * @property {Array<any>} [coeffRows]
 * @property {Array<any>} [headerLines]
 * @property {Object|null} [solvePrompt]
 * @property {Object|null} [calcPrompt]
 * @property {Object|null} [solveResult]
 * @property {string} [baseTag]
 * @property {Array<string[]>} [binRows]
 * @property {ScreenView|null} [view]
 */

/**
 * Content of the screen for renderers, built by the engine (DES-006 Q1). `null` or absent: the
 * screen only has text (`outputLines`).
 *
 * @typedef {Object} ScreenView
 * @property {"menu"|"list"|"dialog"|"recall"|"input"|"matrix"|"table"|"form"|"simul"|"poly"|"ratio"|"prompt"|"solved"|"result"|"values"} kind
 * @property {string} [selected]        menu: code of the highlighted mode (`1`-`C`)
 * @property {string[][]} [rows]        list: cells of each line, ready to draw (`3:MatA`); values: label and value
 * @property {number} [columns]         list: cells on a full line
 * @property {boolean} [small]          list: small characters
 * @property {number} [page]            list, values: 0-based page
 * @property {number} [pages]           list, values: number of pages
 * @property {boolean} [canGoBack]      list: LEFT returns to the previous list
 * @property {string} [prompt]          list: question on the last line
 * @property {string} [name]            dialog: `reset` or `contrast`; prompt, solved: variable
 * @property {string} [step]            dialog: `confirm` or `done`
 * @property {string} [target]          dialog: what is being reset
 * @property {Object<string, string>} [vars]  recall: value of each variable
 * @property {string} [prefix]          input: fixed text before the expression (`f(𝑥)=`)
 * @property {string[]} [modeLabel]     input: lines at the bottom right while the line is empty
 *
 * Grids (`matrix`, `table`, `form`, `simul`, `poly`, `ratio`):
 * @property {string} [title]           `MatA=`, `Table Range`, `ax²+bx+c`, `A:B=X:D`
 * @property {string[]} [labels]        table: headings; form: a label per row; poly: the relation sign
 * @property {string[][]} [cells]       visible values by row, cut to six characters except in a form
 * @property {number} [start]           rows scrolled off above the first one
 * @property {number} [row]             highlighted row within `cells`
 * @property {number} [col]             highlighted column
 * @property {string} [typing]          text being typed into the highlighted cell
 * @property {number} [cursor]          caret position in `typing`, or in `value` of a prompt
 *
 * Prompts and results:
 * @property {string} [value]           grids, prompt, solved: highlighted or asked value in full
 * @property {string} [expression]      prompt, solved: expression of `CALC` or `SOLVE`
 * @property {string} [residual]        solved: `L-R`
 * @property {string|string[]} [heading]  result: lines above the value; values: one line
 * @property {string} [text]            result: the value
 * @property {number} [pan]             result: steps of 8 px that `RIGHT` has scrolled a wide value
 * @property {"plain"|"formula"|"bounds"} [layout]  values: statistics, regression, inequality in LineO
 */

/**
 * @typedef {Object} PluginManifest
 * @property {string} schemaVersion
 * @property {string} id
 * @property {"backend"|"faceplate"|"lcd"|"shell"} kind
 * @property {string} modelId
 * @property {string} displayName
 * @property {string} [description]
 * @property {string} version
 * @property {string} contractVersion
 * @property {string} entry
 * @property {string[]} [capabilities]
 * @property {Record<string, any>} [meta]
 */

/**
 * @typedef {Object} ModelManifest
 * @property {string} schemaVersion
 * @property {string} modelId
 * @property {string} displayName
 * @property {string} vendor
 * @property {string} [edition]
 * @property {string} contractVersion
 * @property {{ width: number, height: number }} lcdLogicalSize
 * @property {number} [keyCount]
 * @property {{ backend: string, faceplate: string, lcd: string }} defaultPlugins
 * @property {{ backends: string[], faceplates: string[], lcds: string[] }} plugins
 * @property {string} [kbPath]
 * @property {string} [uiSpecPath]
 */

/**
 * @typedef {Object} PublishTargetConfig
 * @property {string} schemaVersion
 * @property {string} targetId
 * @property {string} appName
 * @property {string} [description]
 * @property {"single-config"|"multi-config"|"super-app"} mode
 * @property {{ model: string, backend: string, faceplate: string, lcd: string, shell: string }} defaultSelection
 * @property {{ models: string[], backends: string[], faceplates: string[], lcds: string[], shells: string[] }} include
 * @property {{
 *   showModelSwitcher: boolean,
 *   showFaceplateSwitcher: boolean,
 *   showLcdSwitcher: boolean,
 *   showShellSwitcher: boolean,
 *   showBackendSwitcher: boolean
 * }} ui
 * @property {{ allowCspFallback?: boolean, worker?: boolean }} [runtime]
 */

/**
 * @typedef {Object} CalcBackendInstance
 * @property {string} id
 * @property {string} modelId
 * @property {(keyId: string) => (DisplayFrame|Promise<DisplayFrame>)} pressKey
 * @property {(modeCode: string) => (DisplayFrame|Promise<DisplayFrame>)} setMode
 * @property {() => (DisplayFrame|Promise<DisplayFrame>)} getFrame
 * @property {() => (Object|Promise<Object>)} exportState
 * @property {(snapshot: Object) => (void|Promise<void>)} importState
 * @property {() => (DisplayFrame|void|Promise<DisplayFrame|void>)} resetAll
 * @property {() => (void|Promise<void>)} dispose
 */

/**
 * @typedef {Object} FaceplateInstance
 * @property {any} lcdSlot - DOM/SVG host element handed to CalcComposer to mount an LcdPlugin.
 * @property {{ width: number, height: number }} lcdLogicalSize
 * @property {(keyId: string) => void} [flashKey]
 * @property {(keyId: string, active: boolean) => void} [setHighlight]
 * @property {(hex: string|null) => void} [setLcdBackground] - Tints the glass around the slot; null restores the default.
 * @property {() => void} destroy
 */

/**
 * Mount context may carry `onBackgroundChange(hex)`: an LCD calls it with its background colour on
 * mount and after a theme change. In an HTML slot an LCD may set the CSS variable `--lcd-aspect`
 * ("194 / 73") so the host frame matches its proportions.
 *
 * @typedef {Object} LcdInstance
 * @property {(frame: DisplayFrame, opts?: Object) => void} render
 * @property {(themeId: string) => void} [setTheme]
 * @property {() => void} destroy
 */

/**
 * @typedef {Object} ShellInstance
 * @property {any} faceplateSlot
 * @property {any} [presenterLcdSlot]
 * @property {(frame: DisplayFrame) => void} [onFrame]
 * @property {(keyId: string, frame?: DisplayFrame) => void} [onKeyEvent]
 * @property {(state: Object) => void} [onSelectionChange]
 * @property {() => void} destroy
 */

/**
 * Returns major semver compatibility between a plugin/model contractVersion and platform CONTRACT_VERSION.
 */
export function isCompatibleContract(version, required = CONTRACT_VERSION) {
  if (typeof version !== "string" || !SEMVER_RE.test(version)) return false;
  if (typeof required !== "string" || !SEMVER_RE.test(required)) return false;
  const [majA, minA] = version.split(".").map(Number);
  const [majR, minR] = required.split(".").map(Number);
  return majA === majR && minA <= minR;
}

function isPlainObject(v) {
  return v !== null && typeof v === "object" && !Array.isArray(v);
}

/**
 * Validates a plugin.manifest.json object.
 * @returns {{ ok: boolean, errors: string[] }}
 */
export function validatePluginManifest(manifest) {
  const errors = [];
  if (!isPlainObject(manifest)) {
    return { ok: false, errors: ["PluginManifest must be a JSON object"] };
  }

  const allowedKeys = new Set([
    "schemaVersion",
    "id",
    "kind",
    "modelId",
    "displayName",
    "description",
    "version",
    "contractVersion",
    "entry",
    "capabilities",
    "meta",
  ]);
  for (const k of Object.keys(manifest)) {
    if (!allowedKeys.has(k)) errors.push(`Unknown field '${k}' in PluginManifest`);
  }

  if (typeof manifest.schemaVersion !== "string" || !SEMVER_RE.test(manifest.schemaVersion)) {
    errors.push("schemaVersion must be semver (e.g. '1.0.0')");
  }
  if (typeof manifest.id !== "string" || !PLUGIN_ID_RE.test(manifest.id)) {
    errors.push(`Invalid plugin id '${manifest.id}' (expected '<scope>/<kind>/<name>' or 'shell/<name>')`);
  }
  if (!VALID_PLUGIN_KINDS.includes(manifest.kind)) {
    errors.push(`Invalid kind '${manifest.kind}' (expected one of ${VALID_PLUGIN_KINDS.join(", ")})`);
  }
  if (typeof manifest.modelId !== "string" || (manifest.modelId !== "*" && !SLUG_RE.test(manifest.modelId))) {
    errors.push(`Invalid modelId '${manifest.modelId}'`);
  }
  if (manifest.kind === PLUGIN_KINDS.SHELL && manifest.modelId !== "*") {
    errors.push(`Shell plugin '${manifest.id}' must declare modelId: "*"`);
  }
  if (manifest.kind && manifest.kind !== PLUGIN_KINDS.SHELL && manifest.modelId === "*") {
    errors.push(`Non-shell plugin '${manifest.id}' (${manifest.kind}) must declare a specific modelId, not "*"`);
  }
  if (
    manifest.kind &&
    manifest.kind !== PLUGIN_KINDS.SHELL &&
    typeof manifest.id === "string" &&
    typeof manifest.modelId === "string" &&
    !manifest.id.startsWith(`${manifest.modelId}/${manifest.kind}/`)
  ) {
    errors.push(
      `Plugin id '${manifest.id}' must follow '<modelId>/<kind>/<name>' (expected prefix '${manifest.modelId}/${manifest.kind}/')`
    );
  }
  if (
    manifest.kind === PLUGIN_KINDS.SHELL &&
    typeof manifest.id === "string" &&
    !manifest.id.startsWith("shell/")
  ) {
    errors.push(`Shell plugin id '${manifest.id}' must start with 'shell/'`);
  }
  if (typeof manifest.displayName !== "string" || manifest.displayName.trim().length === 0) {
    errors.push("displayName must be a non-empty string");
  }
  if (typeof manifest.version !== "string" || !SEMVER_RE.test(manifest.version)) {
    errors.push("version must be semver (e.g. '1.0.0')");
  }
  if (!isCompatibleContract(manifest.contractVersion)) {
    errors.push(
      `Incompatible contractVersion '${manifest.contractVersion}' (platform supports ${CONTRACT_VERSION})`
    );
  }
  if (typeof manifest.entry !== "string" || !ENTRY_RE.test(manifest.entry)) {
    errors.push(`entry '${manifest.entry}' must be a relative JS/MJS path starting with './'`);
  }
  if (manifest.capabilities !== undefined) {
    if (!Array.isArray(manifest.capabilities) || manifest.capabilities.some((c) => typeof c !== "string" || !c)) {
      errors.push("capabilities must be an array of non-empty strings");
    }
  }
  if (manifest.meta !== undefined && !isPlainObject(manifest.meta)) {
    errors.push("meta must be an object when provided");
  }

  return { ok: errors.length === 0, errors };
}

/**
 * Validates a model.manifest.json object.
 * @returns {{ ok: boolean, errors: string[] }}
 */
export function validateModelManifest(manifest) {
  const errors = [];
  if (!isPlainObject(manifest)) {
    return { ok: false, errors: ["ModelManifest must be a JSON object"] };
  }

  const allowedKeys = new Set([
    "schemaVersion",
    "modelId",
    "displayName",
    "vendor",
    "edition",
    "contractVersion",
    "lcdLogicalSize",
    "keyCount",
    "defaultPlugins",
    "plugins",
    "kbPath",
    "uiSpecPath",
  ]);
  for (const k of Object.keys(manifest)) {
    if (!allowedKeys.has(k)) errors.push(`Unknown field '${k}' in ModelManifest`);
  }

  if (typeof manifest.schemaVersion !== "string" || !SEMVER_RE.test(manifest.schemaVersion)) {
    errors.push("schemaVersion must be semver");
  }
  if (typeof manifest.modelId !== "string" || !SLUG_RE.test(manifest.modelId)) {
    errors.push(`Invalid modelId '${manifest.modelId}'`);
  }
  if (typeof manifest.displayName !== "string" || manifest.displayName.trim().length === 0) {
    errors.push("displayName must be non-empty");
  }
  if (typeof manifest.vendor !== "string" || manifest.vendor.trim().length === 0) {
    errors.push("vendor must be non-empty");
  }
  if (!isCompatibleContract(manifest.contractVersion)) {
    errors.push(`Incompatible contractVersion '${manifest.contractVersion}'`);
  }
  if (
    !isPlainObject(manifest.lcdLogicalSize) ||
    typeof manifest.lcdLogicalSize.width !== "number" ||
    manifest.lcdLogicalSize.width <= 0 ||
    typeof manifest.lcdLogicalSize.height !== "number" ||
    manifest.lcdLogicalSize.height <= 0
  ) {
    errors.push("lcdLogicalSize must have positive numeric width and height");
  }
  if (!isPlainObject(manifest.defaultPlugins)) {
    errors.push("defaultPlugins must be an object with backend, faceplate, lcd");
  } else {
    for (const k of ["backend", "faceplate", "lcd"]) {
      if (typeof manifest.defaultPlugins[k] !== "string" || !manifest.defaultPlugins[k]) {
        errors.push(`defaultPlugins.${k} must be a non-empty plugin ID`);
      }
    }
  }
  if (!isPlainObject(manifest.plugins)) {
    errors.push("plugins must be an object with backends, faceplates, lcds arrays");
  } else {
    for (const k of ["backends", "faceplates", "lcds"]) {
      if (!Array.isArray(manifest.plugins[k]) || manifest.plugins[k].length === 0) {
        errors.push(`plugins.${k} must be a non-empty array of plugin IDs`);
      }
    }
    if (isPlainObject(manifest.defaultPlugins)) {
      if (Array.isArray(manifest.plugins.backends) && !manifest.plugins.backends.includes(manifest.defaultPlugins.backend)) {
        errors.push(`defaultPlugins.backend '${manifest.defaultPlugins.backend}' must be listed in plugins.backends`);
      }
      if (Array.isArray(manifest.plugins.faceplates) && !manifest.plugins.faceplates.includes(manifest.defaultPlugins.faceplate)) {
        errors.push(`defaultPlugins.faceplate '${manifest.defaultPlugins.faceplate}' must be listed in plugins.faceplates`);
      }
      if (Array.isArray(manifest.plugins.lcds) && !manifest.plugins.lcds.includes(manifest.defaultPlugins.lcd)) {
        errors.push(`defaultPlugins.lcd '${manifest.defaultPlugins.lcd}' must be listed in plugins.lcds`);
      }
    }
  }

  return { ok: errors.length === 0, errors };
}

/**
 * Validates a publish-targets/*.json object (including 3-mode invariants).
 * @returns {{ ok: boolean, errors: string[] }}
 */
export function validatePublishTarget(target) {
  const errors = [];
  if (!isPlainObject(target)) {
    return { ok: false, errors: ["PublishTargetConfig must be a JSON object"] };
  }

  const allowedKeys = new Set([
    "schemaVersion",
    "targetId",
    "appName",
    "description",
    "mode",
    "defaultSelection",
    "include",
    "ui",
    "runtime",
  ]);
  for (const k of Object.keys(target)) {
    if (!allowedKeys.has(k)) errors.push(`Unknown field '${k}' in PublishTargetConfig`);
  }

  if (typeof target.schemaVersion !== "string" || !SEMVER_RE.test(target.schemaVersion)) {
    errors.push("schemaVersion must be semver");
  }
  if (typeof target.targetId !== "string" || !SLUG_RE.test(target.targetId)) {
    errors.push(`Invalid targetId '${target.targetId}'`);
  }
  if (typeof target.appName !== "string" || target.appName.trim().length === 0) {
    errors.push("appName must be a non-empty string");
  }
  if (!VALID_PUBLISH_MODES.includes(target.mode)) {
    errors.push(`Invalid mode '${target.mode}' (expected ${VALID_PUBLISH_MODES.join(", ")})`);
  }

  const sel = target.defaultSelection;
  const inc = target.include;
  const ui = target.ui;

  if (!isPlainObject(sel)) {
    errors.push("defaultSelection must be an object");
  } else {
    for (const k of ["model", "backend", "faceplate", "lcd", "shell"]) {
      if (typeof sel[k] !== "string" || !sel[k]) {
        errors.push(`defaultSelection.${k} must be a non-empty string`);
      }
    }
  }

  if (!isPlainObject(inc)) {
    errors.push("include must be an object");
  } else {
    for (const k of ["models", "backends", "faceplates", "lcds", "shells"]) {
      if (!Array.isArray(inc[k]) || inc[k].length === 0 || inc[k].some((x) => typeof x !== "string" || !x)) {
        errors.push(`include.${k} must be a non-empty array of strings`);
      }
    }
    if (isPlainObject(sel)) {
      if (Array.isArray(inc.models) && !inc.models.includes(sel.model)) {
        errors.push(`defaultSelection.model '${sel.model}' must be in include.models`);
      }
      if (Array.isArray(inc.backends) && !inc.backends.includes(sel.backend)) {
        errors.push(`defaultSelection.backend '${sel.backend}' must be in include.backends`);
      }
      if (Array.isArray(inc.faceplates) && !inc.faceplates.includes(sel.faceplate)) {
        errors.push(`defaultSelection.faceplate '${sel.faceplate}' must be in include.faceplates`);
      }
      if (Array.isArray(inc.lcds) && !inc.lcds.includes(sel.lcd)) {
        errors.push(`defaultSelection.lcd '${sel.lcd}' must be in include.lcds`);
      }
      if (Array.isArray(inc.shells) && !inc.shells.includes(sel.shell)) {
        errors.push(`defaultSelection.shell '${sel.shell}' must be in include.shells`);
      }
    }
  }

  if (!isPlainObject(ui)) {
    errors.push("ui must be an object with boolean switcher flags");
  } else {
    for (const k of [
      "showModelSwitcher",
      "showFaceplateSwitcher",
      "showLcdSwitcher",
      "showShellSwitcher",
      "showBackendSwitcher",
    ]) {
      if (typeof ui[k] !== "boolean") {
        errors.push(`ui.${k} must be boolean`);
      }
    }
  }

  // Mode-specific strict invariants (DES-004 §3.3)
  if (isPlainObject(inc) && isPlainObject(ui)) {
    if (target.mode === PUBLISH_MODES.SINGLE_CONFIG) {
      for (const k of ["models", "backends", "faceplates", "lcds", "shells"]) {
        if (Array.isArray(inc[k]) && inc[k].length !== 1) {
          errors.push(`single-config mode requires include.${k} to have exactly 1 item (got ${inc[k].length})`);
        }
      }
      for (const [k, v] of Object.entries(ui)) {
        if (v === true) {
          errors.push(`single-config mode requires ui.${k} to be false`);
        }
      }
    } else if (target.mode === PUBLISH_MODES.MULTI_CONFIG) {
      if (Array.isArray(inc.models) && inc.models.length !== 1) {
        errors.push(`multi-config mode requires exactly 1 model in include.models (got ${inc.models.length})`);
      }
      if (ui.showModelSwitcher === true) {
        errors.push("multi-config mode requires ui.showModelSwitcher to be false");
      }
    } else if (target.mode === PUBLISH_MODES.SUPER_APP) {
      if (Array.isArray(inc.models) && inc.models.length < 2) {
        errors.push(`super-app mode requires at least 2 models in include.models (got ${inc.models.length})`);
      }
    }
  }

  return { ok: errors.length === 0, errors };
}

/**
 * Validates a DisplayFrame emitted by a CalcBackend.
 * @returns {{ ok: boolean, errors: string[] }}
 */
export function validateDisplayFrame(frame) {
  const errors = [];
  if (!isPlainObject(frame)) {
    return { ok: false, errors: ["DisplayFrame must be an object"] };
  }
  if (typeof frame.screen !== "string" || frame.screen.length === 0) {
    errors.push("DisplayFrame.screen must be a non-empty string");
  }
  if (typeof frame.mode !== "string" || frame.mode.length === 0) {
    errors.push("DisplayFrame.mode must be a non-empty string");
  }
  if (frame.indicators !== undefined && !Array.isArray(frame.indicators)) {
    errors.push("DisplayFrame.indicators must be an array when provided");
  }
  if (frame.outputLines !== undefined && !Array.isArray(frame.outputLines)) {
    errors.push("DisplayFrame.outputLines must be an array when provided");
  }
  if (frame.cursorIndex !== undefined && (!Number.isInteger(frame.cursorIndex) || frame.cursorIndex < 0)) {
    errors.push("DisplayFrame.cursorIndex must be a non-negative integer when provided");
  }
  if (frame.contrast !== undefined && !(Number.isFinite(frame.contrast) && Math.abs(frame.contrast) <= 1)) {
    errors.push("DisplayFrame.contrast must be a number from -1 to 1 when provided");
  }
  if (frame.view !== undefined && frame.view !== null) {
    if (!isPlainObject(frame.view) || typeof frame.view.kind !== "string") {
      errors.push("DisplayFrame.view must be an object with a string 'kind' when provided");
    } else if (frame.view.kind === "list" && !(Array.isArray(frame.view.rows) && frame.view.rows.every(Array.isArray))) {
      errors.push("DisplayFrame.view.rows of a list must be an array of cell arrays");
    }
  }
  return { ok: errors.length === 0, errors };
}

/**
 * Runtime contract assertions for instantiated plugin handles.
 */
export function assertBackendContract(backend, label = "backend") {
  if (!backend || typeof backend !== "object") {
    throw new TypeError(`${label}: must return a CalcBackend object`);
  }
  for (const fn of ["pressKey", "setMode", "getFrame", "exportState", "importState", "resetAll", "dispose"]) {
    if (typeof backend[fn] !== "function") {
      throw new TypeError(`${label}: missing required method '${fn}()'`);
    }
  }
}

export function assertFaceplateContract(faceplate, label = "faceplate") {
  if (!faceplate || typeof faceplate !== "object") {
    throw new TypeError(`${label}: must return a FaceplateInstance object`);
  }
  if (!faceplate.lcdSlot) {
    throw new TypeError(`${label}: missing required 'lcdSlot' host element`);
  }
  if (
    !faceplate.lcdLogicalSize ||
    typeof faceplate.lcdLogicalSize.width !== "number" ||
    typeof faceplate.lcdLogicalSize.height !== "number"
  ) {
    throw new TypeError(`${label}: missing required 'lcdLogicalSize: { width, height }'`);
  }
  if (typeof faceplate.destroy !== "function") {
    throw new TypeError(`${label}: missing required method 'destroy()'`);
  }
}

export function assertLcdContract(lcd, label = "lcd") {
  if (!lcd || typeof lcd !== "object") {
    throw new TypeError(`${label}: must return an LcdInstance object`);
  }
  if (typeof lcd.render !== "function") {
    throw new TypeError(`${label}: missing required method 'render(displayFrame, opts)'`);
  }
  if (typeof lcd.destroy !== "function") {
    throw new TypeError(`${label}: missing required method 'destroy()'`);
  }
}

export function assertShellContract(shell, label = "shell") {
  if (!shell || typeof shell !== "object") {
    throw new TypeError(`${label}: must return a ShellInstance object`);
  }
  if (!shell.faceplateSlot) {
    throw new TypeError(`${label}: missing required 'faceplateSlot' host element`);
  }
  if (typeof shell.destroy !== "function") {
    throw new TypeError(`${label}: missing required method 'destroy()'`);
  }
}
