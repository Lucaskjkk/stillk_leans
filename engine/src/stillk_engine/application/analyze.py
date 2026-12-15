"""Analyze project use case."""

from __future__ import annotations

import uuid
from pathlib import Path

from stillk_engine.analyzers.python_ast import ExtractedEntity, analyze_python_file
from stillk_engine.core.fs import detect_languages, ensure_within_root, iter_source_files
from stillk_engine.documentation.structural import document_entity
from stillk_engine.graph.builder import build_graph


def analyze_project(root_path: str, *, exclude_paths: list[str] | None = None) -> dict[str, object]:
    root = ensure_within_root(Path(root_path), Path(root_path))
    if not root.is_dir():
        raise FileNotFoundError(f"project root not found: {root}")

    languages = detect_languages(root)
    entities: list[ExtractedEntity] = []
    edges = []
    seen_ids: set[str] = set()

    exclude = {p.replace("\\", "/") for p in (exclude_paths or [])}

    for path in iter_source_files(root):
        rel = str(path.resolve().relative_to(root)).replace("\\", "/")
        if any(rel == ex or rel.startswith(ex.rstrip("/") + "/") for ex in exclude):
            continue
        if path.suffix.lower() != ".py":
            continue
        file_entities, file_edges = analyze_python_file(root, path)
        for entity in file_entities:
            if entity.id in seen_ids:
                continue
            seen_ids.add(entity.id)
            entities.append(entity)
        edges.extend(file_edges)

    # Resolve import edges to internal modules when possible
    by_qname = {e.qualified_name: e for e in entities if e.kind == "module"}
    resolved_edges = []
    for edge in edges:
        if edge.edge_type == "imports":
            name = str(edge.payload.get("name") or "")
            # try exact / prefix module match
            target = by_qname.get(name) or by_qname.get(name.rsplit(".", 1)[0])
            if target:
                edge.to_id = target.id
                edge.payload["external"] = False
        resolved_edges.append(edge)

    documents = [
        document_entity(e)
        for e in entities
        if e.kind in {"function", "method", "class", "django_model", "module"}
    ]
    graph = build_graph(entities, resolved_edges)
    run_id = str(uuid.uuid4())

    return {
        "run_id": run_id,
        "languages": languages,
        "entities": [
            {
                "id": e.id,
                "kind": e.kind,
                "name": e.name,
                "qualified_name": e.qualified_name,
                "file_path": e.file_path,
                "line_start": e.line_start,
                "line_end": e.line_end,
                "language": e.language,
                "payload": e.payload,
            }
            for e in entities
        ],
        "edges": [
            {
                "id": e.id,
                "from_id": e.from_id,
                "to_id": e.to_id,
                "edge_type": e.edge_type,
                "payload": e.payload,
            }
            for e in resolved_edges
            if e.edge_type != "uses_name"  # keep uses_name only for impact index
        ],
        "name_uses": [
            {
                "id": e.id,
                "from_id": e.from_id,
                "to_id": e.to_id,
                "edge_type": e.edge_type,
                "payload": e.payload,
            }
            for e in resolved_edges
            if e.edge_type == "uses_name"
        ],
        "documents": documents,
        "graph": graph,
        "stats": {
            "entity_count": len(entities),
            "edge_count": len(resolved_edges),
            "document_count": len(documents),
            "file_count": len({e.file_path for e in entities if e.kind == "module"}),
        },
    }
