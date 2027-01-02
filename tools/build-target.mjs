#!/usr/bin/env node
/**
 * 3-Mode Publish Target Builder & Static Tree-Shaker (DES-004 §3.3, PLAN-004 P4)
 *
 * Usage:
 *   node tools/build-target.mjs <target-id>
 *   node tools/build-target.mjs --all
 *
 * Outputs a 100% self-contained, statically tree-shaken deployable app into:
 *   dist/apps/<target-id>/
 * containing ZERO files and ZERO import references to any model or plugin outside `target.include`.
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

import {
  PLUGIN_KINDS,
  validateModelManifest,
  validatePluginManifest,
  validatePublishTarget,
} from "../packages/contracts/src/index.mjs";
import { PluginRegistry, resolvePublishTarget } from "../packages/composer/src/index.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "..");

const KIND_TO_DIR = {
  [PLUGIN_KINDS.BACKEND]: "backends",
  [PLUGIN_KINDS.FACEPLATE]: "faceplates",
  [PLUGIN_KINDS.LCD]: "lcds",
};

function readJson(p) {
  return JSON.parse(fs.readFileSync(p, "utf8"));
}

function copyFileClean(srcAbs, dstAbs) {
  fs.mkdirSync(path.dirname(dstAbs), { recursive: true });
  fs.copyFileSync(srcAbs, dstAbs);
}

function copyDirClean(srcDir, dstDir) {
  if (!fs.existsSync(srcDir)) return;
  for (const entry of fs.readdirSync(srcDir, { withFileTypes: true })) {
    const srcAbs = path.join(srcDir, entry.name);
    const dstAbs = path.join(dstDir, entry.name);
    if (entry.isDirectory()) copyDirClean(srcAbs, dstAbs);
    else copyFileClean(srcAbs, dstAbs);
  }
}

function collectFilesWithSize(rootDir) {
  const files = [];
  let totalBytes = 0;
  function walk(dir) {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const abs = path.join(dir, entry.name);
      if (entry.isDirectory()) walk(abs);
      else {
        const size = fs.statSync(abs).size;
        totalBytes += size;
        files.push({ path: path.relative(rootDir, abs).split(path.sep).join("/"), bytes: size });
      }
    }
  }
  walk(rootDir);
  files.sort((a, b) => a.path.localeCompare(b.path));
  return { files, totalBytes };
}

function resolvePluginRelDir(pluginId, kind) {
  if (kind === PLUGIN_KINDS.SHELL) {
    const name = pluginId.replace(/^shell\//, "");
    return `shells/${name}`;
  }
  const [modelId, , name] = pluginId.split("/");
  return `models/${modelId}/${KIND_TO_DIR[kind]}/${name}`;
}

export function buildPublishTarget(targetId, rootDir = REPO_ROOT) {
  const targetPath = path.join(rootDir, "publish-targets", `${targetId}.json`);
  if (!fs.existsSync(targetPath)) {
    throw new Error(`Publish target not found: ${targetPath}`);
  }
  const targetConfig = readJson(targetPath);
  const tCheck = validatePublishTarget(targetConfig);
  if (!tCheck.ok) {
    throw new Error(`Invalid target '${targetId}': ${tCheck.errors.join("; ")}`);
  }

  // Validate against registry containing ONLY the included models & plugins
  const registry = new PluginRegistry();
  const includedModelManifests = [];
  const includedPluginSpecs = [];

  for (const modelId of targetConfig.include.models) {
    const mPath = path.join(rootDir, "models", modelId, "model.manifest.json");
    const mJson = readJson(mPath);
    const mCheck = validateModelManifest(mJson);
    if (!mCheck.ok) throw new Error(`Invalid model manifest '${modelId}': ${mCheck.errors.join("; ")}`);
    // Filter model's declared plugin lists down to included plugins in build output so zero excluded IDs appear!
    const trimmedModel = {
      ...mJson,
      defaultPlugins: {
        backend: targetConfig.include.backends.find((id) => id.startsWith(`${modelId}/`)) || mJson.defaultPlugins.backend,
        faceplate: targetConfig.include.faceplates.find((id) => id.startsWith(`${modelId}/`)) || mJson.defaultPlugins.faceplate,
        lcd: targetConfig.include.lcds.find((id) => id.startsWith(`${modelId}/`)) || mJson.defaultPlugins.lcd,
      },
      plugins: {
        backends: mJson.plugins.backends.filter((id) => targetConfig.include.backends.includes(id)),
        faceplates: mJson.plugins.faceplates.filter((id) => targetConfig.include.faceplates.includes(id)),
        lcds: mJson.plugins.lcds.filter((id) => targetConfig.include.lcds.includes(id)),
      },
    };
    registry.registerModel(trimmedModel);
    includedModelManifests.push({ modelId, manifest: trimmedModel });
  }

  const axisPairs = [
    [targetConfig.include.backends, PLUGIN_KINDS.BACKEND],
    [targetConfig.include.faceplates, PLUGIN_KINDS.FACEPLATE],
    [targetConfig.include.lcds, PLUGIN_KINDS.LCD],
    [targetConfig.include.shells, PLUGIN_KINDS.SHELL],
  ];

  for (const [ids, kind] of axisPairs) {
    for (const id of ids) {
      const relDir = resolvePluginRelDir(id, kind);
      const pManifestPath = path.join(rootDir, relDir, "plugin.manifest.json");
      const pJson = readJson(pManifestPath);
      const pCheck = validatePluginManifest(pJson);
      if (!pCheck.ok) throw new Error(`Invalid plugin manifest '${id}': ${pCheck.errors.join("; ")}`);
      registry.registerPlugin(pJson, () => ({}));
      const entryRel = `./${relDir}/${pJson.entry.replace(/^\.\//, "")}`;
      includedPluginSpecs.push({ id, kind, relDir, manifest: pJson, entryRel });
    }
  }

  // Final strict compatibility check
  resolvePublishTarget(targetConfig, registry);

  // Clean & populate dist/apps/<targetId>/
  const outDir = path.join(rootDir, "dist", "apps", targetId);
  fs.rmSync(outDir, { recursive: true, force: true });
  fs.mkdirSync(outDir, { recursive: true });

  // 1. Copy thin web-pwa host
  const indexHtml = fs
    .readFileSync(path.join(rootDir, "apps/web-pwa/index.html"), "utf8")
    .replace(/__APP_NAME__/g, targetConfig.appName);
  fs.writeFileSync(path.join(outDir, "index.html"), indexHtml, "utf8");
  copyFileClean(path.join(rootDir, "apps/web-pwa/app.mjs"), path.join(outDir, "app.mjs"));

  // 2. Copy core platform packages (@casio/contracts runtime .mjs + @casio/composer src only)
  copyFileClean(path.join(rootDir, "packages/contracts/src/index.mjs"), path.join(outDir, "packages/contracts/src/index.mjs"));
  copyFileClean(path.join(rootDir, "packages/contracts/src/types.mjs"), path.join(outDir, "packages/contracts/src/types.mjs"));
  copyDirClean(path.join(rootDir, "packages/composer/src"), path.join(outDir, "packages/composer/src"));

  // 3. Conditionally copy ONLY required shared runtime packages (true tree-shaking!)
  const needsWasmSdk = targetConfig.include.backends.includes("casio-fx580vnx/backend/rust-wasm-v1");
  if (needsWasmSdk) {
    copyDirClean(path.join(rootDir, "packages/web-sdk/src"), path.join(outDir, "packages/web-sdk/src"));
    copyFileClean(
      path.join(rootDir, "packages/web-sdk/dist/casio_wasm.wasm"),
      path.join(outDir, "packages/web-sdk/dist/casio_wasm.wasm")
    );
  }

  const needsFx580UiSpec = targetConfig.include.models.includes("casio-fx580vnx");
  if (needsFx580UiSpec) {
    copyDirClean(
      path.join(rootDir, "casio-fx580vnx-ui-spec/02-extracted-blueprint"),
      path.join(outDir, "casio-fx580vnx-ui-spec/02-extracted-blueprint")
    );
    copyDirClean(
      path.join(rootDir, "casio-fx580vnx-ui-spec/03-svg-glyphs"),
      path.join(outDir, "casio-fx580vnx-ui-spec/03-svg-glyphs")
    );
    copyFileClean(
      path.join(rootDir, "casio-fx580vnx-ui-spec/src/faceplate-renderer.js"),
      path.join(outDir, "casio-fx580vnx-ui-spec/src/faceplate-renderer.js")
    );
    copyFileClean(
      path.join(rootDir, "casio-fx580vnx-ui-spec/src/lcd-renderer.js"),
      path.join(outDir, "casio-fx580vnx-ui-spec/src/lcd-renderer.js")
    );
    const needsPixelEngine =
      targetConfig.include.lcds.includes("casio-fx580vnx/lcd/stn-pixel-exact-192x63") ||
      targetConfig.include.lcds.includes("casio-fx580vnx/lcd/high-contrast-oled");
    if (needsPixelEngine) {
      copyDirClean(
        path.join(rootDir, "casio-fx580vnx-ui-spec/src/lcd-pixel-engine"),
        path.join(outDir, "casio-fx580vnx-ui-spec/src/lcd-pixel-engine")
      );
    }
  }

  // 4. Copy ONLY included plugin directories (and trimmed model manifests)
  for (const { modelId, manifest } of includedModelManifests) {
    const dst = path.join(outDir, "models", modelId, "model.manifest.json");
    fs.mkdirSync(path.dirname(dst), { recursive: true });
    fs.writeFileSync(dst, JSON.stringify(manifest, null, 2), "utf8");
  }
  for (const spec of includedPluginSpecs) {
    copyDirClean(path.join(rootDir, spec.relDir), path.join(outDir, spec.relDir));
  }

  // 5. Generate static tree-shaken generated-registry.mjs
  const importLines = [
    `import { PluginRegistry } from "./packages/composer/src/index.mjs";`,
  ];
  const registerLines = [];

  for (const { manifest } of includedModelManifests) {
    registerLines.push(`  registry.registerModel(${JSON.stringify(manifest)});`);
  }
  includedPluginSpecs.forEach((spec, idx) => {
    const varName = `pluginFactory_${idx}`;
    importLines.push(`import ${varName} from ${JSON.stringify(spec.entryRel)};`);
    registerLines.push(`  registry.registerPlugin(${JSON.stringify(spec.manifest)}, ${varName});`);
  });

  const registrySource = `/**
 * AUTO-GENERATED STATIC REGISTRY (tree-shaken for target: ${targetId})
 * Mode: ${targetConfig.mode}
 * Models: ${targetConfig.include.models.join(", ")}
 * Plugins: ${includedPluginSpecs.length}
 */
