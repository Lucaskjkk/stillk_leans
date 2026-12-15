import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import App from "./App";

describe("App", () => {
  it("renders foundation shell", () => {
    render(<App />);
    expect(screen.getByText("Stillk Lens")).toBeTruthy();
    expect(screen.getByRole("button", { name: /ping engine/i })).toBeTruthy();
  });
});
