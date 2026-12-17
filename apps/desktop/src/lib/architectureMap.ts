import { kindLabel, languageLabel } from "./docsTopics";
import type { AnalysisResult, Edge, Entity } from "./types";

const SYMBOL_KINDS = new Set([
  "class",
  "django_model",
  "function",
  "method",
  "variable",
  "db_table",
  "struct",
  "enum",
  "trait",
]);

export type MapFile = {
  id: string;
  path: string;
  name: string;
  folder: string;
  language: string;
};

export type MapSymbol = {
  id: string;
  name: string;
  kind: string;
  filePath: string;
  lineStart: number;
  lineEnd: number;
  parentId: string | null;
  qualifiedName: string;
};

export type MapLink = {
  from: string;
  to: string;
  label: string;
};

export type NameUse = {
  fromId: string;
  name: string;
};

export type ArchitectureMap = {
  files: MapFile[];
  symbols: MapSymbol[];
  fileLinks: MapLink[];
  uses: NameUse[];
};

export type SceneNode = {
  id: string;
  refKind: "file" | "symbol" | "name";
  refId: string;
  title: string;
  kicker: string;
  meta: string;
  tone: string;
  x: number;
  y: number;
};

export type SceneEdge = {
  id: string;
  source: string;
  target: string;
  label: string;
};

export type NoteItem = {
  id: string;
  label: string;
  kind: "file" | "symbol";
  relation: string;
};

export type ArchNote = {
  title: string;
  kicker: string;
  where: string;
  sentence: string;
  inside: NoteItem[];
  links: NoteItem[];
  dependents: NoteItem[];
};

export type Scene = {
  nodes: SceneNode[];
  edges: SceneEdge[];
  note: ArchNote | null;
  hiddenCount: number;
  totalFiles: number;
};

export function fileBasename(path: string): string {
  const parts = path.split(/[/\\]/).filter(Boolean);
  return parts[parts.length - 1] || path;
}

export function fileFolder(path: string): string {
  const parts = path.split(/[/\\]/).filter(Boolean);
  parts.pop();
  return parts.join("/") || ".";
}

function languageFromPath(path: string): string {
  const lower = path.toLowerCase();
  if (lower.endsWith(".tsx") || lower.endsWith(".ts") || lower.endsWith(".mts") || lower.endsWith(".cts")) {
    return "typescript";
  }
  if (lower.endsWith(".jsx") || lower.endsWith(".js") || lower.endsWith(".mjs") || lower.endsWith(".cjs")) {
    return "javascript";
  }
  if (lower.endsWith(".py")) return "python";
  if (lower.endsWith(".go")) return "go";
  if (lower.endsWith(".rs")) return "rust";
  if (lower.endsWith(".sql")) return "sql";
  return "other";
}

function toneFor(kind: string): string {
  if (kind === "class" || kind === "django_model" || kind === "struct" || kind === "enum" || kind === "trait") {
    return "class";
  }
  if (kind === "method") return "method";
  if (kind === "variable") return "variable";
  if (kind === "db_table") return "table";
  if (kind === "file") return "file";
  return "function";
}

function linkLabel(edge: Edge): string {
  const relation = edge.payload?.relation;
  if (relation === "package") return "pacote";
  if (relation === "table") return "usa";
  if (relation === "module") return "módulo";
  return "importa";
}

