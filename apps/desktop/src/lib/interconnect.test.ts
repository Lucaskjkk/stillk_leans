import { beforeEach, describe, expect, it, vi } from "vitest";

const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invoke(...args),
}));

import { summarizeInterconnect } from "./interconnect";
import type { AnalysisResult } from "./types";

const sample: AnalysisResult = {
  run_id: "run-1",
  entities: [],
  edges: [],
  documents: [],
  graph: { nodes: [], edges: [] },
  stats: {
    entity_count: 0,
    edge_count: 0,
    document_count: 0,
    file_count: 0,
  },
};

describe("summarizeInterconnect via Rust", () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it("returns null without analysis", async () => {
    invoke.mockResolvedValueOnce(null);
    expect(await summarizeInterconnect(null)).toBeNull();
    expect(invoke).toHaveBeenCalledWith("summarize_interconnect_cmd", {
      analysis: null,
    });
  });

  it("forwards analysis payload to Rust", async () => {
    invoke.mockResolvedValueOnce({
      kindCounts: [{ kind: "module", count: 2 }],
      links: [{ id: "e1", from: "services", to: "models", edgeType: "imports" }],
      hubs: [{ id: "m1", label: "services", kind: "module", degree: 1 }],
      importCount: 1,
      containsCount: 1,
      otherEdgeCount: 0,
    });
    const summary = await summarizeInterconnect(sample);
    expect(invoke).toHaveBeenCalledWith("summarize_interconnect_cmd", {
      analysis: sample,
    });
    expect(summary?.kindCounts[0]).toEqual({ kind: "module", count: 2 });
    expect(summary?.importCount).toBe(1);
  });
});
