import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

import {
  CONTRACT_VERSION,
  PLUGIN_KINDS,
  PUBLISH_MODES,
  validateDisplayFrame,
  validateModelManifest,
  validatePluginManifest,
  validatePublishTarget,
} from "../../contracts/src/index.mjs";
import { CalcComposer, PluginRegistry, resolvePublishTarget } from "../src/index.mjs";
import { auditPlatformManifests } from "../../../scripts/audit-platform-manifests.mjs";
import { auditPluginBoundaries } from "../../../scripts/audit-plugin-boundaries.mjs";

// ---------- Lightweight mock plugin factories (no browser DOM required) ----------

function makeFakeElement(tag) {
  return { tag, children: [], attrs: {}, text: "" };
}

function makeMockBackendFactory(id, modelId) {
  return (opts = {}) => {
    let buffer = opts.initialState?.buffer ?? "";
    let result = opts.initialState?.result ?? "0";
    let mode = opts.initialState?.mode ?? "Calculate";
    let modeCode = opts.initialState?.modeCode ?? "1";
    let disposed = false;

    const buildFrame = () => ({
      screen: "NormalInput",
      mode,
      modeCode,
      inputLine: buffer,
      cursorIndex: buffer.length,
      showingResult: result !== "" && buffer.endsWith("="),
      display: result,
      indicators: ["IND_MATH", "IND_DEG"],
    });

    return {
      id,
      modelId,
      get disposed() {
        return disposed;
      },
      pressKey(keyId) {
        if (keyId === "AC") {
          buffer = "";
          result = "0";
        } else if (keyId === "EQ") {
          buffer = `${buffer}=`;
          result = modelId === "model-a" ? "42" : "99";
        } else {
          buffer += keyId;
        }
        return buildFrame();
      },
      setMode(code) {
        modeCode = code;
        mode = code === "2" ? "Complex" : "Calculate";
        return buildFrame();
      },
      getFrame() {
        return buildFrame();
      },
      exportState() {
        return { buffer, result, mode, modeCode };
      },
      importState(snap) {
        if (snap && typeof snap === "object") {
          buffer = snap.buffer ?? "";
          result = snap.result ?? "0";
          mode = snap.mode ?? "Calculate";
          modeCode = snap.modeCode ?? "1";
        }
      },
      resetAll() {
        buffer = "";
        result = "0";
        return buildFrame();
      },
      dispose() {
        disposed = true;
      },
    };
  };
}

