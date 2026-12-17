import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import type { AnalysisResult } from "../lib/types";
import { DependencyGraph } from "./DependencyGraph";

class ResizeObserverMock {
  observe() {}
  unobserve() {}
  disconnect() {}
}

globalThis.ResizeObserver = ResizeObserverMock;

const analysis = {
  entities: [
    {
      id: "prices",
      kind: "module",
      name: "prices",
      qualified_name: "lib.prices",
      file_path: "lib/prices.ts",
      line_start: 1,
      line_end: 12,
      language: "typescript",
    },
    {
      id: "discount",
      kind: "function",
      name: "applyDiscount",
      qualified_name: "lib.prices.applyDiscount",
      file_path: "lib/prices.ts",
      line_start: 4,
      line_end: 9,
      language: "typescript",
    },
    {
      id: "page",
      kind: "module",
      name: "page",
      qualified_name: "app.page",
      file_path: "app/page.tsx",
      line_start: 1,
      line_end: 8,
      language: "typescript",
    },
  ],
  edges: [
    { id: "imp", from_id: "page", to_id: "prices", edge_type: "imports" },
    { id: "has", from_id: "prices", to_id: "discount", edge_type: "contains" },
  ],
  documents: [],
  graph: { nodes: [], edges: [] },
  stats: { entity_count: 3, edge_count: 2, document_count: 0, file_count: 2 },
  run_id: "run",
} as AnalysisResult;

describe("DependencyGraph", () => {
  afterEach(() => cleanup());

  it("opens the file and shows the function inside", () => {
    render(<DependencyGraph analysis={analysis} />);
    expect(screen.getByText("prices.ts")).toBeTruthy();
    expect(screen.getByText("page.tsx")).toBeTruthy();
    expect(screen.getByLabelText("Buscar arquivo")).toBeTruthy();
    expect(screen.queryByText(/Cada cartão é um arquivo/i)).toBeNull();

    fireEvent.click(screen.getByText("prices.ts"));

    expect(screen.getAllByText("applyDiscount").length).toBeGreaterThan(0);
    expect(screen.getByText(/Abra para ver o que existe dentro/i)).toBeTruthy();

    fireEvent.click(screen.getAllByText("applyDiscount")[0]);
    expect(screen.getByText(/Nenhum outro símbolo do projeto depende desse nome/i)).toBeTruthy();
  });

  it("switches the map to another language tab", () => {
    render(
      <DependencyGraph
        analysis={{
          ...analysis,
          languages: { languages: ["typescript", "python"] },
          entities: [
            ...analysis.entities,
            {
              id: "py",
              kind: "module",
              name: "billing",
              qualified_name: "billing",
              file_path: "billing.py",
              line_start: 1,
              line_end: 4,
              language: "python",
            },
          ],
        }}
      />,
    );

    expect(screen.getByRole("tab", { name: /TypeScript/i })).toBeTruthy();
    expect(screen.getByText("prices.ts")).toBeTruthy();
    expect(screen.queryByText("billing.py")).toBeNull();

    fireEvent.click(screen.getByRole("tab", { name: /Python/i }));

    expect(screen.getByText("billing.py")).toBeTruthy();
    expect(screen.queryByText("prices.ts")).toBeNull();
  });
});
