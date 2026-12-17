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

export type DocLanguage = {
  id: string;
  title: string;
  docCount: number;
  topics: DocTopic[];
};

const LANGUAGE_ORDER = [
  "typescript",
  "javascript",
  "python",
  "go",
  "rust",
  "sql",
];

const LANGUAGE_LABELS: Record<string, string> = {
  typescript: "TypeScript",
  javascript: "JavaScript",
  python: "Python",
  go: "Go",
  rust: "Rust",
  sql: "SQL",
  other: "Sem linguagem",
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

export function languageOf(doc: DocEntity): string {
  const raw = doc.body_json?.language;
  if (typeof raw === "string" && raw.trim()) {
    return raw.trim().toLowerCase();
  }
  const path = doc.evidence?.[0]?.path?.toLowerCase() ?? "";
  if (path.endsWith(".tsx") || path.endsWith(".ts") || path.endsWith(".mts") || path.endsWith(".cts")) {
    return "typescript";
  }
  if (path.endsWith(".jsx") || path.endsWith(".js") || path.endsWith(".mjs") || path.endsWith(".cjs")) {
    return "javascript";
  }
  if (path.endsWith(".py")) return "python";
  if (path.endsWith(".go")) return "go";
  if (path.endsWith(".rs")) return "rust";
  if (path.endsWith(".sql")) return "sql";
  return "other";
}

export function languageLabel(id: string): string {
  return LANGUAGE_LABELS[id] ?? id;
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
    case "struct":
      return "estrutura";
    case "enum":
      return "enum";
    case "trait":
      return "trait";
    case "db_table":
      return "tabela";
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
  return topicsFor(docs, query);
}

function topicsFor(docs: DocEntity[], query = ""): DocTopic[] {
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

export function groupDocsByLanguage(
  docs: DocEntity[],
  detected: string[] = [],
  query = "",
): DocLanguage[] {
  const byLanguage = new Map<string, DocEntity[]>();
  for (const doc of docs) {
    const id = languageOf(doc);
    const list = byLanguage.get(id) ?? [];
    list.push(doc);
    byLanguage.set(id, list);
  }
  const ids = new Set<string>([
    ...detected.map((id) => id.trim().toLowerCase()).filter(Boolean),
    ...byLanguage.keys(),
  ]);
  const ordered = [...ids].sort((a, b) => {
    const rank = (id: string) => {
      const index = LANGUAGE_ORDER.indexOf(id);
      return index === -1 ? LANGUAGE_ORDER.length + 1 : index;
    };
    const byCount = (byLanguage.get(b)?.length ?? 0) - (byLanguage.get(a)?.length ?? 0);
    if (byCount !== 0) return byCount;
    return rank(a) - rank(b) || a.localeCompare(b);
  });
  return ordered.map((id) => {
    const languageDocs = byLanguage.get(id) ?? [];
    const topics = topicsFor(languageDocs, query);
    const docCount = topics.reduce((sum, topic) => sum + topic.docs.length, 0);
    return {
      id,
      title: languageLabel(id),
      docCount,
      topics,
    };
  });
}