export function buildArchitectureMap(analysis: AnalysisResult | null | undefined): ArchitectureMap {
  const entities = analysis?.entities ?? [];
  const edges = analysis?.edges ?? [];
  const byId = new Map(entities.map((entity) => [entity.id, entity]));
  const files = new Map<string, MapFile>();

  const ensureFile = (path: string, language?: string) => {
    if (!path) return;
    const current = files.get(path);
    if (current) {
      if (current.language === "other" && language && language !== "other") {
        current.language = language;
      }
      return;
    }
    files.set(path, {
      id: path,
      path,
      name: fileBasename(path),
      folder: fileFolder(path),
      language: language && language !== "other" ? language : languageFromPath(path),
    });
  };

  for (const entity of entities) {
    if (entity.kind === "external_module" || !entity.file_path) continue;
    ensureFile(entity.file_path, entity.language);
  }

  const symbols: MapSymbol[] = entities
    .filter((entity) => SYMBOL_KINDS.has(entity.kind) && entity.file_path)
    .map((entity) => ({
      id: entity.id,
      name: entity.name || fileBasename(entity.qualified_name),
      kind: entity.kind,
      filePath: entity.file_path,
      lineStart: entity.line_start,
      lineEnd: entity.line_end,
      parentId: null,
      qualifiedName: entity.qualified_name,
    }));
  const symbolById = new Map(symbols.map((symbol) => [symbol.id, symbol]));

  for (const edge of edges) {
    if (edge.edge_type !== "contains") continue;
    const child = symbolById.get(edge.to_id);
    const parent = byId.get(edge.from_id);
    if (!child || !parent) continue;
    if (parent.kind === "class" || parent.kind === "django_model") {
      child.parentId = parent.id;
    }
  }

  const seenLinks = new Set<string>();
  const fileLinks: MapLink[] = [];
  for (const edge of edges) {
    if (edge.edge_type !== "imports") continue;
    const link = fileLink(byId, edge);
    if (!link) continue;
    const key = `${link.from}->${link.to}`;
    if (seenLinks.has(key)) continue;
    seenLinks.add(key);
    fileLinks.push({ ...link, label: linkLabel(edge) });
  }

  const uses: NameUse[] = [];
  const rawUses =
    analysis?.name_uses ??
    edges
      .filter((edge) => edge.edge_type === "uses_name")
      .map((edge) => ({
        from_id: edge.from_id,
        payload: edge.payload,
      }));
  for (const use of rawUses) {
    const rawName = use.payload && "name" in use.payload ? use.payload.name : undefined;
    const name = typeof rawName === "string" ? rawName.trim() : "";
    if (!name || !use.from_id) continue;
    uses.push({ fromId: use.from_id, name });
  }

  return {
    files: [...files.values()].sort((a, b) => a.path.localeCompare(b.path)),
    symbols,
    fileLinks,
    uses,
  };
}

function fileLink(byId: Map<string, Entity>, edge: Edge): Omit<MapLink, "label"> | null {
  const from = byId.get(edge.from_id);
  const to = byId.get(edge.to_id);
  if (!from?.file_path || !to?.file_path) return null;
  if (from.file_path === to.file_path) return null;
  if (to.kind === "external_module" || from.kind === "external_module") return null;
  return { from: from.file_path, to: to.file_path };
}

export function fileDegree(map: ArchitectureMap, fileId: string): number {
  return map.fileLinks.filter((link) => link.from === fileId || link.to === fileId).length;
}

function plural(count: number, one: string, many: string): string {
  return `${count} ${count === 1 ? one : many}`;
}

export function noteForFile(map: ArchitectureMap, fileId: string): ArchNote | null {
  const file = map.files.find((item) => item.id === fileId);
  if (!file) return null;
  const inside = map.symbols
    .filter((symbol) => symbol.filePath === fileId && !symbol.parentId)
    .sort((a, b) => a.lineStart - b.lineStart)
    .map((symbol) => ({
      id: symbol.id,
      label: symbol.name,
      kind: "symbol" as const,
      relation: "contém",
    }));
  const links = linkedFiles(map, fileId, "out");
  const dependents = linkedFiles(map, fileId, "in");
  const linked = links.length + dependents.length;
  const sentence =
    linked === 0
      ? `${file.name} não se liga a outro arquivo do projeto. O que ele contém está dentro.`
      : `${file.name} conversa com ${plural(linked, "arquivo", "arquivos")}. Abra para ver o que existe dentro e o que cada parte faz.`;
  return {
    title: file.name,
    kicker: languageLabel(file.language),
    where: file.path,
    sentence,
    inside,
    links,
    dependents,
  };
}

