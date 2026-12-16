"""Shared extracted entity/edge shapes for language analyzers."""

from __future__ import annotations

import hashlib
from dataclasses import dataclass, field
from pathlib import Path


@dataclass
class ExtractedEntity:
    id: str
    kind: str
    name: str
    qualified_name: str
    file_path: str
    line_start: int
    line_end: int
    language: str = "python"
    payload: dict[str, object] = field(default_factory=dict)


@dataclass
class ExtractedEdge:
    id: str
    from_id: str
    to_id: str
    edge_type: str
    payload: dict[str, object] = field(default_factory=dict)


def entity_id(*parts: object) -> str:
    raw = "|".join(str(p) for p in parts)
    return hashlib.sha1(raw.encode("utf-8")).hexdigest()[:16]


def relative_path(root: Path, path: Path) -> str:
    try:
        return str(path.resolve().relative_to(root.resolve())).replace("\\", "/")
    except ValueError:
        return str(path)
