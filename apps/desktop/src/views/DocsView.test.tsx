import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AiSystemDoc, AnalysisResult, DocEntity } from "../lib/types";
import { DocsView } from "./DocsView";

function doc(
  title: string,
  kind: string,
  payload: Record<string, unknown> = {},
  language = "typescript",
): DocEntity {
  return {
    entity_id: title,
    title,
    summary: `resumo de ${title}`,
    responsibility: `papel de ${title}`,
    evidence: [{ path: "app/page.tsx", line_start: 1, line_end: 4 }],
    body_json: { kind, payload, language },
  };
}

const analysis = {
  languages: { languages: ["typescript", "python", "go"] },
  documents: [
    doc("lib.formatPrice", "function"),
    doc("app.page.HomePage", "function", { is_react_component: true }),
    doc("app.page", "module", { next_kind: "next_app_page" }),
    doc("pkg.main", "function", {}, "go"),
  ],
} as AnalysisResult;

const getAiSystemDocs = vi.fn(async (_projectId: string): Promise<AiSystemDoc | null> => null);
const generateAiSystemDocs = vi.fn(
  async (_projectId: string, _connection: unknown): Promise<AiSystemDoc> => ({
    title: "Sistema de exemplo",
    overview: "Visão gerada pela IA",
    sections: [
      {
        id: "arquitetura",
        title: "Arquitetura",
        summary: "Camadas principais",
        bullets: ["Desktop", "Engine"],
        related: ["app.page"],
      },
    ],
    provider: "gemini",
    model: "gemini-3.8-flash",
    generatedAt: "now",
    runId: "run-1",
    docCount: 4,
  }),
);

vi.mock("../lib/api", () => ({
  getAiSystemDocs: (projectId: string) => getAiSystemDocs(projectId),
  generateAiSystemDocs: (projectId: string, connection: unknown) =>
    generateAiSystemDocs(projectId, connection),
}));

describe("DocsView", () => {
  afterEach(() => {
    cleanup();
    getAiSystemDocs.mockClear();
    generateAiSystemDocs.mockClear();
  });

  it("lists languages first and opens docs only inside one", () => {
    render(<DocsView analysis={analysis} projectId="proj" />);

    expect(screen.getByText("TypeScript")).toBeTruthy();
    expect(screen.getByText("Python")).toBeTruthy();
    expect(screen.getByText("Go")).toBeTruthy();
    expect(screen.queryByText("Rotas e páginas")).toBeNull();
    expect(screen.queryByText("HomePage")).toBeNull();
    expect(screen.getByText(/Escolha uma linguagem/)).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /TypeScript/i }));
    expect(screen.getByText("Rotas e páginas")).toBeTruthy();
    expect(screen.queryByText("HomePage")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: /Componentes/i }));
    expect(screen.getByText("HomePage")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /HomePage/i }));
    expect(screen.getByText("resumo de app.page.HomePage")).toBeTruthy();
    expect(screen.getByText("app/page.tsx")).toBeTruthy();
  });

  it("generates and shows system docs in the AI mode", async () => {
    render(<DocsView analysis={analysis} projectId="proj" />);

    fireEvent.click(screen.getByRole("tab", { name: /Sistema \(IA\)/i }));
    await waitFor(() => expect(getAiSystemDocs).toHaveBeenCalledWith("proj"));
    expect(screen.getByText(/Documentação do sistema com IA/i)).toBeTruthy();

    fireEvent.change(screen.getByLabelText("Chave de API da documentação IA"), {
      target: { value: "sk-session-secret" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Usar nesta sessão" }));
    fireEvent.click(screen.getByRole("button", { name: /Gerar documentação do sistema/i }));

    await waitFor(() => expect(generateAiSystemDocs).toHaveBeenCalled());
    expect(generateAiSystemDocs).toHaveBeenCalledWith("proj", {
      provider: "gemini",
      apiKey: "sk-session-secret",
      model: "gemini-3.8-flash",
      baseUrl: undefined,
    });
    expect(await screen.findByText("Visão gerada pela IA")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /Arquitetura/i }));
    expect(screen.getAllByText("Camadas principais").length).toBeGreaterThan(0);
    expect(screen.getByText("Desktop")).toBeTruthy();
    expect(screen.getByText("Docs relacionados")).toBeTruthy();
  });
});