function buildTestRegistry(lifecycleLog) {
  const registry = new PluginRegistry();

  registry.registerModel({
    schemaVersion: "1.0.0",
    modelId: "model-a",
    displayName: "Model A",
    vendor: "Casio",
    contractVersion: CONTRACT_VERSION,
    lcdLogicalSize: { width: 192, height: 63 },
    defaultPlugins: {
      backend: "model-a/backend/b1",
      faceplate: "model-a/faceplate/f1",
      lcd: "model-a/lcd/l1",
    },
    plugins: {
      backends: ["model-a/backend/b1", "model-a/backend/b2"],
      faceplates: ["model-a/faceplate/f1", "model-a/faceplate/f2"],
      lcds: ["model-a/lcd/l1", "model-a/lcd/l2"],
    },
  });

  registry.registerModel({
    schemaVersion: "1.0.0",
    modelId: "model-b",
    displayName: "Model B",
    vendor: "Casio",
    contractVersion: CONTRACT_VERSION,
    lcdLogicalSize: { width: 192, height: 63 },
    defaultPlugins: {
      backend: "model-b/backend/b1",
      faceplate: "model-b/faceplate/f1",
      lcd: "model-b/lcd/l1",
    },
    plugins: {
      backends: ["model-b/backend/b1"],
      faceplates: ["model-b/faceplate/f1"],
      lcds: ["model-b/lcd/l1"],
    },
  });

  const reg = (id, kind, modelId, factory) =>
    registry.registerPlugin(
      {
        schemaVersion: "1.0.0",
        id,
        kind,
        modelId,
        displayName: id,
        version: "1.0.0",
        contractVersion: CONTRACT_VERSION,
        entry: "./index.mjs",
      },
      factory
    );

  // Backends
  reg("model-a/backend/b1", PLUGIN_KINDS.BACKEND, "model-a", makeMockBackendFactory("model-a/backend/b1", "model-a"));
  reg("model-a/backend/b2", PLUGIN_KINDS.BACKEND, "model-a", makeMockBackendFactory("model-a/backend/b2", "model-a"));
  reg("model-b/backend/b1", PLUGIN_KINDS.BACKEND, "model-b", makeMockBackendFactory("model-b/backend/b1", "model-b"));

  // Faceplates (decoupled from LCD: only create lcdSlot!)
  const makeFaceplate = (id) => (hostEl, ctx) => {
    lifecycleLog.push(`mount:${id}`);
    const lcdSlot = makeFakeElement(`lcd-slot:${id}`);
    hostEl.children.push(lcdSlot);
    return {
      lcdSlot,
      lcdLogicalSize: { width: 192, height: 63 },
      flashKey(keyId) {
        lifecycleLog.push(`flash:${id}:${keyId}`);
      },
      triggerUserPress(keyId) {
        ctx.onKeyPress(keyId);
      },
      destroy() {
        lifecycleLog.push(`destroy:${id}`);
      },
    };
  };
  reg("model-a/faceplate/f1", PLUGIN_KINDS.FACEPLATE, "model-a", makeFaceplate("model-a/faceplate/f1"));
  reg("model-a/faceplate/f2", PLUGIN_KINDS.FACEPLATE, "model-a", makeFaceplate("model-a/faceplate/f2"));
  reg("model-b/faceplate/f1", PLUGIN_KINDS.FACEPLATE, "model-b", makeFaceplate("model-b/faceplate/f1"));

  // LCDs
  const makeLcd = (id) => (slotEl, ctx) => {
    lifecycleLog.push(`mount:${id}:${ctx.role}`);
    return {
      render(frame) {
        slotEl.text = `${id}:${frame.inputLine}|${frame.display}`;
        lifecycleLog.push(`render:${id}:${ctx.role}:${frame.display}`);
      },
      destroy() {
        lifecycleLog.push(`destroy:${id}:${ctx.role}`);
      },
    };
  };
  reg("model-a/lcd/l1", PLUGIN_KINDS.LCD, "model-a", makeLcd("model-a/lcd/l1"));
  reg("model-a/lcd/l2", PLUGIN_KINDS.LCD, "model-a", makeLcd("model-a/lcd/l2"));
  reg("model-b/lcd/l1", PLUGIN_KINDS.LCD, "model-b", makeLcd("model-b/lcd/l1"));

  // Shared Shells
  const makeShell = (id, withPresenter) => (rootEl) => {
    lifecycleLog.push(`mount:${id}`);
    const faceplateSlot = makeFakeElement(`fp-slot:${id}`);
    const presenterLcdSlot = withPresenter ? makeFakeElement(`presenter-slot:${id}`) : null;
    rootEl.children.push(faceplateSlot);
    return {
      faceplateSlot,
      presenterLcdSlot,
      onFrame(frame) {
        lifecycleLog.push(`shell-frame:${id}:${frame.display}`);
      },
      onKeyEvent(keyId) {
        lifecycleLog.push(`shell-key:${id}:${keyId}`);
      },
      destroy() {
        lifecycleLog.push(`destroy:${id}`);
      },
    };
  };
  reg("shell/desktop", PLUGIN_KINDS.SHELL, "*", makeShell("shell/desktop", true));
  reg("shell/mobile", PLUGIN_KINDS.SHELL, "*", makeShell("shell/mobile", false));

  return registry;
}

// ---------- Tests ----------

