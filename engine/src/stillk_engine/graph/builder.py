"""Build a dependency graph snapshot from entities and edges."""

from __future__ import annotations

from stillk_engine.analyzers.python_ast import ExtractedEdge, ExtractedEntity

LAYER_BY_KIND = {
    "module": "code",
    "class": "code",
    "function": "code",
    "method": "code",
    "django_model": "backend",
    "external_module": "external",
    "db_table": "database",
}


def build_graph(
    entities: list[ExtractedEntity],
    edges: list[ExtractedEdge],
) -> dict[str, object]:
    # Prefer internal structure edges for visualization density
    viz_edge_types = {"contains", "imports", "references_table", "fk"}
    nodes = []
    seen: set[str] = set()
    for entity in entities:
        if entity.id in seen:
            continue
        if entity.kind == "external_module":
            continue
        seen.add(entity.id)
        nodes.append(
            {
                "id": entity.id,
                "kind": entity.kind,
                "label": entity.name,
                "layer": LAYER_BY_KIND.get(entity.kind, "code"),
                "payload": {
                    "qualified_name": entity.qualified_name,
                    "file_path": entity.file_path,
                    "line_start": entity.line_start,
                    "line_end": entity.line_end,
                },
            }
        )

    node_ids = {n["id"] for n in nodes}
    graph_edges = []
    for edge in edges:
        if edge.edge_type not in viz_edge_types:
            continue
        if edge.from_id not in node_ids or edge.to_id not in node_ids:
            continue
        graph_edges.append(
            {
                "id": edge.id,
                "from_id": edge.from_id,
                "to_id": edge.to_id,
                "edge_type": edge.edge_type,
                "payload": edge.payload,
            }
        )

    return {"nodes": nodes, "edges": graph_edges}
