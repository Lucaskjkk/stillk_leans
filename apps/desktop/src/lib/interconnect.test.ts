import { describe, expect, it } from "vitest";
import { summarizeInterconnect } from "./interconnect";
import type { AnalysisResult } from "./types";

const sample: AnalysisResult = {
  run_id: "run-1",
  entities: [
    {
      id: "m1",
      kind: "module",
      name: "services",
      qualified_name: "sample_app.services",
      file_path: "services.py",
      line_start: 1,
      line_end: 10,
    },
    {
      id: "m2",
      kind: "module",
      name: "models",
      qualified_name: "sample_app.models",
      file_path: "models.py",
      line_start: 1,
      line_end: 20,
    },
    {
      id: "c1",
      kind: "django_model",
      name: "Product",
      qualified_name: "sample_app.models.Product",
      file_path: "models.py",
      line_start: 3,
      line_end: 12,
    },
  ],
  edges: [
    {
      id: "e1",
      from_id: "m1",
      to_id: "m2",
      edge_type: "imports",
    },
    {
      id: "e2",
      from_id: "m2",
      to_id: "c1",
      edge_type: "contains",
    },
  ],
  documents: [],
  graph: {
    nodes: [
      { id: "m1", kind: "module", label: "services" },
      { id: "m2", kind: "module", label: "models" },
      { id: "c1", kind: "django_model", label: "Product" },
    ],
    edges: [
      { id: "e1", from_id: "m1", to_id: "m2", edge_type: "imports" },
      { id: "e2", from_id: "m2", to_id: "c1", edge_type: "contains" },
    ],
  },
  stats: {
    entity_count: 3,
    edge_count: 2,
    document_count: 0,
    file_count: 2,
  },
};

describe("summarizeInterconnect", () => {
  it("returns null without analysis", () => {
    expect(summarizeInterconnect(null)).toBeNull();
  });

  it("summarizes kinds, hubs and non-contains links", () => {
    const summary = summarizeInterconnect(sample);
    expect(summary?.kindCounts[0]).toEqual({ kind: "module", count: 2 });
    expect(summary?.importCount).toBe(1);
    expect(summary?.containsCount).toBe(1);
    expect(summary?.links[0]).toMatchObject({
      from: "services",
      to: "models",
      edgeType: "imports",
    });
    expect(summary?.hubs[0]?.degree).toBeGreaterThan(0);
  });
});