test("Contracts validate valid & reject malformed manifests and frames", () => {
  assert.equal(
    validatePluginManifest({
      schemaVersion: "1.0.0",
      id: "casio-fx580vnx/lcd/stn-classic",
      kind: "lcd",
      modelId: "casio-fx580vnx",
      displayName: "STN Classic",
      version: "1.0.0",
      contractVersion: "1.0.0",
      entry: "./index.mjs",
    }).ok,
    true
  );

  // Shell MUST use modelId: "*"
  const badShell = validatePluginManifest({
    schemaVersion: "1.0.0",
    id: "shell/mobile",
    kind: "shell",
    modelId: "casio-fx580vnx",
    displayName: "Bad Shell",
    version: "1.0.0",
    contractVersion: "1.0.0",
    entry: "./index.mjs",
  });
  assert.equal(badShell.ok, false);

  // Incompatible contract major version rejected
  const badContract = validatePluginManifest({
    schemaVersion: "1.0.0",
    id: "casio-fx580vnx/lcd/future",
    kind: "lcd",
    modelId: "casio-fx580vnx",
    displayName: "Future",
    version: "1.0.0",
    contractVersion: "2.0.0",
    entry: "./index.mjs",
  });
  assert.equal(badContract.ok, false);

  // Single-config publish target MUST NOT enable switchers or include > 1 plugin
  const badSingle = validatePublishTarget({
    schemaVersion: "1.0.0",
    targetId: "bad-single",
    appName: "Bad",
    mode: PUBLISH_MODES.SINGLE_CONFIG,
    defaultSelection: { model: "m", backend: "m/backend/b1", faceplate: "m/faceplate/f1", lcd: "m/lcd/l1", shell: "shell/s1" },
    include: { models: ["m"], backends: ["m/backend/b1"], faceplates: ["m/faceplate/f1", "m/faceplate/f2"], lcds: ["m/lcd/l1"], shells: ["shell/s1"] },
    ui: { showModelSwitcher: false, showFaceplateSwitcher: true, showLcdSwitcher: false, showShellSwitcher: false, showBackendSwitcher: false },
  });
  assert.equal(badSingle.ok, false);
  assert.ok(badSingle.errors.some((e) => e.includes("exactly 1 item")));
  assert.ok(badSingle.errors.some((e) => e.includes("showFaceplateSwitcher")));

  assert.equal(validateDisplayFrame({ screen: "NormalInput", mode: "Calculate", display: "42" }).ok, true);
  assert.equal(validateDisplayFrame({ screen: "", mode: "Calculate" }).ok, false);

  assert.equal(
    validateModelManifest({
      schemaVersion: "1.0.0",
      modelId: "casio-fx580vnx",
      displayName: "Casio fx-580VN X",
      vendor: "Casio",
      contractVersion: "1.0.0",
      lcdLogicalSize: { width: 192, height: 63 },
      defaultPlugins: { backend: "casio-fx580vnx/backend/b1", faceplate: "casio-fx580vnx/faceplate/f1", lcd: "casio-fx580vnx/lcd/l1" },
      plugins: { backends: ["casio-fx580vnx/backend/b1"], faceplates: ["casio-fx580vnx/faceplate/f1"], lcds: ["casio-fx580vnx/lcd/l1"] },
    }).ok,
    true
  );
});

test("CalcComposer preserves calculation state across live hot-swaps on all 4 axes & super-app model switch", async () => {
  const log = [];
  const registry = buildTestRegistry(log);
  const superAppTarget = {
    schemaVersion: "1.0.0",
    targetId: "test-super-app",
    appName: "Super App",
    mode: PUBLISH_MODES.SUPER_APP,
    defaultSelection: {
      model: "model-a",
      backend: "model-a/backend/b1",
      faceplate: "model-a/faceplate/f1",
      lcd: "model-a/lcd/l1",
      shell: "shell/desktop",
    },
    include: {
      models: ["model-a", "model-b"],
      backends: ["model-a/backend/b1", "model-a/backend/b2", "model-b/backend/b1"],
      faceplates: ["model-a/faceplate/f1", "model-a/faceplate/f2", "model-b/faceplate/f1"],
      lcds: ["model-a/lcd/l1", "model-a/lcd/l2", "model-b/lcd/l1"],
      shells: ["shell/desktop", "shell/mobile"],
    },
    ui: {
      showModelSwitcher: true,
      showFaceplateSwitcher: true,
      showLcdSwitcher: true,
      showShellSwitcher: true,
      showBackendSwitcher: true,
    },
  };

  const rootEl = makeFakeElement("root");
  const composer = new CalcComposer({ rootEl, registry, targetConfig: superAppTarget });
  await composer.mount();

  // Compute 6*7= -> 42
  await composer.pressKey("6");
  await composer.pressKey("*");
  await composer.pressKey("7");
  const frameAfterEq = await composer.pressKey("EQ");
  assert.equal(frameAfterEq.display, "42");
  assert.equal(frameAfterEq.inputLine, "6*7=");

  // 1. Hot-swap LCD: state MUST remain 42, primary + presenter both re-rendered
  await composer.swapLcd("model-a/lcd/l2");
  assert.equal(composer.lastFrame.display, "42");
  assert.equal(composer.selection.lcd, "model-a/lcd/l2");
  assert.ok(log.includes("destroy:model-a/lcd/l1:primary"));
  assert.ok(log.includes("destroy:model-a/lcd/l1:presenter"));
  assert.ok(log.includes("render:model-a/lcd/l2:primary:42"));
  assert.ok(log.includes("render:model-a/lcd/l2:presenter:42"));

  // 2. Hot-swap Faceplate: state MUST remain 42, LCD remounted into new lcdSlot
  await composer.swapFaceplate("model-a/faceplate/f2");
  assert.equal(composer.lastFrame.display, "42");
  assert.equal(composer.selection.faceplate, "model-a/faceplate/f2");
  assert.ok(log.includes("destroy:model-a/faceplate/f1"));
  assert.ok(log.includes("mount:model-a/faceplate/f2"));

  // 3. Hot-swap Shell (desktop -> mobile): Backend untouched, state MUST remain 42
  await composer.swapShell("shell/mobile");
  assert.equal(composer.lastFrame.display, "42");
  assert.equal(composer.selection.shell, "shell/mobile");
  assert.ok(log.includes("destroy:shell/desktop"));
  assert.ok(log.includes("mount:shell/mobile"));

  // 4. Hot-swap Backend (b1 -> b2): State transferred via exportState/importState!
  await composer.swapBackend("model-a/backend/b2");
  assert.equal(composer.lastFrame.display, "42");
  assert.equal(composer.lastFrame.inputLine, "6*7=");
  assert.equal(composer.selection.backend, "model-a/backend/b2");

  // 5. Reject cross-model plugin mismatch while on model-a
  await assert.rejects(() => composer.swapFaceplate("model-b/faceplate/f1"), /incompatible with active model/);

  // 6. Super-App switch model-a -> model-b: keeps active shell, resolves model-b compatible plugins
  await composer.swapModel("model-b");
  assert.equal(composer.selection.model, "model-b");
  assert.equal(composer.selection.shell, "shell/mobile");
  assert.equal(composer.selection.backend, "model-b/backend/b1");
  assert.equal(composer.selection.faceplate, "model-b/faceplate/f1");
  assert.equal(composer.selection.lcd, "model-b/lcd/l1");
  const modelBFrame = await composer.pressKey("EQ");
  assert.equal(modelBFrame.display, "99");

  await composer.destroy();
  await assert.rejects(() => composer.pressKey("1"), /destroyed/);
});

