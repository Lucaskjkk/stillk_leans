import { describe, expect, it } from "vitest";
import type { Project } from "./types";
import { projectInWorkspace, projectsInWorkspace } from "./workspaceScope";

function project(id: string, workspaceId: string | null): Project {
  return {
    id,
    workspace_id: workspaceId,
    name: id,
    root_path: `/tmp/${id}`,
    created_at: "1",
    last_analyzed_at: null,
    settings_json: "{}",
  };
}

describe("workspace scope", () => {
  it("keeps a selected project inside its workspace", () => {
    const alpha = project("alpha", "ws-a");
    const beta = project("beta", "ws-b");
    expect(projectsInWorkspace([alpha, beta], "ws-b").map((item) => item.id)).toEqual([
      "beta",
    ]);
    expect(projectInWorkspace(alpha, "ws-b")).toBeNull();
    expect(projectInWorkspace(beta, "ws-b")?.id).toBe("beta");
  });
});
