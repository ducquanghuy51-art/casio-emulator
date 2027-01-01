#!/usr/bin/env node
/**
 * Gate P2: Plugin Boundary Guard (DES-004 §5)
 *
 * Statically scans every JS/MJS/TS/TSX source file inside:
 *   - models/<model-id>/{backends,faceplates,lcds}/<plugin-name>/
 *   - shells/<shell-name>/
 *
 * Enforces strict package independence so every part can be developed, tested,
 * and tree-shaken independently:
 *   1. ZERO cross-plugin imports (a faceplate NEVER imports an LCD or another faceplate;
 *      an LCD NEVER imports a faceplate or backend; a backend NEVER imports UI).
 *   2. ZERO cross-model imports (model A NEVER imports anything from model B).
 *   3. Shells (`shells/<name>`) NEVER import from `models/*`, `packages/web-sdk/*`,
 *      or `casio-fx580vnx-ui-spec/*` — ONLY `packages/contracts/*` or own files.
 *   4. No plugin may import `packages/composer/*`, `apps/*`, or `tools/*`.
 *   5. Phase-1 zero-regression allowance ONLY for `models/casio-fx580vnx/`:
 *      - `backends/*` may import `packages/web-sdk/*`
 *      - `faceplates/*` may import `casio-fx580vnx-ui-spec/*` EXCEPT `lcd-renderer.js`
 *      - `lcds/*` may import `casio-fx580vnx-ui-spec/*` EXCEPT `faceplate-renderer.js`
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const DEFAULT_ROOT = path.resolve(__dirname, "..");

const SOURCE_EXTS = new Set([".js", ".mjs", ".cjs", ".ts", ".tsx"]);

function toPosix(p) {
  return p.split(path.sep).join("/");
}

function stripComments(source) {
  // Replace block comments and single-line comments while preserving string literals
  return source.replace(
    /("(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|`(?:\\.|[^`\\])*`)|\/\*[\s\S]*?\*\/|\/\/[^\n]*/g,
    (match, strLit) => (strLit ? strLit : "")
  );
}

/**
 * Extracts all static and dynamic import/export/require module specifiers from source text.
 */
export function extractImportSpecifiers(source) {
  const clean = stripComments(source);
  const specifiers = [];
  const patterns = [
    /\b(?:import|export)\s+(?:type\s+)?(?:[\s\S]*?\s+from\s+)?["']([^"']+)["']/g,
    /\bimport\s*\(\s*["']([^"']+)["']\s*\)/g,
    /\brequire\s*\(\s*["']([^"']+)["']\s*\)/g,
  ];
  for (const re of patterns) {
    let m;
    while ((m = re.exec(clean)) !== null) {
      specifiers.push(m[1]);
    }
  }
  return specifiers;
}

function walkFiles(dir) {
  if (!fs.existsSync(dir)) return [];
  const results = [];
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const abs = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      results.push(...walkFiles(abs));
    } else if (SOURCE_EXTS.has(path.extname(entry.name))) {
      results.push(abs);
    }
  }
  return results;
}

function resolveImportToRelPosix(rootDir, fileAbs, specifier) {
  if (specifier.startsWith("node:")) return { kind: "node-builtin", target: specifier };
  if (specifier === "@casio/contracts" || specifier.startsWith("@casio/contracts/")) {
    return { kind: "repo", target: "packages/contracts/src/index.mjs" };
  }
  if (specifier === "@casio/web-sdk" || specifier.startsWith("@casio/web-sdk/")) {
    return { kind: "repo", target: "packages/web-sdk/src/index.mjs" };
  }
  if (specifier === "@casio/composer" || specifier.startsWith("@casio/composer/")) {
    return { kind: "repo", target: "packages/composer/src/index.mjs" };
  }
  if (specifier.startsWith(".")) {
    const resolved = path.resolve(path.dirname(fileAbs), specifier);
    const rel = toPosix(path.relative(rootDir, resolved));
    return { kind: "repo", target: rel };
  }
  return { kind: "external", target: specifier };
}

