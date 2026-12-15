"""Change impact analysis from a prior analyze payload or live re-scan."""

from __future__ import annotations

from stillk_engine.application.analyze import analyze_project


def _entity_by_id(entities: list[object], entity_id: str) -> dict[str, object] | None:
    for entity in entities:
        if isinstance(entity, dict) and entity.get("id") == entity_id:
            return entity
    return None


def impact_query(
    *,
    root_path: str | None = None,
    target_qualified_name: str,
    change_kind: str = "field_change",
    analysis: dict[str, object] | None = None,
) -> dict[str, object]:
    data = analysis or analyze_project(root_path or "")
    entities = list(data.get("entities") or [])
    name_uses = list(data.get("name_uses") or [])
    edges = list(data.get("edges") or [])

    # Find target entity by qualified name or simple name / attribute tail
    target_name = target_qualified_name.split(".")[-1]
    targets = [
        e
        for e in entities
        if isinstance(e, dict)
        and (
            e.get("qualified_name") == target_qualified_name
            or e.get("name") == target_qualified_name
            or e.get("name") == target_name
            or str(e.get("qualified_name", "")).endswith("." + target_qualified_name)
        )
    ]

    target_ids = {t["id"] for t in targets if "id" in t}
    # Also treat bare field/attr name as searchable token
    token = target_name

    impacted: dict[str, dict[str, object]] = {t["id"]: t for t in targets if "id" in t}
    impact_edges: list[dict[str, object]] = []
    files: set[str] = set()

    for edge in name_uses:
        if not isinstance(edge, dict):
            continue
        if edge.get("payload", {}).get("name") == token:
            from_id = str(edge.get("from_id"))
            src = _entity_by_id(entities, from_id)
            if src and from_id not in impacted:
                impacted[from_id] = src
                impact_edges.append(
                    {
                        "from_id": from_id,
                        "to_id": next(iter(target_ids), token),
                        "reason": f"references name `{token}`",
                        "evidence": {
                            "path": src.get("file_path"),
                            "line_start": src.get("line_start"),
                            "line_end": src.get("line_end"),
                        },
                    }
                )
                if src.get("file_path"):
                    files.add(str(src["file_path"]))

    # contains/imports reverse: consumers of target modules/classes
    for edge in edges:
        if not isinstance(edge, dict):
            continue
        if edge.get("to_id") in target_ids and edge.get("edge_type") in {
            "imports",
            "contains",
        }:
            from_id = str(edge.get("from_id"))
            src = _entity_by_id(entities, from_id)
            if src and from_id not in impacted:
                impacted[from_id] = src
                impact_edges.append(
                    {
                        "from_id": from_id,
                        "to_id": edge.get("to_id"),
                        "reason": f"{edge.get('edge_type')} dependency",
                        "evidence": {
                            "path": src.get("file_path"),
                            "line_start": src.get("line_start"),
                            "line_end": src.get("line_end"),
                        },
                    }
                )
                if src.get("file_path"):
                    files.add(str(src["file_path"]))

    for t in targets:
        if t.get("file_path"):
            files.add(str(t["file_path"]))

    return {
        "query": {
            "target_qualified_name": target_qualified_name,
            "change_kind": change_kind,
        },
        "impacted_entities": list(impacted.values()),
        "edges": impact_edges,
        "files": sorted(files),
        "summary": (
            f"Found {len(impacted)} related entities and {len(files)} files "
            f"for `{target_qualified_name}` ({change_kind})."
        ),
    }
