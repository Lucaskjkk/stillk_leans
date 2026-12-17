import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Project, RemoteRepo, Workspace } from "./lib/types";

const workspaces: Workspace[] = [
  { id: "ws-a", name: "Workspace Alpha", created_at: "1", members: [] },
  { id: "ws-b", name: "Workspace Beta", created_at: "2", members: [] },
];

const projects: Project[] = [
  {
    id: "p-a",
    workspace_id: "ws-a",
    name: "Projeto Alpha",
    root_path: "/tmp/alpha",
    created_at: "1",
    last_analyzed_at: "1",
    settings_json: "{}",
  },
  {
    id: "p-b",
    workspace_id: "ws-b",
    name: "Projeto Beta",
    root_path: "/tmp/beta",
    created_at: "1",
    last_analyzed_at: "1",
    settings_json: "{}",
  },
];

const remotes: Record<string, RemoteRepo[]> = {
  "ws-a": [
    {
      id: "github:acme/alpha",
      provider: "github",
      url: "https://github.com/acme/alpha",
      owner: "acme",
      name: "repo-alpha",
    },
  ],
  "ws-b": [
    {
      id: "github:acme/beta",
      provider: "github",
      url: "https://github.com/acme/beta",
      owner: "acme",
      name: "repo-beta",
    },
  ],
};

let activeId = "ws-a";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string, args?: Record<string, unknown>) => {
    if (cmd === "get_bootstrap_state") {
      const workspace = workspaces.find((item) => item.id === activeId) ?? null;
      return {
        auth: null,
        pendingRepos: remotes[activeId] ?? [],
        profile: { id: "me", display_name: "Lucas", email: null },
        workspace,
        workspaces,
        projects,
        onboarding: "ready",
      };
    }
    if (cmd === "get_auth_session") return null;
    if (cmd === "list_pending_repos") return remotes[activeId] ?? [];
    if (cmd === "list_workspaces") return workspaces;
    if (cmd === "set_active_workspace") {
      activeId = String(args?.workspaceId);
      return workspaces.find((item) => item.id === activeId);
    }
    if (cmd === "list_projects") return projects;
    if (cmd === "get_latest_analysis") {
      return {
        run_id: "run",
        entities: [],
        edges: [],
        documents: [],
        graph: { nodes: [], edges: [] },
      };
    }
    if (cmd === "list_impact_reports") return [];
    return null;
  }),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn(),
}));

import App from "./App";

describe("workspace project scope", () => {
  beforeEach(() => {
    activeId = "ws-a";
    localStorage.clear();
  });

  it("drops the selected project when the workspace changes", async () => {
    render(<App />);

    expect(await screen.findByText("Projeto Alpha")).toBeTruthy();
    expect(screen.queryByText("Projeto Beta")).toBeNull();
    expect(screen.getAllByText("repo-alpha").length).toBeGreaterThan(0);
    expect(screen.queryByText("repo-beta")).toBeNull();

    fireEvent.click(screen.getAllByRole("button", { name: /Projeto Alpha/i })[0]);
    expect(await screen.findByRole("heading", { name: "Projeto Alpha" })).toBeTruthy();

    fireEvent.click(screen.getByTitle("Trocar ou adicionar workspace"));
    fireEvent.click(screen.getByRole("menuitemradio", { name: /Workspace Beta/i }));

    await waitFor(() => {
      expect(screen.queryByText("Projeto Alpha")).toBeNull();
      expect(screen.queryByText("repo-alpha")).toBeNull();
    });
    expect(screen.getAllByText("Projeto Beta").length).toBeGreaterThan(0);
    expect(screen.getAllByText("repo-beta").length).toBeGreaterThan(0);
    expect(screen.queryByRole("heading", { name: "Projeto Alpha" })).toBeNull();
  });
});