test("PublishTarget single-config locks all switchers and forbids swapping to excluded plugins", async () => {
  const registry = buildTestRegistry([]);
  const singleTarget = {
    schemaVersion: "1.0.0",
    targetId: "model-a-lean",
    appName: "Model A Lean",
    mode: PUBLISH_MODES.SINGLE_CONFIG,
    defaultSelection: {
      model: "model-a",
      backend: "model-a/backend/b1",
      faceplate: "model-a/faceplate/f1",
      lcd: "model-a/lcd/l1",
      shell: "shell/mobile",
    },
    include: {
      models: ["model-a"],
      backends: ["model-a/backend/b1"],
      faceplates: ["model-a/faceplate/f1"],
      lcds: ["model-a/lcd/l1"],
      shells: ["shell/mobile"],
    },
    ui: {
      showModelSwitcher: false,
      showFaceplateSwitcher: false,
      showLcdSwitcher: false,
      showShellSwitcher: false,
      showBackendSwitcher: false,
    },
  };

  const resolved = resolvePublishTarget(singleTarget, registry);
  assert.deepEqual(resolved.effectiveUi, {
    showModelSwitcher: false,
    showFaceplateSwitcher: false,
    showLcdSwitcher: false,
    showShellSwitcher: false,
    showBackendSwitcher: false,
  });

  const composer = new CalcComposer({
    rootEl: makeFakeElement("root"),
    registry,
    targetConfig: singleTarget,
  });
  await composer.mount();
  await assert.rejects(() => composer.swapFaceplate("model-a/faceplate/f2"), /not included in target/);
  await assert.rejects(() => composer.swapModel("model-b"), /not included in target/);
  await composer.destroy();
});

test("Gate P2 (auditPluginBoundaries) catches illegal cross-plugin, cross-model, and shell->model imports", () => {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "casio-p2-test-"));
  try {
    const writeFile = (rel, content) => {
      const abs = path.join(tmpDir, rel);
      fs.mkdirSync(path.dirname(abs), { recursive: true });
      fs.writeFileSync(abs, content, "utf8");
    };

    // Valid plugin: imports ONLY @casio/contracts and its own sibling file
    writeFile(
      "models/alpha/lcds/lcd-clean/index.mjs",
      `import { validateDisplayFrame } from "../../../../packages/contracts/src/index.mjs";
       import { helper } from "./helper.mjs";
       // comment mentioning "../../faceplates/fp-bad/index.mjs" must be ignored
       export const ok = [validateDisplayFrame, helper];`
    );
    writeFile("models/alpha/lcds/lcd-clean/helper.mjs", `export const helper = 1;`);

    // Illegal 1: Faceplate importing sibling LCD plugin
    writeFile(
      "models/alpha/faceplates/fp-bad/index.mjs",
      `import { ok } from "../../lcds/lcd-clean/index.mjs"; export default ok;`
    );
    // Illegal 2: Model beta importing Model alpha
    writeFile(
      "models/beta/backends/be-bad/index.mjs",
      `import { ok } from "../../../alpha/lcds/lcd-clean/index.mjs"; export default ok;`
    );
    // Illegal 3: Shared shell importing a model plugin
    writeFile(
      "shells/shell-bad/index.mjs",
      `const x = await import("../../models/alpha/faceplates/fp-bad/index.mjs"); export default x;`
    );

    const res = auditPluginBoundaries(tmpDir);
    assert.equal(res.ok, false);
    assert.equal(res.violations.length, 3);
    assert.ok(res.violations.some((v) => v.pluginId === "alpha/faceplate/fp-bad" && v.reason.includes("cross-plugin")));
    assert.ok(res.violations.some((v) => v.pluginId === "beta/backend/be-bad" && v.reason.includes("cross-model")));
    assert.ok(res.violations.some((v) => v.pluginId === "shell/shell-bad" && v.reason.includes("model-agnostic")));
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});

