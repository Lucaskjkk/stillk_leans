import { beforeEach, describe, expect, it, vi } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";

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
  beforeEach(() => {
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
    expect(await screen.findByText(/Aponte o/i, {}, { timeout: 3000 })).toBeTruthy();

    const input = screen.getByLabelText(/URL do repositório/i);
    fireEvent.change(input, {
      target: { value: "https://github.com/stillk/lens" },
    });
    fireEvent.click(screen.getByRole("button", { name: /Adicionar/i }));

    await waitFor(() => {
      expect(screen.getByText("stillk/lens")).toBeTruthy();
    });

    fireEvent.click(screen.getByRole("button", { name: /Continuar/i }));
    expect(await screen.findByText(/Monte o espaço do/i)).toBeTruthy();
    expect(screen.getByDisplayValue(/Dev GitHub/i)).toBeTruthy();
  });
});
