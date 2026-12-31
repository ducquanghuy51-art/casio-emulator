#!/usr/bin/env node
/**
 * validate-schemas.mjs
 * Zero-dependency Node.js ESM JSON Schema (Draft 2020-12 subset) & domain integrity validator
 * for casio-fx580vnx-kb (02-core-data/ and 05-golden-tests/).
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const KB_ROOT = path.resolve(__dirname, "..");

function readJson(relPath) {
  const full = path.join(KB_ROOT, relPath);
  return JSON.parse(fs.readFileSync(full, "utf8"));
}

function resolveRef(rootSchema, ref) {
  if (!ref.startsWith("#/")) {
    throw new Error(`Unsupported external $ref: ${ref}`);
  }
  const parts = ref.slice(2).split("/");
  let cur = rootSchema;
  for (const p of parts) {
    cur = cur?.[p];
    if (cur === undefined) throw new Error(`Unresolvable $ref: ${ref}`);
  }
  return cur;
}

function matchType(value, expectedType) {
  if (Array.isArray(expectedType)) {
    return expectedType.some((t) => matchType(value, t));
  }
  switch (expectedType) {
    case "null": return value === null;
    case "boolean": return typeof value === "boolean";
    case "string": return typeof value === "string";
    case "number": return typeof value === "number" && Number.isFinite(value);
    case "integer": return typeof value === "number" && Number.isInteger(value);
    case "array": return Array.isArray(value);
    case "object": return value !== null && typeof value === "object" && !Array.isArray(value);
    default: return true;
  }
}

function validateNode(value, schema, rootSchema, loc, errors) {
  if (!schema || typeof schema !== "object") return;

  if (schema.$ref) {
    const target = resolveRef(rootSchema, schema.$ref);
    validateNode(value, target, rootSchema, loc, errors);
    return;
  }

  if (schema.anyOf) {
    const ok = schema.anyOf.some((sub) => {
      const subErrs = [];
      validateNode(value, sub, rootSchema, loc, subErrs);
      return subErrs.length === 0;
    });
    if (!ok) {
      errors.push(`${loc}: value ${JSON.stringify(value)} did not match anyOf constraint`);
    }
    return;
  }

  if (schema.const !== undefined && value !== schema.const) {
    errors.push(`${loc}: expected const ${JSON.stringify(schema.const)}, got ${JSON.stringify(value)}`);
  }

  if (schema.enum && !schema.enum.includes(value)) {
    errors.push(`${loc}: value ${JSON.stringify(value)} not in enum [${schema.enum.join(", ")}]`);
  }

  if (schema.type && !matchType(value, schema.type)) {
    errors.push(`${loc}: expected type ${JSON.stringify(schema.type)}, got ${value === null ? "null" : Array.isArray(value) ? "array" : typeof value}`);
    return;
  }

  if (typeof value === "string") {
    if (schema.minLength !== undefined && value.length < schema.minLength) {
      errors.push(`${loc}: string length ${value.length} < minLength ${schema.minLength}`);
    }
    if (schema.pattern) {
      const re = new RegExp(schema.pattern);
      if (!re.test(value)) {
        errors.push(`${loc}: string "${value}" failed pattern /${schema.pattern}/`);
      }
    }
  }

  if (typeof value === "number") {
    if (schema.minimum !== undefined && value < schema.minimum) {
      errors.push(`${loc}: ${value} < minimum ${schema.minimum}`);
    }
    if (schema.maximum !== undefined && value > schema.maximum) {
      errors.push(`${loc}: ${value} > maximum ${schema.maximum}`);
    }
  }

  if (Array.isArray(value)) {
    if (schema.minItems !== undefined && value.length < schema.minItems) {
      errors.push(`${loc}: array length ${value.length} < minItems ${schema.minItems}`);
    }
    if (schema.maxItems !== undefined && value.length > schema.maxItems) {
      errors.push(`${loc}: array length ${value.length} > maxItems ${schema.maxItems}`);
    }
    if (schema.items) {
      value.forEach((item, idx) => validateNode(item, schema.items, rootSchema, `${loc}[${idx}]`, errors));
    }
  }

  if (value !== null && typeof value === "object" && !Array.isArray(value)) {
    if (schema.required) {
      for (const reqKey of schema.required) {
        if (!(reqKey in value)) {
          errors.push(`${loc}: missing required property "${reqKey}"`);
        }
      }
    }
    const props = schema.properties || {};
    for (const [k, v] of Object.entries(value)) {
      if (k in props) {
        validateNode(v, props[k], rootSchema, `${loc}.${k}`, errors);
      } else if (schema.additionalProperties === false) {
        errors.push(`${loc}: unexpected property "${k}"`);
      } else if (schema.additionalProperties && typeof schema.additionalProperties === "object") {
        validateNode(v, schema.additionalProperties, rootSchema, `${loc}.${k}`, errors);
      }
    }
  }
}

function main() {
  const errors = [];
  let filesChecked = 0;

  // 1. Schema-backed core data files
  const schemaPairs = [
    ["02-core-data/keymap.json", "01-schemas/keymap.schema.json"],
    ["02-core-data/modes-index.json", "01-schemas/mode-menu.schema.json"],
    ["02-core-data/setup-menu.json", "01-schemas/optn-setup.schema.json"],
    ["02-core-data/optn-menus.json", "01-schemas/optn-setup.schema.json"],
  ];

  for (const [dataRel, schemaRel] of schemaPairs) {
    const data = readJson(dataRel);
    const schema = readJson(schemaRel);
    validateNode(data, schema, schema, dataRel, errors);
    filesChecked++;
  }

  // 2. Domain checks on remaining core data JSONs
  const constUnits = readJson("02-core-data/constants-and-units.json");
  filesChecked++;
  if (constUnits.scientific_constants?.items?.length !== 47) {
    errors.push(`02-core-data/constants-and-units.json: expected 47 scientific constants, got ${constUnits.scientific_constants?.items?.length}`);
  }
  if (constUnits.metric_conversions?.items?.length !== 40) {
    errors.push(`02-core-data/constants-and-units.json: expected 40 metric conversions, got ${constUnits.metric_conversions?.items?.length}`);
  }
  // Physics self-consistency
  const constMap = new Map(constUnits.scientific_constants.items.map((c) => [c.symbol, Number(c.value)]));
  const cCalc = 1 / Math.sqrt(constMap.get("ε0") * constMap.get("μ0"));
  if (Math.abs(cCalc - constMap.get("c0")) / constMap.get("c0") > 1e-8) {
    errors.push(`constants-and-units.json: 1/sqrt(ε0*μ0) check failed`);
  }
  // Inverse pairs check on linear conversions
  const convs = constUnits.metric_conversions.items;
  for (let i = 0; i < convs.length; i += 2) {
    if (convs[i].kind === "linear" && convs[i + 1].kind === "linear") {
      if (Math.abs(convs[i].factor * convs[i + 1].factor - 1) > 1e-9) {
        errors.push(`constants-and-units.json: pair (${convs[i].code}, ${convs[i + 1].code}) not reciprocal`);
      }
    }
  }

  const errCodes = readJson("02-core-data/error-codes.json");
  filesChecked++;
  if (errCodes.errors?.length !== 10) {
    errors.push(`02-core-data/error-codes.json: expected 10 error codes, got ${errCodes.errors?.length}`);
  }

  const indicators = readJson("02-core-data/status-indicators.json");
  filesChecked++;
  if (!Array.isArray(indicators.indicators) || indicators.indicators.length < 15) {
    errors.push(`02-core-data/status-indicators.json: expected >= 15 status indicators`);
  }

  // Unique key_id check
  const keymap = readJson("02-core-data/keymap.json");
  const seenKeys = new Set();
  for (const k of keymap.keys) {
    if (seenKeys.has(k.key_id)) errors.push(`keymap.json: duplicate key_id "${k.key_id}"`);
    seenKeys.add(k.key_id);
  }

  // 3. Validate all golden test suites against test-case.schema.json
  const testSchema = readJson("01-schemas/test-case.schema.json");
  const goldenDir = path.join(KB_ROOT, "05-golden-tests");
  const goldenFiles = fs.readdirSync(goldenDir).filter((f) => f.endsWith(".json")).sort();
  const seenTestIds = new Set();
  let totalTests = 0;

  for (const file of goldenFiles) {
    const rel = `05-golden-tests/${file}`;
    const suite = readJson(rel);
    validateNode(suite, testSchema, testSchema, rel, errors);
    filesChecked++;
    for (const tc of suite.tests || []) {
      totalTests++;
      if (seenTestIds.has(tc.test_id)) {
        errors.push(`${rel}: duplicate test_id "${tc.test_id}"`);
      }
      seenTestIds.add(tc.test_id);
    }
  }

  console.log("=== [validate-schemas.mjs] Casio fx-580VN X SSOT Schema Validation ===");
  console.log(`JSON files validated : ${filesChecked}`);
  console.log(`Physical keys        : ${keymap.keys.length} / 50`);
  console.log(`Scientific constants : ${constUnits.scientific_constants.items.length} / 47`);
  console.log(`Metric conversions   : ${constUnits.metric_conversions.items.length} / 40`);
  console.log(`Golden test suites   : ${goldenFiles.length} (${totalTests} test cases)`);

  if (errors.length > 0) {
    console.error(`\nFAILED with ${errors.length} error(s):`);
    for (const e of errors) console.error(`  - ${e}`);
    process.exit(1);
  }
  console.log("\nPASSED: All schemas and core data integrity checks succeeded.");
}

main();