test("Gate P1 (auditPlatformManifests) validates complete synthetic workspace and flags missing entries", () => {
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "casio-p1-test-"));
  try {
    const writeJson = (rel, obj) => {
      const abs = path.join(tmpDir, rel);
      fs.mkdirSync(path.dirname(abs), { recursive: true });
      fs.writeFileSync(abs, JSON.stringify(obj, null, 2), "utf8");
    };
    const writeText = (rel, content) => {
      const abs = path.join(tmpDir, rel);
      fs.mkdirSync(path.dirname(abs), { recursive: true });
      fs.writeFileSync(abs, content, "utf8");
    };

    writeJson("models/alpha/model.manifest.json", {
      schemaVersion: "1.0.0",
      modelId: "alpha",
      displayName: "Alpha",
      vendor: "Test",
      contractVersion: "1.0.0",
      lcdLogicalSize: { width: 192, height: 63 },
      defaultPlugins: { backend: "alpha/backend/b1", faceplate: "alpha/faceplate/f1", lcd: "alpha/lcd/l1" },
      plugins: { backends: ["alpha/backend/b1"], faceplates: ["alpha/faceplate/f1"], lcds: ["alpha/lcd/l1"] },
    });
    for (const [dir, kind, name] of [
      ["backends", "backend", "b1"],
      ["faceplates", "faceplate", "f1"],
      ["lcds", "lcd", "l1"],
    ]) {
      writeJson(`models/alpha/${dir}/${name}/plugin.manifest.json`, {
        schemaVersion: "1.0.0",
        id: `alpha/${kind}/${name}`,
        kind,
        modelId: "alpha",
        displayName: name,
        version: "1.0.0",
        contractVersion: "1.0.0",
        entry: "./index.mjs",
      });
      writeText(`models/alpha/${dir}/${name}/index.mjs`, "export default () => ({});");
    }
    writeJson("shells/s1/plugin.manifest.json", {
      schemaVersion: "1.0.0",
      id: "shell/s1",
      kind: "shell",
      modelId: "*",
      displayName: "Shell 1",
      version: "1.0.0",
      contractVersion: "1.0.0",
      entry: "./index.mjs",
    });
    writeText("shells/s1/index.mjs", "export default () => ({});");

    writeJson("publish-targets/alpha-single.json", {
      schemaVersion: "1.0.0",
      targetId: "alpha-single",
      appName: "Alpha Single",
      mode: "single-config",
      defaultSelection: { model: "alpha", backend: "alpha/backend/b1", faceplate: "alpha/faceplate/f1", lcd: "alpha/lcd/l1", shell: "shell/s1" },
      include: { models: ["alpha"], backends: ["alpha/backend/b1"], faceplates: ["alpha/faceplate/f1"], lcds: ["alpha/lcd/l1"], shells: ["shell/s1"] },
      ui: { showModelSwitcher: false, showFaceplateSwitcher: false, showLcdSwitcher: false, showShellSwitcher: false, showBackendSwitcher: false },
    });

    const passRes = auditPlatformManifests(tmpDir, { requireNonEmpty: true });
    assert.equal(passRes.ok, true, passRes.errors.join("\n"));
    assert.equal(passRes.summary.models, 1);
    assert.equal(passRes.summary.targets, 1);

    // Delete entry file -> Gate P1 must catch it
    fs.unlinkSync(path.join(tmpDir, "models/alpha/lcds/l1/index.mjs"));
    const failRes = auditPlatformManifests(tmpDir, { requireNonEmpty: true });
    assert.equal(failRes.ok, false);
    assert.ok(failRes.errors.some((e) => e.includes("entry './index.mjs' not found")));
  } finally {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  }
});
