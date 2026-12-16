import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { AnalysisResult, Project } from "../lib/types";
import { ImpactView } from "./ImpactView";

const project = {
  id: "p",
  name: "App",
  root_path: "/tmp/app",
  created_at: "1",
  last_analyzed_at: "1",
  settings_json: "{}",
} as Project;

const analysis = {
  entities: [
    {
      id: "fn",
      kind: "function",
      name: "applyDiscount",
      qualified_name: "lib.prices.applyDiscount",
      file_path: "lib/prices.ts",
      line_start: 3,
      line_end: 5,
    },
  ],
} as AnalysisResult;

describe("ImpactView", () => {
  it("asks for a real symbol and explains the change", () => {
    const onRun = vi.fn();
    render(
      <ImpactView
        project={project}
        analysis={analysis}
        report={null}
        history={[]}
        busy={false}
        onRun={onRun}
      />,
    );

    expect(screen.getByText("O que essa mudança afeta")).toBeTruthy();
    expect(screen.getByText("Mudar o valor")).toBeTruthy();
    expect(screen.getByText("Renomear")).toBeTruthy();
    expect(screen.getByRole("button", { name: /Ver impacto/i })).toBeTruthy();
    expect(
      (screen.getByRole("button", { name: /Ver impacto/i }) as HTMLButtonElement)
        .disabled,
    ).toBe(true);

    fireEvent.click(screen.getByRole("option", { name: /applyDiscount/i }));
    fireEvent.click(screen.getByRole("radio", { name: /Renomear/i }));
    fireEvent.click(screen.getByRole("button", { name: /Ver impacto/i }));

    expect(onRun).toHaveBeenCalledWith("lib.prices.applyDiscount", "rename");
  });
});
