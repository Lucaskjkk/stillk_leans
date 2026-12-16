import { describe, expect, it } from "vitest";
import { isRemoteProject, localProjects, projectForRemote } from "./remoteProject";
import type { Project, RemoteRepo } from "./types";

const repo: RemoteRepo = {
  id: "github:acme/widget",
  provider: "github",
  url: "https://github.com/acme/widget",
  owner: "acme",
  name: "widget",
  title: "Widget",
};

function project(partial: Partial<Project>): Project {
  return {
    id: "p1",
    name: "Widget",
    root_path: "https://github.com/acme/widget",
    created_at: "1",
    last_analyzed_at: null,
    settings_json: JSON.stringify({
      source: "remote",
      remote_id: repo.id,
      remote_url: repo.url,
    }),
    ...partial,
  };
}

describe("remote projects", () => {
  it("treats a GitHub URL as a project without a local folder", () => {
    expect(isRemoteProject(project({}))).toBe(true);
    expect(
      isRemoteProject(
        project({
          root_path: "/tmp/widget",
          settings_json: "{}",
        }),
      ),
    ).toBe(false);
  });

  it("keeps remote repos out of collections", () => {
    const local = project({
      id: "local",
      root_path: "/tmp/other",
      settings_json: "{}",
    });
    const remote = project({});
    expect(localProjects([local, remote]).map((item) => item.id)).toEqual([
      "local",
    ]);
  });

  it("matches a connected repo to its project", () => {
    const local = project({
      id: "local",
      root_path: "/tmp/other",
      settings_json: "{}",
    });
    const remote = project({});
    expect(projectForRemote([local, remote], repo)?.id).toBe("p1");
  });
});
