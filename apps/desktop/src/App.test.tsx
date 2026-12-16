import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";

const authStore: {
  session: null | {
    provider: string;
    displayName: string;
    email: string;
    avatarUrl: null;
    signedInAt: string;
  };
  repos: Array<{
    id: string;
    provider: string;
    url: string;
    owner: string;
    name: string;
  }>;
} = { session: null, repos: [] };

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string, args?: Record<string, unknown>) => {
    if (cmd === "get_bootstrap_state") {
      return {
        auth: authStore.session,
        pendingRepos: authStore.repos,
        profile: null,
        workspace: null,
        workspaces: [],
        projects: [],
        onboarding: authStore.session
          ? authStore.repos.length > 0
            ? "workspace"
            : "repo"
          : "welcome",
      };
    }
    if (cmd === "get_workspace") return null;
    if (cmd === "list_workspaces") return [];
    if (cmd === "get_profile") return null;
    if (cmd === "get_auth_session") return authStore.session;
    if (cmd === "save_auth_session") {
      authStore.session =
        (args?.session as typeof authStore.session) ?? authStore.session;
      return null;
    }
    if (cmd === "list_projects") return [];
    if (cmd === "list_pending_repos") return authStore.repos;
    if (cmd === "save_pending_repos") {
      authStore.repos = (args?.repos as typeof authStore.repos) ?? [];
      return null;
    }
    if (cmd === "create_local_auth_session") {
      const provider = String(args?.provider ?? "github");
      authStore.session = {
        provider,
        displayName: `Dev ${provider}`,
        email: `dev@${provider}.local`,
        avatarUrl: null,
        signedInAt: "1",
      };
      return authStore.session;
    }
    if (cmd === "detect_provider") {
      const url = String(args?.url ?? "").toLowerCase();
      if (url.includes("github.com") || url.startsWith("gh:")) return "github";
      if (url.includes("bitbucket")) return "bitbucket";
      if (url.includes("gitlab")) return "gitlab";
      return null;
    }
    if (cmd === "parse_remote_repo_cmd") {
      const url = String(args?.url ?? "");
      const match = url.match(
        /https?:\/\/(?:www\.)?(github\.com|bitbucket\.org|gitlab\.com)\/([^/]+)\/([^/.]+)/i,
      );
      if (!match) return null;
      const host = match[1].toLowerCase();
      const provider = host.includes("github")
        ? "github"
        : host.includes("bitbucket")
          ? "bitbucket"
          : "gitlab";
      return {
        id: `${provider}:${match[2]}/${match[3]}`,
        provider,
        url: `https://${match[1]}/${match[2]}/${match[3]}`,
        owner: match[2],
        name: match[3],
      };
    }
    if (cmd === "summarize_interconnect_cmd") return null;
    if (cmd === "engine_ping")
      return { message: "health", engine_version: "0.1.0" };
    return null;
  }),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn(),
}));

import App from "./App";

describe("App", () => {
  beforeEach(() => {
    authStore.session = null;
    authStore.repos = [];
    localStorage.clear();
  });

  it("shows welcome onboarding", async () => {
    render(<App />);
    expect(
      await screen.findByText(/Infraestrutura de conhecimento/i),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: /começar/i })).toBeTruthy();
  });

  it("walks login then repo connect before workspace", async () => {
    render(<App />);

    fireEvent.click(await screen.findByRole("button", { name: /começar/i }));

    expect(await screen.findByText(/Login com/i)).toBeTruthy();
    fireEvent.click(
      screen.getByRole("button", { name: /Continuar com GitHub/i }),
    );

    expect(await screen.findByText(/Redirecionando para/i)).toBeTruthy();
    expect(
      await screen.findByText(/Aponte o/i, {}, { timeout: 3000 }),
    ).toBeTruthy();

    const input = screen.getByLabelText(/URL do repositório/i);
    fireEvent.change(input, {
      target: { value: "https://github.com/stillk/lens" },
    });
    fireEvent.click(screen.getByRole("button", { name: /^Adicionar$/i }));

    expect(await screen.findByText(/Título do remoto/i)).toBeTruthy();
    expect(await screen.findByDisplayValue("lens")).toBeTruthy();
    fireEvent.click(
      screen.getByRole("button", { name: /Adicionar remoto/i }),
    );

    await waitFor(() => {
      expect(screen.getByText(/stillk\/lens/)).toBeTruthy();
    });

    fireEvent.click(screen.getByRole("button", { name: /Continuar/i }));
    expect(await screen.findByText(/Monte o espaço do/i)).toBeTruthy();
    expect(screen.getByDisplayValue(/Dev GitHub/i)).toBeTruthy();
  });
});