export function noteForSymbol(map: ArchitectureMap, symbolId: string): ArchNote | null {
  const symbol = map.symbols.find((item) => item.id === symbolId);
  if (!symbol) return null;
  const inside = map.symbols
    .filter((item) => item.parentId === symbol.id)
    .sort((a, b) => a.lineStart - b.lineStart)
    .map((item) => ({
      id: item.id,
      label: item.name,
      kind: "symbol" as const,
      relation: "contém",
    }));
  const uses = resolveUses(map, symbol).map((item) => ({
    id: item.id,
    label: item.name,
    kind: "symbol" as const,
    relation: "usa",
  }));
  const dependents = whoUses(map, symbol).map((item) => ({
    id: item.id,
    label: item.name,
    kind: "symbol" as const,
    relation: "usa este nome",
  }));
  const parts = [`${kindLabel(symbol.kind)} ${symbol.name}.`];
  if (inside.length) {
    parts.push(`Dentro: ${inside.map((item) => item.label).join(", ")}.`);
  }
  if (uses.length) {
    parts.push(`Usa ${uses.map((item) => item.label).join(", ")}.`);
  }
  if (dependents.length) {
    parts.push(
      `Alterar esse nome alcança ${plural(dependents.length, "ponto", "pontos")}: ${dependents
        .map((item) => item.label)
        .join(", ")}.`,
    );
  } else {
    parts.push("Nenhum outro símbolo do projeto depende desse nome.");
  }
  return {
    title: symbol.name,
    kicker: kindLabel(symbol.kind),
    where: `${symbol.filePath}:${symbol.lineStart}`,
    sentence: parts.join(" "),
    inside,
    links: uses,
    dependents,
  };
}

function inboundLabel(label: string): string {
  if (label === "pacote") return "mesmo pacote";
  if (label === "usa") return "usado por";
  if (label === "módulo") return "declarado por";
  return "importado por";
}

function linkedFiles(map: ArchitectureMap, fileId: string, direction: "out" | "in"): NoteItem[] {
  const seen = new Set<string>();
  const items: NoteItem[] = [];
  for (const link of map.fileLinks) {
    const other = direction === "out" ? (link.from === fileId ? link.to : null) : link.to === fileId ? link.from : null;
    if (!other || seen.has(other)) continue;
    seen.add(other);
    const file = map.files.find((item) => item.id === other);
    if (!file) continue;
    items.push({
      id: file.id,
      label: file.name,
      kind: "file",
      relation: direction === "out" ? link.label : inboundLabel(link.label),
    });
  }
  return items;
}

function resolveUses(map: ArchitectureMap, symbol: MapSymbol): MapSymbol[] {
  const names = map.uses.filter((use) => use.fromId === symbol.id).map((use) => use.name);
  const found: MapSymbol[] = [];
  const seen = new Set<string>();
  const imported = new Set(
    map.fileLinks.filter((link) => link.from === symbol.filePath).map((link) => link.to),
  );
  for (const name of names) {
    const match =
      map.symbols.find(
        (item) => item.id !== symbol.id && item.filePath === symbol.filePath && item.name === name,
      ) ||
      map.symbols.find(
        (item) => item.id !== symbol.id && imported.has(item.filePath) && item.name === name,
      );
    if (!match || seen.has(match.id)) continue;
    seen.add(match.id);
    found.push(match);
  }
  return found;
}

