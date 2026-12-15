import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string) => {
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
  it("renders Stillk Lens shell", async () => {
    render(<App />);
    expect(await screen.findByText("Stillk Lens")).toBeTruthy();
    expect(screen.getByText(/Conectou o repositório/i)).toBeTruthy();
  });
});
