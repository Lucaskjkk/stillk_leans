import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import type { AnalysisResult, DocEntity } from "../lib/types";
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

describe("DocsView", () => {
  it("lists languages first and opens docs only inside one", () => {
    render(<DocsView analysis={analysis} />);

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
});
