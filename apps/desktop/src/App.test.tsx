import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string) => {
    if (cmd === "get_workspace") return null;
    if (cmd === "get_profile") return null;
    if (cmd === "list_projects") return [];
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
  it("shows welcome onboarding", async () => {
    render(<App />);
    expect(await screen.findByText(/Infraestrutura de conhecimento/i)).toBeTruthy();
    expect(screen.getByRole("button", { name: /começar/i })).toBeTruthy();
  });
});
