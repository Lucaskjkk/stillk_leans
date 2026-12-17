import { describe, expect, it } from "vitest";
import { buildArchitectureMap, languagesInMap, sceneFor } from "./architectureMap";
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

  it("lists a tab for each language and hides the others", () => {
    const mixed = buildArchitectureMap({
      ...analysis,
      entities: [
        ...analysis.entities,
        {
          id: "py",
          kind: "module",
          name: "billing",
          qualified_name: "billing",
          file_path: "billing.py",
          line_start: 1,
          line_end: 4,
          language: "python",
        },
      ],
      languages: { languages: ["typescript", "python", "go"] },
    });
    expect(languagesInMap(mixed, ["typescript", "python", "go"]).map((item) => item.id)).toEqual([
      "typescript",
      "python",
      "go",
    ]);
    const python = sceneFor(mixed, { language: "python" });
    expect(python.nodes.map((node) => node.title)).toEqual(["billing.py"]);
    const typescript = sceneFor(mixed, { language: "typescript" });
    expect(typescript.nodes.some((node) => node.title === "billing.py")).toBe(false);
    expect(typescript.nodes.some((node) => node.title === "prices.ts")).toBe(true);
  });

  it("keeps the other end of a package link on the map", () => {
    const go = buildArchitectureMap({
      ...analysis,
      entities: [
        {
          id: "a",
          kind: "module",
          name: "a",
          qualified_name: "demo",
          file_path: "a.go",
          line_start: 1,
          line_end: 2,
          language: "go",
        },
        {
          id: "b",
          kind: "module",
          name: "b",
          qualified_name: "demo",
          file_path: "b.go",
          line_start: 1,
          line_end: 2,
          language: "go",
        },
        {
          id: "c",
          kind: "module",
          name: "c",
          qualified_name: "other",
          file_path: "c.go",
          line_start: 1,
          line_end: 2,
          language: "go",
        },
      ],
      edges: [
        {
          id: "pkg",
          from_id: "a",
          to_id: "b",
          edge_type: "imports",
          payload: { relation: "package", external: false },
        },
      ],
    });
    const scene = sceneFor(go, { limit: 1, language: "go" });
    expect(scene.nodes.map((node) => node.title).sort()).toEqual(["a.go", "b.go"]);
    expect(scene.edges.map((edge) => edge.label)).toEqual(["pacote"]);
  });

  it("shows who a function reaches when it is opened", () => {
    const scene = sceneFor(map, { focusSymbol: "discount" });
    expect(scene.note?.sentence).toContain("ProductCard");
    expect(scene.note?.sentence).toContain("Alterar");
    expect(scene.edges.some((edge) => edge.label === "usa")).toBe(true);
  });
});