function whoUses(map: ArchitectureMap, symbol: MapSymbol): MapSymbol[] {
  const importers = new Set(
    map.fileLinks.filter((link) => link.to === symbol.filePath).map((link) => link.from),
  );
  const found: MapSymbol[] = [];
  const seen = new Set<string>();
  for (const use of map.uses) {
    if (use.name !== symbol.name || use.fromId === symbol.id) continue;
    const from = map.symbols.find((item) => item.id === use.fromId);
    if (!from || seen.has(from.id)) continue;
    const related =
      from.filePath === symbol.filePath ||
      importers.has(from.filePath) ||
      map.fileLinks.some((link) => link.from === symbol.filePath && link.to === from.filePath);
    if (!related) continue;
    seen.add(from.id);
    found.push(from);
  }
  return found;
}

const LANGUAGE_ORDER = ["typescript", "javascript", "python", "go", "rust", "sql", "other"];

export type MapLanguage = {
  id: string;
  title: string;
  fileCount: number;
};

export function languagesInMap(
  map: ArchitectureMap,
  detected: string[] = [],
): MapLanguage[] {
  const counts = new Map<string, number>();
  for (const file of map.files) {
    counts.set(file.language, (counts.get(file.language) ?? 0) + 1);
  }
  for (const id of detected) {
    if (!id || counts.has(id)) continue;
    counts.set(id, 0);
  }
  return [...counts.entries()]
    .sort((a, b) => {
      const ao = LANGUAGE_ORDER.indexOf(a[0]);
      const bo = LANGUAGE_ORDER.indexOf(b[0]);
      const ar = ao === -1 ? LANGUAGE_ORDER.length : ao;
      const br = bo === -1 ? LANGUAGE_ORDER.length : bo;
      if (ar !== br) return ar - br;
      return b[1] - a[1] || a[0].localeCompare(b[0]);
    })
    .map(([id, fileCount]) => ({
      id,
      title: languageLabel(id),
      fileCount,
    }));
}

function mapForLanguage(map: ArchitectureMap, language: string | null | undefined): ArchitectureMap {
  if (!language) return map;
  const files = map.files.filter((file) => file.language === language);
  const ids = new Set(files.map((file) => file.id));
  return {
    files,
    symbols: map.symbols.filter((symbol) => ids.has(symbol.filePath)),
    fileLinks: map.fileLinks.filter((link) => ids.has(link.from) && ids.has(link.to)),
    uses: map.uses.filter((use) => {
      const owner = map.symbols.find((symbol) => symbol.id === use.fromId);
      return owner ? ids.has(owner.filePath) : false;
    }),
  };
}

export function sceneFor(
  map: ArchitectureMap,
  options: {
    focusFile?: string | null;
    focusSymbol?: string | null;
    query?: string;
    limit?: number | null;
    language?: string | null;
  },
): Scene {
  const scoped = mapForLanguage(map, options.language);
  const focusFile = options.focusFile ?? null;
  const focusSymbol = options.focusSymbol ?? null;
  if (focusSymbol) {
    const symbol = scoped.symbols.find((item) => item.id === focusSymbol);
    if (symbol) return symbolScene(scoped, symbol);
  }
  if (focusFile && scoped.files.some((file) => file.id === focusFile)) {
    return fileScene(scoped, focusFile);
  }
  return filesScene(scoped, options.query ?? "", options.limit ?? 64);
}

