#!/usr/bin/env node
/**
 * Generate TypeScript interfaces from exported JSON Schema (foundation: lightweight emitter).
 * Prefer keeping this dependency-free for CI simplicity.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(__dirname, "..");
const schemaDir = path.join(root, "packages/shared-contracts/schemas");
const outDir = path.join(root, "apps/desktop/src/contracts");
const outFile = path.join(outDir, "generated.ts");

function mapType(schema, rootSchemas) {
  if (!schema || typeof schema !== "object") return "unknown";
  if (schema.$ref) {
    const name = schema.$ref.split("/").pop();
    return name || "unknown";
  }
  if (Array.isArray(schema.anyOf) || Array.isArray(schema.oneOf)) {
    const variants = (schema.anyOf || schema.oneOf).map((s) => mapType(s, rootSchemas));
    return [...new Set(variants)].join(" | ");
  }
  if (schema.enum) {
    return schema.enum.map((v) => JSON.stringify(v)).join(" | ");
  }
  if (schema.const !== undefined) {
    return JSON.stringify(schema.const);
  }
  switch (schema.type) {
    case "string":
      return "string";
    case "integer":
    case "number":
      return "number";
    case "boolean":
      return "boolean";
    case "null":
      return "null";
    case "array":
      return `Array<${mapType(schema.items || {}, rootSchemas)}>`;
    case "object": {
      if (schema.additionalProperties && !schema.properties) {
        const v = mapType(schema.additionalProperties, rootSchemas);
        return `Record<string, ${v === true || v === "unknown" ? "unknown" : v}>`;
      }
      return "Record<string, unknown>";
    }
    default:
      if (schema.properties) return "Record<string, unknown>";
      return "unknown";
  }
}

function emitInterface(name, schema, defs) {
  const props = schema.properties || {};
  const required = new Set(schema.required || []);
  const lines = [`export interface ${name} {`];
  for (const [key, propSchema] of Object.entries(props)) {
    const optional = required.has(key) ? "" : "?";
    const tsType = mapType(propSchema, defs);
    const desc = propSchema.description ? `  /** ${propSchema.description} */\n` : "";
    lines.push(`${desc}  ${key}${optional}: ${tsType};`);
  }
  lines.push("}");
  return lines.join("\n");
}

function main() {
  if (!fs.existsSync(schemaDir)) {
    console.error(`Schemas not found at ${schemaDir}. Run generate-schemas.py first.`);
    process.exit(1);
  }

  const indexPath = path.join(schemaDir, "index.json");
  const index = JSON.parse(fs.readFileSync(indexPath, "utf8"));
  const chunks = [
    "/* eslint-disable */",
    "/** AUTO-GENERATED from packages/shared-contracts/schemas — do not edit. */",
    "export type Provenance = \"fact\" | \"inferred\" | \"ai\";",
    "export type SyncArtifactKind = \"metadata\" | \"graph\" | \"docs\" | \"impact\" | \"source_code\";",
    "",
  ];

  for (const [name, file] of Object.entries(index)) {
    const schema = JSON.parse(fs.readFileSync(path.join(schemaDir, file), "utf8"));
    // Flatten $defs referenced inline names for simple cases
    if (schema.type === "object" || schema.properties) {
      chunks.push(emitInterface(name, schema, schema.$defs || {}));
      chunks.push("");
    } else if (schema.enum) {
      chunks.push(`export type ${name} = ${schema.enum.map((v) => JSON.stringify(v)).join(" | ")};`);
      chunks.push("");
    } else {
      chunks.push(`export type ${name} = ${mapType(schema, schema.$defs || {})};`);
      chunks.push("");
    }
  }

  fs.mkdirSync(outDir, { recursive: true });
  fs.writeFileSync(outFile, chunks.join("\n") + "\n", "utf8");
  console.log(`Wrote ${outFile}`);
}

main();