function checkAllowedTarget(owner, targetPosix) {
  // 1. Always allowed: own plugin directory
  if (targetPosix === owner.dirPosix || targetPosix.startsWith(`${owner.dirPosix}/`)) {
    return { ok: true };
  }
  // 2. Always allowed: packages/contracts/
  if (targetPosix.startsWith("packages/contracts/")) {
    return { ok: true };
  }

  // 3. Explicit forbidden zones for ALL plugins
  if (targetPosix.startsWith("packages/composer/")) {
    return { ok: false, reason: "plugins must not import @casio/composer (inversion of control)" };
  }
  if (targetPosix.startsWith("apps/") || targetPosix.startsWith("tools/")) {
    return { ok: false, reason: "plugins must not depend on apps/ or tools/" };
  }

  // 4. Shell plugin rules: strictly contracts + own directory ONLY
  if (owner.kind === "shell") {
    return {
      ok: false,
      reason: `shell '${owner.id}' is model-agnostic and may only import its own files or packages/contracts/ (attempted '${targetPosix}')`,
    };
  }

  // 5. Model plugin rules
  // Model-shared read-only data (kb/ or spec/) inside the SAME model is allowed
  if (
    targetPosix.startsWith(`models/${owner.modelId}/kb/`) ||
    targetPosix.startsWith(`models/${owner.modelId}/spec/`)
  ) {
    return { ok: true };
  }

  // Forbidden: another model entirely
  if (targetPosix.startsWith("models/") && !targetPosix.startsWith(`models/${owner.modelId}/`)) {
    return {
      ok: false,
      reason: `cross-model import forbidden: '${owner.id}' cannot import '${targetPosix}'`,
    };
  }

  // Forbidden: sibling plugin in the same model (another backend/faceplate/lcd)
  if (targetPosix.startsWith(`models/${owner.modelId}/`)) {
    return {
      ok: false,
      reason: `cross-plugin import forbidden: '${owner.id}' cannot import sibling plugin '${targetPosix}'`,
    };
  }

  // Forbidden: shells
  if (targetPosix.startsWith("shells/")) {
    return {
      ok: false,
      reason: `model plugin '${owner.id}' cannot import shell '${targetPosix}'`,
    };
  }

  // Backend allowance: packages/web-sdk/
  if (owner.kind === "backend" && targetPosix.startsWith("packages/web-sdk/")) {
    return { ok: true };
  }

  // Phase-1 zero-regression allowance for casio-fx580vnx shared UI spec assets (strictly decoupled!)
  if (owner.modelId === "casio-fx580vnx" && targetPosix.startsWith("casio-fx580vnx-ui-spec/")) {
    if (owner.kind === "faceplate") {
      if (targetPosix.includes("lcd-renderer")) {
        return {
          ok: false,
          reason: `faceplate '${owner.id}' MUST NOT import LCD renderer ('${targetPosix}')`,
        };
      }
      return { ok: true };
    }
    if (owner.kind === "lcd") {
      if (targetPosix.includes("faceplate-renderer")) {
        return {
          ok: false,
          reason: `LCD '${owner.id}' MUST NOT import faceplate renderer ('${targetPosix}')`,
        };
      }
      return { ok: true };
    }
    return {
      ok: false,
      reason: `backend '${owner.id}' cannot import UI spec file '${targetPosix}'`,
    };
  }

  return {
    ok: false,
    reason: `unapproved dependency outside plugin boundary: '${targetPosix}'`,
  };
}

function discoverPluginRoots(rootDir) {
  const owners = [];
  const modelsRoot = path.join(rootDir, "models");
  if (fs.existsSync(modelsRoot)) {
    for (const mEntry of fs.readdirSync(modelsRoot, { withFileTypes: true })) {
      if (!mEntry.isDirectory()) continue;
      const modelId = mEntry.name;
      for (const [axisDir, kind] of [
        ["backends", "backend"],
        ["faceplates", "faceplate"],
        ["lcds", "lcd"],
      ]) {
        const axisAbs = path.join(modelsRoot, modelId, axisDir);
        if (!fs.existsSync(axisAbs)) continue;
        for (const pEntry of fs.readdirSync(axisAbs, { withFileTypes: true })) {
          if (!pEntry.isDirectory()) continue;
          const dirAbs = path.join(axisAbs, pEntry.name);
          owners.push({
            id: `${modelId}/${kind}/${pEntry.name}`,
            kind,
            modelId,
            dirAbs,
            dirPosix: toPosix(path.relative(rootDir, dirAbs)),
          });
        }
      }
    }
  }

  const shellsRoot = path.join(rootDir, "shells");
  if (fs.existsSync(shellsRoot)) {
    for (const sEntry of fs.readdirSync(shellsRoot, { withFileTypes: true })) {
      if (!sEntry.isDirectory()) continue;
      const dirAbs = path.join(shellsRoot, sEntry.name);
      owners.push({
        id: `shell/${sEntry.name}`,
        kind: "shell",
        modelId: "*",
        dirAbs,
        dirPosix: toPosix(path.relative(rootDir, dirAbs)),
      });
    }
  }

  return owners;
}

export function auditPluginBoundaries(rootDir = DEFAULT_ROOT) {
  const owners = discoverPluginRoots(rootDir);
  const violations = [];
  let scannedFiles = 0;
  let scannedImports = 0;

  for (const owner of owners) {
    const files = walkFiles(owner.dirAbs);
    for (const fileAbs of files) {
      scannedFiles += 1;
      const relFile = toPosix(path.relative(rootDir, fileAbs));
      const src = fs.readFileSync(fileAbs, "utf8");
      const specifiers = extractImportSpecifiers(src);
      for (const spec of specifiers) {
        scannedImports += 1;
        const resolved = resolveImportToRelPosix(rootDir, fileAbs, spec);
        if (resolved.kind === "node-builtin") continue;
        if (resolved.kind === "external") {
          violations.push({
            pluginId: owner.id,
            file: relFile,
            specifier: spec,
            reason: `disallowed bare/external specifier '${spec}' (zero-dependency plugins only)`,
          });
          continue;
        }
        const check = checkAllowedTarget(owner, resolved.target);
        if (!check.ok) {
          violations.push({
            pluginId: owner.id,
            file: relFile,
            specifier: spec,
            target: resolved.target,
            reason: check.reason,
          });
        }
      }
    }
  }

  return {
    ok: violations.length === 0,
    pluginCount: owners.length,
    scannedFiles,
    scannedImports,
    violations,
  };
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  const result = auditPluginBoundaries(DEFAULT_ROOT);
  if (!result.ok) {
    console.error(`[Gate P2] FAIL — ${result.violations.length} boundary violation(s):`);
    for (const v of result.violations) {
      console.error(`  - [${v.pluginId}] ${v.file} -> "${v.specifier}": ${v.reason}`);
    }
    process.exit(1);
  }
  console.log(
    `[Gate P2] PASS — plugins=${result.pluginCount}, files=${result.scannedFiles}, imports=${result.scannedImports}, violations=0`
  );
}
