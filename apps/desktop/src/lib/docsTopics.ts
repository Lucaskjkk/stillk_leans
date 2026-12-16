import type { DocEntity } from "./types";

export type DocTopicId =
  | "routes"
  | "components"
  | "modules"
  | "types"
  | "functions"
  | "methods"
  | "variables"
  | "other";

export type DocTopic = {
  id: DocTopicId;
  title: string;
  blurb: string;
  docs: DocEntity[];
};

const TOPIC_META: { id: DocTopicId; title: string; blurb: string }[] = [
  {
    id: "routes",
    title: "Rotas e páginas",
    blurb: "Entradas do app e handlers HTTP",
  },
  {
    id: "components",
    title: "Componentes",
    blurb: "Interface e composição visual",
  },
  {
    id: "modules",
    title: "Módulos",
    blurb: "Arquivos e fronteiras do código",
  },
  {
    id: "types",
    title: "Classes e modelos",
    blurb: "Tipos, classes e modelos de dados",
  },
  {
    id: "functions",
    title: "Funções",
    blurb: "Comportamento no nível do módulo",
  },
  {
    id: "methods",
    title: "Métodos",
    blurb: "Comportamento dentro de uma classe",
  },
  {
    id: "variables",
    title: "Variáveis",
    blurb: "Constantes e estado de módulo",
  },
  {
    id: "other",
    title: "Outros",
    blurb: "Símbolos que ficaram fora dos tópicos acima",
  },
];

function payloadOf(doc: DocEntity): Record<string, unknown> {
  const body = doc.body_json;
  if (!body || typeof body !== "object") return {};
  const payload = body.payload;
  if (!payload || typeof payload !== "object") return {};
  return payload as Record<string, unknown>;
}

function kindOf(doc: DocEntity): string {
  const kind = doc.body_json?.kind;
  return typeof kind === "string" ? kind : "";
}

export function topicIdFor(doc: DocEntity): DocTopicId {
  const kind = kindOf(doc);
  const payload = payloadOf(doc);
  const nextKind = payload.next_kind;
  if (typeof nextKind === "string" && nextKind.length > 0) return "routes";
  if (payload.is_next_data === true) return "routes";
  if (payload.is_react_component === true) return "components";
  if (kind === "module") return "modules";
  if (kind === "class" || kind === "django_model") return "types";
  if (kind === "function") return "functions";
  if (kind === "method") return "methods";
  if (kind === "variable") return "variables";
  return "other";
}

export function kindLabel(kind: string): string {
  switch (kind) {
    case "module":
      return "módulo";
    case "class":
      return "classe";
    case "django_model":
      return "modelo";
    case "function":
      return "função";
    case "method":
      return "método";
    case "variable":
      return "variável";
    default:
      return kind || "doc";
  }
}

function matches(doc: DocEntity, query: string): boolean {
  if (!query) return true;
  const hay = [doc.title, doc.summary, doc.responsibility, kindOf(doc)]
    .filter(Boolean)
    .join(" ")
    .toLowerCase();
  return hay.includes(query);
}

export function groupDocs(docs: DocEntity[], query = ""): DocTopic[] {
  const q = query.trim().toLowerCase();
  const buckets = new Map<DocTopicId, DocEntity[]>();
  for (const doc of docs) {
    if (!matches(doc, q)) continue;
    const id = topicIdFor(doc);
    const list = buckets.get(id) ?? [];
    list.push(doc);
    buckets.set(id, list);
  }
  return TOPIC_META.filter((topic) => (buckets.get(topic.id)?.length ?? 0) > 0).map(
    (topic) => ({
      ...topic,
      docs: (buckets.get(topic.id) ?? []).slice().sort((a, b) =>
        a.title.localeCompare(b.title),
      ),
    }),
  );
}