${importLines.join("\n")}

export const TARGET_CONFIG = ${JSON.stringify(targetConfig, null, 2)};

export function buildRegistry() {
  const registry = new PluginRegistry();
${registerLines.join("\n")}
  return registry;
}
`;
  fs.writeFileSync(path.join(outDir, "generated-registry.mjs"), registrySource, "utf8");

  // 6. Write build-manifest.json
  const stats = collectFilesWithSize(outDir);
  const buildManifest = {
    targetId,
    appName: targetConfig.appName,
    mode: targetConfig.mode,
    fileCount: stats.files.length,
    totalBytes: stats.totalBytes,
    includedModels: targetConfig.include.models,
    includedPlugins: includedPluginSpecs.map((s) => s.id),
    files: stats.files,
  };
  fs.writeFileSync(path.join(outDir, "build-manifest.json"), JSON.stringify(buildManifest, null, 2), "utf8");
  return buildManifest;
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  const arg = process.argv[2];
  if (!arg) {
    console.error("Usage: node tools/build-target.mjs <target-id | --all>");
    process.exit(1);
  }
  const targetsDir = path.join(REPO_ROOT, "publish-targets");
  const ids =
    arg === "--all"
      ? fs
          .readdirSync(targetsDir)
          .filter((f) => f.endsWith(".json"))
          .map((f) => f.replace(/\.json$/, ""))
          .sort()
      : [arg];

  for (const id of ids) {
    const res = buildPublishTarget(id, REPO_ROOT);
    console.log(
      `[build-target] BUILT dist/apps/${res.targetId}/ | mode=${res.mode} | models=${res.includedModels.length} | plugins=${res.includedPlugins.length} | files=${res.fileCount} | size=${(res.totalBytes / 1024).toFixed(1)} KB`
    );
  }
}
