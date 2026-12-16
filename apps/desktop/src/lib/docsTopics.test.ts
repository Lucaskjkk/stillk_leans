import { describe, expect, it } from "vitest";
import { groupDocs, topicIdFor } from "./docsTopics";
import type { DocEntity } from "./types";

function doc(
  title: string,
  kind: string,
  payload: Record<string, unknown> = {},
): DocEntity {
  return {
    entity_id: title,
    title,
    body_json: { kind, payload },
  };
}

describe("docs topics", () => {
  it("ranks routes and components ahead of plain functions", () => {
    const docs = [
      doc("lib.formatPrice", "function"),
      doc("app.page.HomePage", "function", { is_react_component: true }),
      doc("app.page", "module", { next_kind: "next_app_page" }),
      doc("lib.TAX_RATE", "variable"),
    ];
    const groups = groupDocs(docs);
    expect(groups.map((group) => group.id)).toEqual([
      "routes",
      "components",
      "functions",
      "variables",
    ]);
    expect(topicIdFor(docs[2])).toBe("routes");
  });

  it("filters inside a topic without inventing empty groups", () => {
    const docs = [
      doc("lib.formatPrice", "function"),
      doc("lib.applyDiscount", "function"),
      doc("models.Product", "class"),
    ];
    const groups = groupDocs(docs, "discount");
    expect(groups).toHaveLength(1);
    expect(groups[0]?.docs.map((item) => item.title)).toEqual([
      "lib.applyDiscount",
    ]);
  });
});
