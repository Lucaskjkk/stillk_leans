import { useMemo } from "react";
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
import { kindLabel } from "../lib/interconnect";
import type { AnalysisResult } from "../lib/types";

type Props = {
  analysis: AnalysisResult | null;
  busy?: boolean;
  compact?: boolean;
};

type GraphNode = AnalysisResult["graph"]["nodes"][number];
type GraphEdge = AnalysisResult["graph"]["edges"][number];

type CircleNodeData = {
  label: string;
  kind: string;
  size: number;
};

const KIND_COLOR: Record<string, string> = {
  module: "#39e67e",
  package: "#39e67e",
  class: "#5eead4",
  django_model: "#38bdf8",
  db_table: "#a78bfa",
  external_module: "#94a3b8",
  method: "#fbbf24",
  function: "#fb923c",
};

function isModule(kind: string): boolean {
  return kind === "module" || kind === "package";
}

function isClassLike(kind: string): boolean {
  return kind === "class" || kind === "django_model";
}

function isLeaf(kind: string): boolean {
  return kind === "function" || kind === "method";
}

function colorOf(kind: string): string {
  return KIND_COLOR[kind] ?? "#6ef2a1";
}

function sizeFor(kind: string, compact: boolean): number {
  if (isModule(kind)) return compact ? 72 : 96;
  if (isClassLike(kind)) return compact ? 52 : 68;
  if (kind === "db_table") return compact ? 46 : 58;
  if (kind === "external_module") return compact ? 44 : 56;
  return compact ? 34 : 42;
}

function CircleNode({ data }: NodeProps) {
  const node = data as CircleNodeData;
  const color = colorOf(node.kind);
  const fontSize = Math.max(9, Math.min(14, node.size * 0.16));

  return (
    <div
      className="graph-circle-node"
      style={{
        width: node.size,
        height: node.size,
        background: `radial-gradient(circle at 35% 30%, ${color}55, ${color}18 55%, #0d0d0d 100%)`,
        borderColor: color,
        boxShadow: `0 0 0 1px ${color}33, 0 10px 28px rgba(0,0,0,0.4)`,
      }}
      title={`${node.label} · ${kindLabel(node.kind)}`}
    >
      <Handle
        type="target"
        position={Position.Left}
        className="graph-circle-handle"
      />
      <Handle
        type="target"
        position={Position.Top}
        id="t-top"
        className="graph-circle-handle"
      />
      <span className="graph-circle-label" style={{ fontSize }}>
        {node.label}
      </span>
      <span className="graph-circle-kind">{kindLabel(node.kind)}</span>
      <Handle
        type="source"
        position={Position.Right}
        className="graph-circle-handle"
      />
      <Handle
        type="source"
        position={Position.Bottom}
        id="s-bottom"
        className="graph-circle-handle"
      />
    </div>
  );
}

const nodeTypes = { circle: CircleNode };

function buildParentMap(edges: GraphEdge[]): Map<string, string> {
  const parent = new Map<string, string>();
  for (const e of edges) {
    if (e.edge_type === "contains") {
      parent.set(e.to_id, e.from_id);
    }
  }
  return parent;
}

function resolveModuleId(
  nodeId: string,
  byId: Map<string, GraphNode>,
  parent: Map<string, string>,
): string | null {
  let current: string | undefined = nodeId;
  const seen = new Set<string>();
  while (current && !seen.has(current)) {
    seen.add(current);
    const node = byId.get(current);
    if (node && isModule(node.kind)) return current;
    current = parent.get(current);
  }
  return null;
}

function placeOnRing(
  count: number,
  index: number,
  radius: number,
  cx: number,
  cy: number,
  size: number,
): { x: number; y: number } {
  const angle =
    count === 1 ? -Math.PI / 2 : (index / count) * Math.PI * 2 - Math.PI / 2;
  return {
    x: cx + Math.cos(angle) * radius - size / 2,
    y: cy + Math.sin(angle) * radius - size / 2,
  };
}

function makeNode(
  n: GraphNode,
  position: { x: number; y: number },
  compact: boolean,
): Node {
  const size = sizeFor(n.kind, compact);
  return {
    id: n.id,
    type: "circle",
    position,
    data: {
      label: n.label,
      kind: n.kind,
      size,
    } satisfies CircleNodeData,
    style: {
      width: size,
      height: size,
      background: "transparent",
      border: "none",
      padding: 0,
    },
  };
}

