import { beforeEach, describe, expect, it, vi } from "vitest";

const invoke = vi.fn();

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => invoke(...args),
}));

import { detectRepoProvider, parseRemoteRepo } from "./auth";

describe("auth repo parsing via Rust commands", () => {
  beforeEach(() => {
    invoke.mockReset();
  });

  it("parses github https urls", async () => {
    invoke.mockResolvedValueOnce({
      id: "github:acme/widget",
      provider: "github",
      url: "https://github.com/acme/widget",
      owner: "acme",
      name: "widget",
    });
    const repo = await parseRemoteRepo("https://github.com/acme/widget.git");
    expect(invoke).toHaveBeenCalledWith("parse_remote_repo_cmd", {
      url: "https://github.com/acme/widget.git",
    });
    expect(repo).toEqual({
      id: "github:acme/widget",
      provider: "github",
      url: "https://github.com/acme/widget",
      owner: "acme",
      name: "widget",
    });
  });

  it("detects bitbucket and gitlab", async () => {
    invoke.mockResolvedValueOnce("bitbucket");
    expect(await detectRepoProvider("https://bitbucket.org/team/app")).toBe(
      "bitbucket",
    );
    invoke.mockResolvedValueOnce("gitlab");
    expect(await detectRepoProvider("https://gitlab.com/team/app")).toBe(
      "gitlab",
    );
  });

  it("rejects unknown hosts", async () => {
    invoke.mockResolvedValueOnce(null);
    expect(await parseRemoteRepo("https://example.com/acme/widget")).toBeNull();
  });
});
