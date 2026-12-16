import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { AnalysisResult, DocEntity } from "../lib/types";
import { DocsView } from "./DocsView";

function doc(
  title: string,
  kind: string,
  payload: Record<string, unknown> = {},
): DocEntity {
  return {
    entity_id: title,
    title,
    summary: `resumo de ${title}`,
    responsibility: `papel de ${title}`,
    evidence: [{ path: "app/page.tsx", line_start: 1, line_end: 4 }],
    body_json: { kind, payload, language: "typescript" },
  };
}

const analysis = {
  documents: [
    doc("lib.formatPrice", "function"),
    doc("app.page.HomePage", "function", { is_react_component: true }),
    doc("app.page", "module", { next_kind: "next_app_page" }),
  ],
} as AnalysisResult;

describe("DocsView", () => {
  it("keeps documents closed until a topic is opened", () => {
    render(<DocsView analysis={analysis} />);

    expect(screen.getByText("Rotas e páginas")).toBeTruthy();
    expect(screen.getByText("Componentes")).toBeTruthy();
    expect(screen.getByText("Funções")).toBeTruthy();
    expect(screen.queryByText("HomePage")).toBeNull();
    expect(screen.getByText(/Escolha um tópico/)).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /Componentes/i }));
    expect(screen.getByText("HomePage")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /HomePage/i }));
    expect(screen.getByText("resumo de app.page.HomePage")).toBeTruthy();
    expect(screen.getByText("app/page.tsx")).toBeTruthy();
  });
});
