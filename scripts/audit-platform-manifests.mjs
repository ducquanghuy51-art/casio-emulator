#!/usr/bin/env node
/**
 * Gate P1: Manifest & Publish-Target Schema Audit (DES-004 §5)
 *
 * Audits:
 *  - models/<model-id>/model.manifest.json
 *  - models/<model-id>/{backends,faceplates,lcds}/<name>/plugin.manifest.json
 *  - shells/<name>/plugin.manifest.json
 *  - publish-targets/<target-id>.json
 *
 * Checks:
 *  1. 100% JSON schema validity via @casio/contracts validators
 *  2. Directory path matches declared modelId, kind, and plugin id
 *  3. Entry file (`manifest.entry`) exists on disk
 *  4. ModelManifest plugin lists match discovered plugin manifests
 *  5. Every PublishTargetConfig resolves cleanly against discovered models & plugins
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
const DEFAULT_ROOT = path.resolve(__dirname, "..");

const KIND_DIR_MAP = [
  { dir: "backends", kind: PLUGIN_KINDS.BACKEND },
  { dir: "faceplates", kind: PLUGIN_KINDS.FACEPLATE },
  { dir: "lcds", kind: PLUGIN_KINDS.LCD },
];

function readJsonSafe(filePath, errors) {
  try {
    return JSON.parse(fs.readFileSync(filePath, "utf8"));
  } catch (err) {
    errors.push(`JSON parse failed at ${filePath}: ${err.message}`);
    return null;
  }
}

function listSubdirs(dirPath) {
  if (!fs.existsSync(dirPath)) return [];
  return fs
    .readdirSync(dirPath, { withFileTypes: true })
    .filter((d) => d.isDirectory())
    .map((d) => d.name)
    .sort();
}

export function auditPlatformManifests(rootDir = DEFAULT_ROOT, options = {}) {
  const errors = [];
  const summary = {
    models: 0,
    plugins: { backend: 0, faceplate: 0, lcd: 0, shell: 0 },
    targets: 0,
  };

  const registry = new PluginRegistry();
  const discoveredModels = new Map();
  const discoveredPlugins = new Map();

  // 1. Scan models/<model-id>/
  const modelsRoot = path.join(rootDir, "models");
  for (const modelDirName of listSubdirs(modelsRoot)) {
    const modelDir = path.join(modelsRoot, modelDirName);
    const manifestPath = path.join(modelDir, "model.manifest.json");
    if (!fs.existsSync(manifestPath)) {
      errors.push(`Missing model.manifest.json in ${path.relative(rootDir, modelDir)}`);
      continue;
    }
    const modelManifest = readJsonSafe(manifestPath, errors);
    if (!modelManifest) continue;

    const check = validateModelManifest(modelManifest);
    if (!check.ok) {
      errors.push(
        `Invalid ${path.relative(rootDir, manifestPath)}: ${check.errors.join("; ")}`
      );
      continue;
    }
    if (modelManifest.modelId !== modelDirName) {
      errors.push(
        `${path.relative(rootDir, manifestPath)}: modelId '${modelManifest.modelId}' does not match directory '${modelDirName}'`
      );
    }

    discoveredModels.set(modelManifest.modelId, { manifest: modelManifest, dir: modelDir });
    registry.registerModel(modelManifest);
    summary.models += 1;

    // Scan backends / faceplates / lcds inside modelDir
    for (const { dir: axisDirName, kind } of KIND_DIR_MAP) {
      const axisRoot = path.join(modelDir, axisDirName);
      for (const pluginDirName of listSubdirs(axisRoot)) {
        const pluginDir = path.join(axisRoot, pluginDirName);
        const pManifestPath = path.join(pluginDir, "plugin.manifest.json");
        if (!fs.existsSync(pManifestPath)) {
          errors.push(`Missing plugin.manifest.json in ${path.relative(rootDir, pluginDir)}`);
          continue;
        }
        const pManifest = readJsonSafe(pManifestPath, errors);
        if (!pManifest) continue;

        const pCheck = validatePluginManifest(pManifest);
        if (!pCheck.ok) {
          errors.push(
            `Invalid ${path.relative(rootDir, pManifestPath)}: ${pCheck.errors.join("; ")}`
          );
          continue;
        }

        const expectedId = `${modelDirName}/${kind}/${pluginDirName}`;
        if (pManifest.id !== expectedId) {
          errors.push(
            `${path.relative(rootDir, pManifestPath)}: id '${pManifest.id}' does not match path-derived id '${expectedId}'`
          );
        }
        if (pManifest.kind !== kind) {
          errors.push(
            `${path.relative(rootDir, pManifestPath)}: kind '${pManifest.kind}' inside '${axisDirName}/' (expected '${kind}')`
          );
        }
        if (pManifest.modelId !== modelDirName) {
          errors.push(
            `${path.relative(rootDir, pManifestPath)}: modelId '${pManifest.modelId}' inside 'models/${modelDirName}/'`
          );
        }

        const entryAbs = path.resolve(pluginDir, pManifest.entry);
        if (!fs.existsSync(entryAbs)) {
          errors.push(
            `${path.relative(rootDir, pManifestPath)}: entry '${pManifest.entry}' not found at ${path.relative(rootDir, entryAbs)}`
          );
        }

        discoveredPlugins.set(pManifest.id, { manifest: pManifest, dir: pluginDir });
        registry.registerPlugin(pManifest, () => ({}));
        summary.plugins[kind] += 1;
      }
    }
  }

  // 2. Scan shells/<shell-name>/
  const shellsRoot = path.join(rootDir, "shells");
  for (const shellDirName of listSubdirs(shellsRoot)) {
    const shellDir = path.join(shellsRoot, shellDirName);
    const pManifestPath = path.join(shellDir, "plugin.manifest.json");
    if (!fs.existsSync(pManifestPath)) {
      errors.push(`Missing plugin.manifest.json in ${path.relative(rootDir, shellDir)}`);
      continue;
    }
    const pManifest = readJsonSafe(pManifestPath, errors);
    if (!pManifest) continue;

    const pCheck = validatePluginManifest(pManifest);
    if (!pCheck.ok) {
      errors.push(
        `Invalid ${path.relative(rootDir, pManifestPath)}: ${pCheck.errors.join("; ")}`
      );
      continue;
    }

    const expectedId = `shell/${shellDirName}`;
    if (pManifest.id !== expectedId) {
      errors.push(
        `${path.relative(rootDir, pManifestPath)}: id '${pManifest.id}' does not match path-derived id '${expectedId}'`
      );
    }
    if (pManifest.kind !== PLUGIN_KINDS.SHELL) {
      errors.push(
        `${path.relative(rootDir, pManifestPath)}: kind '${pManifest.kind}' inside 'shells/' (expected 'shell')`
      );
    }
    const entryAbs = path.resolve(shellDir, pManifest.entry);
    if (!fs.existsSync(entryAbs)) {
      errors.push(
        `${path.relative(rootDir, pManifestPath)}: entry '${pManifest.entry}' not found at ${path.relative(rootDir, entryAbs)}`
      );
    }

    discoveredPlugins.set(pManifest.id, { manifest: pManifest, dir: shellDir });
    registry.registerPlugin(pManifest, () => ({}));
    summary.plugins.shell += 1;
  }

  // 3. Cross-check every ModelManifest's declared plugin IDs against discovered plugins
  for (const [modelId, { manifest }] of discoveredModels.entries()) {
    for (const [listKey, expectedKind] of [
      ["backends", PLUGIN_KINDS.BACKEND],
      ["faceplates", PLUGIN_KINDS.FACEPLATE],
      ["lcds", PLUGIN_KINDS.LCD],
    ]) {
      for (const pid of manifest.plugins[listKey]) {
        const found = discoveredPlugins.get(pid);
        if (!found) {
          errors.push(`Model '${modelId}' references missing ${expectedKind} plugin '${pid}'`);
        } else if (found.manifest.kind !== expectedKind || found.manifest.modelId !== modelId) {
          errors.push(
            `Model '${modelId}' lists '${pid}' under ${listKey}, but plugin declares kind='${found.manifest.kind}', modelId='${found.manifest.modelId}'`
          );
        }
      }
    }
  }

  // 4. Scan publish-targets/*.json
  const targetsRoot = path.join(rootDir, "publish-targets");
  if (fs.existsSync(targetsRoot)) {
    const files = fs
      .readdirSync(targetsRoot)
      .filter((f) => f.endsWith(".json"))
      .sort();
    for (const fileName of files) {
      const targetPath = path.join(targetsRoot, fileName);
      const targetJson = readJsonSafe(targetPath, errors);
      if (!targetJson) continue;
      summary.targets += 1;

      const tCheck = validatePublishTarget(targetJson);
      if (!tCheck.ok) {
        errors.push(`Invalid ${path.relative(rootDir, targetPath)}: ${tCheck.errors.join("; ")}`);
        continue;
      }
      const expectedTargetId = fileName.replace(/\.json$/, "");
      if (targetJson.targetId !== expectedTargetId) {
        errors.push(
          `${path.relative(rootDir, targetPath)}: targetId '${targetJson.targetId}' must match filename '${expectedTargetId}'`
        );
      }
      try {
        resolvePublishTarget(targetJson, registry);
      } catch (err) {
        errors.push(`${path.relative(rootDir, targetPath)}: ${err.message}`);
      }
    }
  }

  if (options.requireNonEmpty && summary.models === 0) {
    errors.push("Gate P1 (--require-non-empty): expected at least 1 model under models/");
  }

  return {
    ok: errors.length === 0,
    errors,
    summary,
  };
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  const requireNonEmpty = process.argv.includes("--require-non-empty");
  const result = auditPlatformManifests(DEFAULT_ROOT, { requireNonEmpty });
  const p = result.summary.plugins;
  if (!result.ok) {
    console.error(`[Gate P1] FAIL — ${result.errors.length} violation(s):`);
    for (const e of result.errors) console.error(`  - ${e}`);
    process.exit(1);
  }
  console.log(
    `[Gate P1] PASS — models=${result.summary.models}, backends=${p.backend}, faceplates=${p.faceplate}, lcds=${p.lcd}, shells=${p.shell}, targets=${result.summary.targets}`
  );
}