function filesScene(map: ArchitectureMap, query: string, limit: number): Scene {
  const q = query.trim().toLowerCase();
  const ranked = [...map.files].sort((a, b) => {
    const degree = fileDegree(map, b.id) - fileDegree(map, a.id);
    if (degree !== 0) return degree;
    return a.path.localeCompare(b.path);
  });
  const matched = q
    ? ranked.filter(
        (file) =>
          file.name.toLowerCase().includes(q) ||
          file.path.toLowerCase().includes(q) ||
          file.language.toLowerCase().includes(q),
      )
    : ranked;
  const shown = matched.slice(0, limit);
  const visible = new Set(shown.map((file) => file.id));
  for (const link of map.fileLinks) {
    const missing = visible.has(link.from) && !visible.has(link.to)
      ? link.to
      : visible.has(link.to) && !visible.has(link.from)
        ? link.from
        : null;
    if (!missing || visible.has(missing)) continue;
    if (visible.size >= limit + 24) break;
    const partner = map.files.find((file) => file.id === missing);
    if (!partner) continue;
    if (q && !matched.some((file) => file.id === partner.id)) continue;
    visible.add(partner.id);
    shown.push(partner);
  }
  const byFolder = new Map<string, MapFile[]>();
  for (const file of shown) {
    const list = byFolder.get(file.folder) ?? [];
    list.push(file);
    byFolder.set(file.folder, list);
  }
  const nodes: SceneNode[] = [];
  let column = 0;
  for (const [folder, group] of byFolder) {
    group.forEach((file, row) => {
      nodes.push({
        id: `file:${file.id}`,
        refKind: "file",
        refId: file.id,
        title: file.name,
        kicker: languageLabel(file.language),
        meta: folder === "." ? "raiz" : folder,
        tone: "file",
        x: column * 340,
        y: row * 150,
      });
    });
    column += 1;
  }
  const edges: SceneEdge[] = [];
  for (const link of map.fileLinks) {
    if (!visible.has(link.from) || !visible.has(link.to)) continue;
    edges.push({
      id: `importa:${link.from}->${link.to}`,
      source: `file:${link.from}`,
      target: `file:${link.to}`,
      label: link.label,
    });
  }
  return {
    nodes,
    edges,
    note: null,
    hiddenCount: Math.max(0, matched.length - shown.length),
    totalFiles: map.files.length,
  };
}

function fileScene(map: ArchitectureMap, fileId: string): Scene {
  const file = map.files.find((item) => item.id === fileId);
  if (!file) return emptyScene(map);
  const neighborIds = new Set<string>();
  for (const link of map.fileLinks) {
    if (link.from === fileId) neighborIds.add(link.to);
    if (link.to === fileId) neighborIds.add(link.from);
  }
  const neighbors = [...neighborIds]
    .map((id) => map.files.find((item) => item.id === id))
    .filter((item): item is MapFile => Boolean(item))
    .sort((a, b) => a.name.localeCompare(b.name))
    .slice(0, 8);
  const nodes: SceneNode[] = neighbors.map((neighbor, index) => ({
    id: `file:${neighbor.id}`,
    refKind: "file",
    refId: neighbor.id,
    title: neighbor.name,
    kicker: languageLabel(neighbor.language),
    meta: neighbor.folder === "." ? "raiz" : neighbor.folder,
    tone: "file",
    x: 0,
    y: index * 150,
  }));
  const centerY = Math.max(0, ((neighbors.length - 1) * 150) / 2);
  nodes.push({
    id: `file:${file.id}`,
    refKind: "file",
    refId: file.id,
    title: file.name,
    kicker: languageLabel(file.language),
    meta: "arquivo aberto",
    tone: "file",
    x: 380,
    y: centerY,
  });
  const symbols = map.symbols
    .filter((symbol) => symbol.filePath === fileId)
    .sort((a, b) => a.lineStart - b.lineStart || a.name.localeCompare(b.name));
  const tops = symbols.filter((symbol) => !symbol.parentId);
  let rowY = 0;
  for (const symbol of tops) {
    nodes.push(symbolNode(symbol, 780, rowY));
    const children = symbols.filter((item) => item.parentId === symbol.id);
    children.forEach((child, index) => {
      nodes.push(symbolNode(child, 1100, rowY + index * 120));
    });
    rowY += Math.max(150, children.length * 120 + 16);
  }
  const edges: SceneEdge[] = [];
  const visibleFiles = new Set([fileId, ...neighbors.map((item) => item.id)]);
  for (const link of map.fileLinks) {
    if (!visibleFiles.has(link.from) || !visibleFiles.has(link.to)) continue;
    if (link.from !== fileId && link.to !== fileId) continue;
    edges.push({
      id: `importa:${link.from}->${link.to}`,
      source: `file:${link.from}`,
      target: `file:${link.to}`,
      label: link.label,
    });
  }
  for (const symbol of symbols) {
    if (!symbol.parentId) {
      edges.push({
        id: `contem:${fileId}->${symbol.id}`,
        source: `file:${fileId}`,
        target: `symbol:${symbol.id}`,
        label: "contém",
      });
      continue;
    }
    edges.push({
      id: `contem:${symbol.parentId}->${symbol.id}`,
      source: `symbol:${symbol.parentId}`,
      target: `symbol:${symbol.id}`,
      label: "contém",
    });
  }
  return {
    nodes,
    edges,
    note: noteForFile(map, fileId),
    hiddenCount: Math.max(0, neighborIds.size - neighbors.length),
    totalFiles: map.files.length,
  };
}

