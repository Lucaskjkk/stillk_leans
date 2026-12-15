"""Structural documentation from extracted entities."""

from __future__ import annotations

from stillk_engine.analyzers.python_ast import ExtractedEntity


def document_entity(entity: ExtractedEntity) -> dict[str, object]:
    payload = entity.payload
    docstring = payload.get("docstring")
    summary = docstring.splitlines()[0] if isinstance(docstring, str) and docstring else None
    responsibility = summary or f"{entity.kind} `{entity.name}` in `{entity.file_path}`"
    inputs = list(payload.get("args", [])) if isinstance(payload.get("args"), list) else []
    bases = list(payload.get("bases", [])) if isinstance(payload.get("bases"), list) else []
    return {
        "entity_id": entity.id,
        "title": entity.qualified_name,
        "summary": summary,
        "responsibility": responsibility,
        "inputs": inputs,
        "outputs": [],
        "validations": [],
        "dependencies": bases,
        "consumers": [],
        "evidence": [
            {
                "path": entity.file_path,
                "line_start": entity.line_start,
                "line_end": entity.line_end,
                "snippet_hash": None,
            }
        ],
        "provenance": "fact",
        "body_json": {
            "kind": entity.kind,
            "language": entity.language,
            "payload": payload,
        },
    }