export function DependencyGraph({ analysis, busy, compact }: Props) {
  const { nodes, edges } = useMemo(() => {
    const graph = analysis?.graph;
    if (!graph) return { nodes: [] as Node[], edges: [] as Edge[] };

    const byId = new Map(graph.nodes.map((n) => [n.id, n]));
    const parent = buildParentMap(graph.edges);

    const modules = graph.nodes.filter((n) => isModule(n.kind));
    const moduleLimit = compact ? 4 : 8;
    const selectedModules = modules.slice(0, moduleLimit);
    const moduleIds = new Set(selectedModules.map((m) => m.id));

    // Agrupa filhos por módulo via cadeia contains.
    const classesByModule = new Map<string, GraphNode[]>();
    const leavesByParent = new Map<string, GraphNode[]>();
    const orphansByModule = new Map<string, GraphNode[]>();

    for (const n of graph.nodes) {
      if (isModule(n.kind)) continue;
      const modId = resolveModuleId(n.id, byId, parent);
      if (!modId || !moduleIds.has(modId)) continue;

      if (isClassLike(n.kind)) {
        const list = classesByModule.get(modId) ?? [];
        list.push(n);
        classesByModule.set(modId, list);
      } else if (isLeaf(n.kind)) {
        const directParent = parent.get(n.id);
        if (directParent && byId.get(directParent) && isClassLike(byId.get(directParent)!.kind)) {
          const list = leavesByParent.get(directParent) ?? [];
          list.push(n);
          leavesByParent.set(directParent, list);
        } else {
          const list = orphansByModule.get(modId) ?? [];
          list.push(n);
          orphansByModule.set(modId, list);
        }
      } else if (n.kind === "db_table" || n.kind === "external_module") {
        const list = orphansByModule.get(modId) ?? [];
        list.push(n);
        orphansByModule.set(modId, list);
      }
    }

    const classCap = compact ? 4 : 7;
    const leafCap = compact ? 3 : 5;
    const orphanCap = compact ? 4 : 6;

    const flowNodes: Node[] = [];
    const visible = new Set<string>();

    const cols = compact
      ? Math.min(2, selectedModules.length)
      : Math.min(3, Math.max(1, selectedModules.length));
    const clusterGapX = compact ? 420 : 560;
    const clusterGapY = compact ? 400 : 520;
    const classRing = compact ? 130 : 170;
    const leafRing = compact ? 70 : 95;
    const orphanRing = compact ? 210 : 270;

    selectedModules.forEach((mod, mi) => {
      const col = mi % cols;
      const row = Math.floor(mi / cols);
      const cx = col * clusterGapX;
      const cy = row * clusterGapY;
      const modSize = sizeFor(mod.kind, Boolean(compact));

      flowNodes.push(
        makeNode(
          mod,
          { x: cx - modSize / 2, y: cy - modSize / 2 },
          Boolean(compact),
        ),
      );
      visible.add(mod.id);

      const classes = (classesByModule.get(mod.id) ?? [])
        .sort((a, b) => a.label.localeCompare(b.label))
        .slice(0, classCap);

      classes.forEach((cls, ci) => {
        const clsSize = sizeFor(cls.kind, Boolean(compact));
        const pos = placeOnRing(classes.length, ci, classRing, cx, cy, clsSize);
        flowNodes.push(makeNode(cls, pos, Boolean(compact)));
        visible.add(cls.id);

        const leaves = (leavesByParent.get(cls.id) ?? [])
          .sort((a, b) => a.label.localeCompare(b.label))
          .slice(0, leafCap);

        const clsCx = pos.x + clsSize / 2;
        const clsCy = pos.y + clsSize / 2;
        leaves.forEach((leaf, li) => {
          const leafSize = sizeFor(leaf.kind, Boolean(compact));
          const leafPos = placeOnRing(
            leaves.length,
            li,
            leafRing,
            clsCx,
            clsCy,
            leafSize,
          );
          flowNodes.push(makeNode(leaf, leafPos, Boolean(compact)));
          visible.add(leaf.id);
        });
      });

      const orphans = (orphansByModule.get(mod.id) ?? [])
        .sort((a, b) => a.label.localeCompare(b.label))
        .slice(0, orphanCap);

      // Imports externos ligados a este módulo.
      const externals: GraphNode[] = [];
      for (const e of graph.edges) {
        if (e.edge_type !== "imports" || e.from_id !== mod.id) continue;
        const target = byId.get(e.to_id);
        if (!target || target.kind !== "external_module") continue;
        if (externals.some((x) => x.id === target.id)) continue;
        externals.push(target);
      }
      const externalSlice = externals
        .sort((a, b) => a.label.localeCompare(b.label))
        .slice(0, compact ? 3 : 5);

      const outer = [...orphans, ...externalSlice];
      outer.forEach((node, oi) => {
        const size = sizeFor(node.kind, Boolean(compact));
        const pos = placeOnRing(outer.length, oi, orphanRing, cx, cy, size);
        flowNodes.push(makeNode(node, pos, Boolean(compact)));
        visible.add(node.id);
      });
    });

    // Setas entre módulos / para outro cluster.
    const crossModule = new Map<string, { source: string; target: string }>();
    for (const e of graph.edges) {
      if (e.edge_type === "contains") continue;
      if (!visible.has(e.from_id)) continue;

      const fromMod = resolveModuleId(e.from_id, byId, parent);
      const toNode = byId.get(e.to_id);
      const toMod = toNode
        ? resolveModuleId(e.to_id, byId, parent)
        : null;

      // Função/classe/módulo → outro módulo do projeto
      if (fromMod && toMod && fromMod !== toMod && visible.has(toMod)) {
        const key = `${e.from_id}->${toMod}`;
        if (!crossModule.has(key)) {
          crossModule.set(key, { source: e.from_id, target: toMod });
        }
        continue;
      }

      // Módulo → dependência externa visível no cluster
      if (
        e.edge_type === "imports" &&
        toNode?.kind === "external_module" &&
        visible.has(e.to_id)
      ) {
        const key = `${e.from_id}->${e.to_id}`;
        if (!crossModule.has(key)) {
          crossModule.set(key, { source: e.from_id, target: e.to_id });
        }
      }
    }

    const flowEdges: Edge[] = [...crossModule.entries()].map(([id, link]) => ({
      id,
      source: link.source,
      target: link.target,
      animated: true,
      style: {
        stroke: "rgba(57,230,126,0.55)",
        strokeWidth: 1.8,
      },
      markerEnd: {
        type: MarkerType.ArrowClosed,
        color: "rgba(57,230,126,0.85)",
        width: 16,
        height: 16,
      },
    }));

    return { nodes: flowNodes, edges: flowEdges };
  }, [analysis, compact]);

  if (busy && !analysis) {
    return (
      <div className={`graph-empty${compact ? " compact" : ""}`}>
        <p className="muted">Rodando análise — o grafo aparece em seguida.</p>
      </div>
    );
  }

  if (!analysis) {
    return (
      <div className={`graph-empty${compact ? " compact" : ""}`}>
        <p className="muted">Rode o projeto para ver o grafo interligado.</p>
      </div>
    );
  }

  return (
    <div className={`graph-wrap${compact ? " compact" : ""}`}>
      {!compact ? (
        <div className="graph-legend" aria-hidden>
          <span>
            <i style={{ background: colorOf("module") }} /> Módulo (centro)
          </span>
          <span>
            <i style={{ background: colorOf("class") }} /> Classe
          </span>
          <span>
            <i style={{ background: colorOf("function") }} /> Função / método
          </span>
          <span className="graph-legend-hint">
            setas = conexão entre módulos
          </span>
        </div>
      ) : null}
      <ReactFlow
        nodes={nodes}
        edges={edges}
        nodeTypes={nodeTypes}
        fitView
        fitViewOptions={{ padding: 0.2 }}
        minZoom={0.12}
        nodesDraggable
        proOptions={{ hideAttribution: true }}
      >
        <Background color="#2a2a2a" gap={28} size={1} />
        {!compact ? (
          <MiniMap
            style={{ background: "#0a0a0a" }}
            nodeColor={(n) =>
              colorOf(String((n.data as CircleNodeData)?.kind ?? ""))
            }
            maskColor="rgba(0,0,0,0.55)"
          />
        ) : null}
        <Controls />
      </ReactFlow>
    </div>
  );
}
