import type { AnalysisResult, Entity } from "./types";

export type KindCount = {
  kind: string;
  count: number;
};

export type LinkPreview = {
  id: string;
  from: string;
  to: string;
  edgeType: string;
};

export type HubNode = {
  id: string;
  label: string;
  kind: string;
  degree: number;
};

export type InterconnectSummary = {
  kindCounts: KindCount[];
  links: LinkPreview[];
  hubs: HubNode[];
  importCount: number;
  containsCount: number;
  otherEdgeCount: number;
};

const KIND_LABELS: Record<string, string> = {
  module: "Módulos",
  external_module: "Externos",
  class: "Classes",
  django_model: "Models",
  function: "Funções",
  method: "Métodos",
  db_table: "Tabelas",
};

export function kindLabel(kind: string): string {
  return KIND_LABELS[kind] ?? kind;
}

function entityLabel(entity: Entity | undefined, fallback: string): string {
  if (!entity) return fallback;
  return entity.name || entity.qualified_name || fallback;
}

export function summarizeInterconnect(
  analysis: AnalysisResult | null | undefined,
): InterconnectSummary | null {
  if (!analysis) return null;

  const byId = new Map(analysis.entities.map((e) => [e.id, e]));
  const kindMap = new Map<string, number>();
  for (const e of analysis.entities) {
    kindMap.set(e.kind, (kindMap.get(e.kind) ?? 0) + 1);
  }
  const kindCounts = [...kindMap.entries()]
    .map(([kind, count]) => ({ kind, count }))
    .sort((a, b) => b.count - a.count);

  let importCount = 0;
  let containsCount = 0;
  let otherEdgeCount = 0;
  const degree = new Map<string, number>();

  for (const edge of analysis.edges) {
    if (edge.edge_type === "imports") importCount += 1;
    else if (edge.edge_type === "contains") containsCount += 1;
    else otherEdgeCount += 1;
    degree.set(edge.from_id, (degree.get(edge.from_id) ?? 0) + 1);
    degree.set(edge.to_id, (degree.get(edge.to_id) ?? 0) + 1);
  }

  const links: LinkPreview[] = analysis.edges
    .filter((e) => e.edge_type !== "contains")
    .slice(0, 12)
    .map((e) => ({
      id: e.id,
      from: entityLabel(byId.get(e.from_id), e.from_id),
      to: entityLabel(byId.get(e.to_id), e.to_id),
      edgeType: e.edge_type,
    }));

  const hubs: HubNode[] = [...degree.entries()]
    .sort((a, b) => b[1] - a[1])
    .slice(0, 8)
    .map(([id, deg]) => {
      const entity = byId.get(id);
      const graphNode = analysis.graph.nodes.find((n) => n.id === id);
      return {
        id,
        label: entityLabel(entity, graphNode?.label ?? id),
        kind: entity?.kind ?? graphNode?.kind ?? "node",
        degree: deg,
      };
    });

  return {
    kindCounts,
    links,
    hubs,
    importCount,
    containsCount,
    otherEdgeCount,
  };
}
