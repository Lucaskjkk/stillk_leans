"""Dependency graph contracts."""

from __future__ import annotations

from pydantic import BaseModel, Field

from stillk_contracts.identity import EntityId


class GraphNode(BaseModel):
    id: EntityId
    kind: str
    label: str
    layer: str | None = Field(
        default=None,
        description="e.g. frontend, backend, database",
    )
    payload: dict[str, object] = Field(default_factory=dict)


class GraphEdge(BaseModel):
    id: EntityId
    from_id: EntityId
    to_id: EntityId
    edge_type: str
    payload: dict[str, object] = Field(default_factory=dict)


class GraphSnapshot(BaseModel):
    nodes: list[GraphNode] = Field(default_factory=list)
    edges: list[GraphEdge] = Field(default_factory=list)
