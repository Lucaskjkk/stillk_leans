import { useMemo, useState } from "react";
import {
  Background,
  Controls,
  Handle,
  MiniMap,
  Position,
  ReactFlow,
  MarkerType,
  type Edge,
  type Node,
  type NodeProps,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import {
  buildArchitectureMap,
  languagesInMap,
  sceneFor,
  type NoteItem,
  type SceneNode,
} from "../lib/architectureMap";
import type { AnalysisResult } from "../lib/types";

type Props = {
  analysis: AnalysisResult | null;
  busy?: boolean;
  compact?: boolean;
};

type NoteData = {
  title: string;
  kicker: string;
  meta: string;
  tone: string;
  active: boolean;
};

function NoteNode({ data }: NodeProps) {
  const note = data as NoteData;
  return (
    <div className={`arch-note tone-${note.tone}${note.active ? " active" : ""}`}>
      <Handle type="target" position={Position.Left} className="arch-handle" />
      <span className="arch-note-kicker">{note.kicker}</span>
      <strong title={note.title}>{note.title}</strong>
      <span className="arch-note-meta" title={note.meta}>
        {note.meta}
      </span>
      <Handle type="source" position={Position.Right} className="arch-handle" />
    </div>
  );
}

const nodeTypes = { note: NoteNode };

const TONE_COLOR: Record<string, string> = {
  file: "#39e67e",
  class: "#5eead4",
  function: "#fb923c",
  method: "#fbbf24",
  variable: "#94a3b8",
  table: "#a78bfa",
};

export function DependencyGraph({ analysis, busy, compact }: Props) {
  const [query, setQuery] = useState("");
  const [focusFile, setFocusFile] = useState<string | null>(null);
  const [focusSymbol, setFocusSymbol] = useState<string | null>(null);
  const [language, setLanguage] = useState<string | null>(null);
  const map = useMemo(() => buildArchitectureMap(analysis), [analysis]);
  const languages = useMemo(
    () => languagesInMap(map, analysis?.languages?.languages ?? []),
    [map, analysis],
  );
  const activeLanguage =
    languages.find((item) => item.id === language)?.id ?? languages[0]?.id ?? null;
  const scene = useMemo(
    () =>
      sceneFor(map, {
        focusFile: compact ? null : focusFile,
        focusSymbol: compact ? null : focusSymbol,
        query: compact ? "" : query,
        limit: compact ? 8 : 36,
        language: compact ? null : activeLanguage,
      }),
    [map, compact, focusFile, focusSymbol, query, activeLanguage],
  );

  const flow = useMemo(() => {
    const nodes: Node[] = scene.nodes.map((node) => ({
      id: node.id,
      type: "note",
      position: { x: node.x, y: node.y },
      data: {
        title: node.title,
        kicker: node.kicker,
        meta: node.meta,
        tone: node.tone,
        active:
          (node.refKind === "file" && node.refId === focusFile && !focusSymbol) ||
          (node.refKind === "symbol" && node.refId === focusSymbol),
      } satisfies NoteData,
      style: {
        width: 210,
        height: 78,
        background: "transparent",
        border: "none",
        padding: 0,
      },
    }));
    const edges: Edge[] = scene.edges.map((edge) => ({
      id: edge.id,
      source: edge.source,
      target: edge.target,
      label: edge.label,
      type: "default",
      animated: edge.label === "importa",
      style: {
        stroke: edge.label === "usa" ? "rgba(251,191,36,0.75)" : "rgba(57,230,126,0.55)",
        strokeWidth: 1.6,
      },
      labelStyle: { fill: "#d4d4d8", fontSize: 11, fontWeight: 600 },
      labelBgStyle: { fill: "#0a0a0a", fillOpacity: 0.9 },
      labelBgPadding: [4, 2] as [number, number],
      labelBgBorderRadius: 4,
      markerEnd: {
        type: MarkerType.ArrowClosed,
        color: edge.label === "usa" ? "rgba(251,191,36,0.9)" : "rgba(57,230,126,0.85)",
        width: 16,
        height: 16,
      },
    }));
    return { nodes, edges };
  }, [scene, focusFile, focusSymbol]);

  const openNode = (node: SceneNode) => {
    if (compact) return;
    if (node.refKind === "file") {
      setFocusFile(node.refId);
      setFocusSymbol(null);
      return;
    }
    if (node.refKind === "symbol") {
      const symbol = map.symbols.find((item) => item.id === node.refId);
      setFocusFile(symbol?.filePath ?? focusFile);
      setFocusSymbol(node.refId);
    }
  };

  const openItem = (item: NoteItem) => {
    if (item.kind === "file") {
      setFocusFile(item.id);
      setFocusSymbol(null);
      return;
    }
    const symbol = map.symbols.find((entry) => entry.id === item.id);
    setFocusFile(symbol?.filePath ?? focusFile);
    setFocusSymbol(item.id);
  };

  if (busy && !analysis) {
    return (
      <div className={`graph-empty${compact ? " compact" : ""}`}>
        <p className="muted">Rodando análise — o mapa aparece em seguida.</p>
      </div>
    );
  }

  if (!analysis || map.files.length === 0) {
    return (
      <div className={`graph-empty${compact ? " compact" : ""}`}>
        <p className="muted">Rode o projeto para ver como os arquivos se ligam.</p>
      </div>
    );
  }

  const focusedName =
    focusSymbol
      ? map.symbols.find((item) => item.id === focusSymbol)?.name
      : focusFile
        ? map.files.find((item) => item.id === focusFile)?.name
        : null;

  return (
    <div className={`graph-wrap arch-map${compact ? " compact" : ""}`}>
      {!compact && languages.length > 0 ? (
        <div className="arch-languages" role="tablist" aria-label="Linguagens">
          {languages.map((item) => (
            <button
              key={item.id}
              type="button"
              role="tab"
              aria-selected={item.id === activeLanguage}
              className={item.id === activeLanguage ? "active" : ""}
              onClick={() => {
                setLanguage(item.id);
                setFocusFile(null);
                setFocusSymbol(null);
                setQuery("");
              }}
            >
              {item.title}
              <span>{item.fileCount}</span>
            </button>
          ))}
        </div>
      ) : null}
      {!compact ? (
        <div className="arch-toolbar">
          <div className="arch-crumbs">
            <button
              type="button"
              className={!focusFile ? "active" : ""}
              onClick={() => {
                setFocusFile(null);
                setFocusSymbol(null);
              }}
            >
              Arquivos
            </button>
            {focusFile ? (
              <>
                <span>/</span>
                <button
                  type="button"
                  className={!focusSymbol ? "active" : ""}
                  onClick={() => setFocusSymbol(null)}
                >
                  {map.files.find((item) => item.id === focusFile)?.name || focusFile}
                </button>
              </>
            ) : null}
            {focusSymbol && focusedName ? (
              <>
                <span>/</span>
                <strong>{focusedName}</strong>
              </>
            ) : null}
          </div>
          {!focusFile ? (
            <input
              className="arch-search"
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder="Buscar arquivo"
              aria-label="Buscar arquivo"
            />
          ) : null}
        </div>
      ) : null}
      {!compact && !focusFile ? (
        <p className="arch-hint">
          {languages.find((item) => item.id === activeLanguage)?.fileCount === 0
            ? "Essa linguagem aparece no projeto, mas nenhum arquivo dela entrou no mapa."
            : "Cada cartão é um arquivo desta linguagem. A linha diz o que liga um arquivo ao outro: importa, módulo, pacote ou uso. Clique para abrir o que tem dentro."}
          {scene.hiddenCount > 0
            ? ` Mostrando ${scene.nodes.length} de ${scene.nodes.length + scene.hiddenCount}.`
            : ""}
        </p>
      ) : null}
      <ReactFlow
        key={`${compact ? "c" : "f"}:${activeLanguage ?? ""}:${focusFile ?? ""}:${focusSymbol ?? ""}:${query}`}
        nodes={flow.nodes}
        edges={flow.edges}
        nodeTypes={nodeTypes}
        fitView
        fitViewOptions={{ padding: 0.28 }}
        minZoom={0.2}
        nodesDraggable={!compact}
        nodesConnectable={false}
        elementsSelectable={!compact}
        proOptions={{ hideAttribution: true }}
        onNodeClick={(_, node) => {
          const sceneNode = scene.nodes.find((item) => item.id === node.id);
          if (sceneNode) openNode(sceneNode);
        }}
      >
        <Background color="#242424" gap={28} size={1} />
        {!compact ? (
          <MiniMap
            style={{ background: "#0a0a0a" }}
            nodeColor={(node) =>
              TONE_COLOR[String((node.data as NoteData)?.tone ?? "file")] ?? "#39e67e"
            }
            maskColor="rgba(0,0,0,0.55)"
          />
        ) : null}
        {!compact ? <Controls /> : null}
      </ReactFlow>
      {!compact && scene.note ? (
        <aside className="arch-inspector">
          <p className="arch-note-kicker">{scene.note.kicker}</p>
          <h3>{scene.note.title}</h3>
          <p className="arch-where">{scene.note.where}</p>
          <p>{scene.note.sentence}</p>
          <NoteList title="Dentro" items={scene.note.inside} onOpen={openItem} />
          <NoteList title="Liga com" items={scene.note.links} onOpen={openItem} />
          <NoteList title="Quem depende" items={scene.note.dependents} onOpen={openItem} />
        </aside>
      ) : null}
    </div>
  );
}

function NoteList({
  title,
  items,
  onOpen,
}: {
  title: string;
  items: NoteItem[];
  onOpen: (item: NoteItem) => void;
}) {
  return (
    <section>
      <h4>
        {title}
        {items.length ? ` · ${items.length}` : ""}
      </h4>
      {items.length === 0 ? (
        <p className="muted">Nenhum.</p>
      ) : (
        <div className="arch-note-list">
          {items.map((item) => (
            <button key={`${item.relation}-${item.id}`} type="button" onClick={() => onOpen(item)}>
              <strong>{item.label}</strong>
              <span>{item.relation}</span>
            </button>
          ))}
        </div>
      )}
    </section>
  );
}
