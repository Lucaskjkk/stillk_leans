import { describe, expect, it } from "vitest";
import { buildArchitectureMap, sceneFor } from "./architectureMap";
import type { AnalysisResult } from "./types";

const analysis = {
  entities: [
    {
      id: "prices",
      kind: "module",
      name: "prices",
      qualified_name: "lib.prices",
      file_path: "lib/prices.ts",
      line_start: 1,
      line_end: 20,
      language: "typescript",
    },
    {
      id: "discount",
      kind: "function",
      name: "applyDiscount",
      qualified_name: "lib.prices.applyDiscount",
      file_path: "lib/prices.ts",
      line_start: 4,
      line_end: 9,
      language: "typescript",
    },
    {
      id: "card-mod",
      kind: "module",
      name: "ProductCard",
      qualified_name: "components.ProductCard",
      file_path: "components/ProductCard.tsx",
      line_start: 1,
      line_end: 30,
      language: "typescript",
    },
    {
      id: "card",
      kind: "function",
      name: "ProductCard",
      qualified_name: "components.ProductCard.ProductCard",
      file_path: "components/ProductCard.tsx",
      line_start: 8,
      line_end: 20,
      language: "typescript",
    },
    {
      id: "box",
      kind: "class",
      name: "PriceBox",
      qualified_name: "lib.prices.PriceBox",
      file_path: "lib/prices.ts",
      line_start: 12,
      line_end: 18,
      language: "typescript",
    },
    {
      id: "render",
      kind: "method",
      name: "render",
      qualified_name: "lib.prices.PriceBox.render",
      file_path: "lib/prices.ts",
      line_start: 14,
      line_end: 17,
      language: "typescript",
    },
  ],
  edges: [
    {
      id: "imp",
      from_id: "card-mod",
      to_id: "prices",
      edge_type: "imports",
    },
    {
      id: "has-fn",
      from_id: "prices",
      to_id: "discount",
      edge_type: "contains",
    },
    {
      id: "has-class",
      from_id: "prices",
      to_id: "box",
      edge_type: "contains",
    },
    {
      id: "has-method",
      from_id: "box",
      to_id: "render",
      edge_type: "contains",
    },
  ],
  name_uses: [
    {
      id: "use",
      from_id: "card",
      to_id: "name:applyDiscount",
      edge_type: "uses_name",
      payload: { name: "applyDiscount" },
    },
  ],
  documents: [],
  graph: { nodes: [], edges: [] },
  stats: { entity_count: 6, edge_count: 4, document_count: 0, file_count: 2 },
  run_id: "run",
} as AnalysisResult;

describe("architecture map", () => {
  const map = buildArchitectureMap(analysis);

  it("connects file names when one imports the other", () => {
    const scene = sceneFor(map, {});
    const titles = scene.nodes.map((node) => node.title);
    expect(titles).toContain("prices.ts");
    expect(titles).toContain("ProductCard.tsx");
    expect(scene.edges.some((edge) => edge.label === "importa")).toBe(true);
  });

  it("opens the functions and methods inside a file", () => {
    const scene = sceneFor(map, { focusFile: "lib/prices.ts" });
    const titles = scene.nodes.map((node) => node.title);
    expect(titles).toContain("applyDiscount");
    expect(titles).toContain("PriceBox");
    expect(titles).toContain("render");
    expect(scene.edges.some((edge) => edge.label === "contém" && edge.target === "symbol:render")).toBe(
      true,
    );
    expect(scene.note?.sentence).toContain("prices.ts");
  });

  it("shows who a function reaches when it is opened", () => {
    const scene = sceneFor(map, { focusSymbol: "discount" });
    expect(scene.note?.sentence).toContain("ProductCard");
    expect(scene.note?.sentence).toContain("Alterar");
    expect(scene.edges.some((edge) => edge.label === "usa")).toBe(true);
  });
});
