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

/** UI label only — summary is computed in Rust. */
export function kindLabel(kind: string): string {
  return KIND_LABELS[kind] ?? kind;
}

export { summarizeInterconnect } from "./api";
