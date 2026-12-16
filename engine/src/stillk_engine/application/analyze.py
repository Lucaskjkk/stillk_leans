"""Analyze project use case."""

from __future__ import annotations

import uuid
from pathlib import Path

from stillk_engine.analyzers.go_ast import (
    analyze_go_file,
    analyze_go_mod_deps,
    module_path_for_file,
)
from stillk_engine.analyzers.models import ExtractedEntity
from stillk_engine.analyzers.python_ast import analyze_python_file
from stillk_engine.core.fs import (
    LANGUAGE_BY_SUFFIX,
    detect_languages,
    ensure_within_root,
    iter_source_files,
)
from stillk_engine.documentation.structural import document_entity
from stillk_engine.graph.builder import build_graph

DOCUMENT_KINDS = {"function", "method", "class", "django_model", "module"}


def _resolve_import_target(
    name: str,
    *,
    source_lang: str | None,
    modules: list[ExtractedEntity],
) -> ExtractedEntity | None:
    """Resolve an import to an internal module of the same language only."""
    candidates = [m for m in modules if m.language == source_lang and not m.payload.get("manifest")]
    by_qname = {m.qualified_name: m for m in candidates}

    exact = by_qname.get(name)
    if exact:
        return exact

    if source_lang == "python" and "." in name:
        return by_qname.get(name.rsplit(".", 1)[0])

    # Go import paths are exact directory paths — never fuzzy-match by suffix.
    return None


def analyze_project(root_path: str, *, exclude_paths: list[str] | None = None) -> dict[str, object]:
    root = ensure_within_root(Path(root_path), Path(root_path))
    if not root.is_dir():
        raise FileNotFoundError(f"project root not found: {root}")

    languages = detect_languages(root)
    entities: list[ExtractedEntity] = []
    edges = []
    seen_ids: set[str] = set()

    exclude = {p.replace("\\", "/") for p in (exclude_paths or [])}
    go_mod_entities, go_mod_edges, _root_module = analyze_go_mod_deps(
        root,
        exclude_paths=exclude_paths,
    )
    for entity in go_mod_entities:
        if entity.id in seen_ids:
            continue
        seen_ids.add(entity.id)
        entities.append(entity)
    edges.extend(go_mod_edges)

    for path in iter_source_files(root):
        rel = str(path.resolve().relative_to(root)).replace("\\", "/")
        if any(rel == ex or rel.startswith(ex.rstrip("/") + "/") for ex in exclude):
            continue
        suffix = path.suffix.lower()
        lang = LANGUAGE_BY_SUFFIX.get(suffix)
        if lang == "python":
            # Stubs (.pyi) are detected for language counts but not analyzed —
            # they would duplicate modules/classes from the implementing .py files.
            if suffix == ".pyi":
                continue
            file_entities, file_edges = analyze_python_file(root, path)
        elif lang == "go":
            file_entities, file_edges = analyze_go_file(
                root,
                path,
                module_path=module_path_for_file(root, path),
            )
        else:
            # Detected for language counts; analyzers land language-by-language.
            continue
        for entity in file_entities:
            if entity.id in seen_ids:
                continue
            seen_ids.add(entity.id)
            entities.append(entity)
        edges.extend(file_edges)

    modules = [e for e in entities if e.kind == "module"]
    entity_by_id = {e.id: e for e in entities}
    resolved_edges = []
    for edge in edges:
        if edge.edge_type == "imports":
            name = str(edge.payload.get("name") or "")
            source = entity_by_id.get(edge.from_id)
            target = _resolve_import_target(
                name,
                source_lang=source.language if source else None,
                modules=modules,
            )
            if target:
                edge.to_id = target.id
                edge.payload["external"] = False
        resolved_edges.append(edge)

    documents = [document_entity(e) for e in entities if e.kind in DOCUMENT_KINDS]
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
