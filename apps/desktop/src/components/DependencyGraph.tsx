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
};

export function DependencyGraph({ analysis }: Props) {
  const { nodes, edges } = useMemo(() => {
    const graph = analysis?.graph;
    if (!graph) return { nodes: [] as Node[], edges: [] as Edge[] };

    const limitedNodes = graph.nodes.slice(0, 80);
    const ids = new Set(limitedNodes.map((n) => n.id));
    const nodes: Node[] = limitedNodes.map((n, i) => {
      const col = i % 6;
      const row = Math.floor(i / 6);
      return {
        id: n.id,
        position: { x: col * 220, y: row * 120 },
        data: { label: `${n.label}` },
        style: {
          background: "rgba(17,17,20,0.95)",
          color: "#f4f4f5",
          border: "1px solid rgba(59,139,255,0.35)",
          borderRadius: 12,
          fontSize: 12,
          padding: 8,
          minWidth: 120,
        },
      };
    });

    const edges: Edge[] = graph.edges
      .filter((e) => ids.has(e.from_id) && ids.has(e.to_id))
      .slice(0, 120)
      .map((e) => ({
        id: e.id,
        source: e.from_id,
        target: e.to_id,
        label: e.edge_type,
        animated: e.edge_type === "imports",
        style: { stroke: "rgba(106,168,255,0.55)" },
        markerEnd: { type: MarkerType.ArrowClosed, color: "#6aa8ff" },
      }));

    return { nodes, edges };
  }, [analysis]);

  if (!analysis) {
    return <p className="muted">Analise um projeto para ver o grafo.</p>;
  }

  return (
    <div className="graph-wrap">
      <ReactFlow nodes={nodes} edges={edges} fitView minZoom={0.2}>
        <Background color="#222" gap={22} />
        <MiniMap
          style={{ background: "#0a0a0c" }}
          nodeColor={() => "#3b8bff"}
        />
        <Controls />
      </ReactFlow>
    </div>
  );
}
