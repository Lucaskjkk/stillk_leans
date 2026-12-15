import { describe, expect, it } from "vitest";
import { parseRemoteRepo, detectRepoProvider } from "./auth";

describe("auth repo parsing", () => {
  it("parses github https urls", () => {
    const repo = parseRemoteRepo("https://github.com/acme/widget.git");
    expect(repo).toEqual({
      id: "github:acme/widget",
      provider: "github",
      url: "https://github.com/acme/widget",
      owner: "acme",
      name: "widget",
    });
  });

  it("parses bitbucket and gitlab", () => {
    expect(detectRepoProvider("https://bitbucket.org/team/app")).toBe(
      "bitbucket",
    );
    expect(detectRepoProvider("https://gitlab.com/team/app")).toBe("gitlab");
    const bb = parseRemoteRepo("https://bitbucket.org/team/app");
    expect(bb?.owner).toBe("team");
    expect(bb?.provider).toBe("bitbucket");
  });

  it("rejects unknown hosts", () => {
    expect(parseRemoteRepo("https://example.com/acme/widget")).toBeNull();
  });
});
