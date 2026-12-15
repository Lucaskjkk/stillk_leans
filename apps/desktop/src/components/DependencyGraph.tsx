import { useMemo } from "react";
import {
  Background,
  Controls,
  MiniMap,
  ReactFlow,
  MarkerType,
  type Edge,
  type Node,
} from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import type { AnalysisResult } from "../lib/types";

type Props = {
  analysis: AnalysisResult | null;
  busy?: boolean;
  compact?: boolean;
};

export function DependencyGraph({ analysis, busy, compact }: Props) {
  const { nodes, edges } = useMemo(() => {
    const graph = analysis?.graph;
    if (!graph) return { nodes: [] as Node[], edges: [] as Edge[] };

    const limit = compact ? 36 : 80;
    const edgeLimit = compact ? 60 : 120;
    const limitedNodes = graph.nodes.slice(0, limit);
    const ids = new Set(limitedNodes.map((n) => n.id));
    const cols = compact ? 4 : 6;
    const nodes: Node[] = limitedNodes.map((n, i) => {
      const col = i % cols;
      const row = Math.floor(i / cols);
      return {
        id: n.id,
        position: { x: col * (compact ? 200 : 220), y: row * (compact ? 100 : 120) },
        data: { label: `${n.label}` },
        style: {
          background: "#161b22",
          color: "#e6edf3",
          border: "1px solid rgba(57,230,126,0.4)",
          borderRadius: 10,
          fontSize: 12,
          padding: 8,
          minWidth: 120,
        },
      };
    });

    const edges: Edge[] = graph.edges
      .filter((e) => ids.has(e.from_id) && ids.has(e.to_id))
      .slice(0, edgeLimit)
      .map((e) => ({
        id: e.id,
        source: e.from_id,
        target: e.to_id,
        label: e.edge_type,
        animated: e.edge_type === "imports",
        style: { stroke: "rgba(57,230,126,0.55)" },
        markerEnd: { type: MarkerType.ArrowClosed, color: "#39e67e" },
      }));

    return { nodes, edges };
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
      <ReactFlow nodes={nodes} edges={edges} fitView minZoom={0.2}>
        <Background color="#222" gap={22} />
        {!compact ? (
          <MiniMap
            style={{ background: "#010409" }}
            nodeColor={() => "#39e67e"}
          />
        ) : null}
        <Controls />
      </ReactFlow>
    </div>
  );
}