function symbolScene(map: ArchitectureMap, symbol: MapSymbol): Scene {
  const note = noteForSymbol(map, symbol.id);
  const nodes: SceneNode[] = [symbolNode(symbol, 420, 180)];
  const edges: SceneEdge[] = [];
  if (symbol.parentId) {
    const parent = map.symbols.find((item) => item.id === symbol.parentId);
    if (parent) {
      nodes.push(symbolNode(parent, 420, 20));
      edges.push({
        id: `contem:${parent.id}->${symbol.id}`,
        source: `symbol:${parent.id}`,
        target: `symbol:${symbol.id}`,
        label: "contém",
      });
    }
  }
  const children = map.symbols.filter((item) => item.parentId === symbol.id);
  children.forEach((child, index) => {
    nodes.push(symbolNode(child, 180 + index * 230, 340));
    edges.push({
      id: `contem:${symbol.id}->${child.id}`,
      source: `symbol:${symbol.id}`,
      target: `symbol:${child.id}`,
      label: "contém",
    });
  });
  const uses = resolveUses(map, symbol);
  uses.forEach((item, index) => {
    nodes.push(symbolNode(item, 760, 40 + index * 108));
    edges.push({
      id: `usa:${symbol.id}->${item.id}`,
      source: `symbol:${symbol.id}`,
      target: `symbol:${item.id}`,
      label: "usa",
    });
  });
  const dependents = whoUses(map, symbol);
  dependents.forEach((item, index) => {
    nodes.push(symbolNode(item, 40, 40 + index * 108));
    edges.push({
      id: `usa:${item.id}->${symbol.id}`,
      source: `symbol:${item.id}`,
      target: `symbol:${symbol.id}`,
      label: "usa",
    });
  });
  if (!symbol.parentId) {
    const file = map.files.find((item) => item.id === symbol.filePath);
    if (file) {
      nodes.push({
        id: `file:${file.id}`,
        refKind: "file",
        refId: file.id,
        title: file.name,
        kicker: languageLabel(file.language),
        meta: "arquivo",
        tone: "file",
        x: 420,
        y: children.length ? 340 + 110 : 340,
      });
      edges.push({
        id: `contem-file:${file.id}->${symbol.id}`,
        source: `file:${file.id}`,
        target: `symbol:${symbol.id}`,
        label: "contém",
      });
    }
  }
  return {
    nodes,
    edges,
    note,
    hiddenCount: 0,
    totalFiles: map.files.length,
  };
}

function symbolNode(symbol: MapSymbol, x: number, y: number): SceneNode {
  return {
    id: `symbol:${symbol.id}`,
    refKind: "symbol",
    refId: symbol.id,
    title: symbol.name,
    kicker: kindLabel(symbol.kind),
    meta: `${fileBasename(symbol.filePath)}:${symbol.lineStart}`,
    tone: toneFor(symbol.kind),
    x,
    y,
  };
}

function emptyScene(map: ArchitectureMap): Scene {
  return { nodes: [], edges: [], note: null, hiddenCount: 0, totalFiles: map.files.length };
}
