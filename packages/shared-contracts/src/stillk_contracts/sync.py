"""Reserved sync contracts for future Cloud Workspace (Etapa 8)."""

from __future__ import annotations

from enum import StrEnum

from pydantic import BaseModel, Field


class SyncArtifactKind(StrEnum):
    METADATA = "metadata"
    GRAPH = "graph"
    DOCS = "docs"
    IMPACT = "impact"
    SOURCE_CODE = "source_code"


class SyncEnvelope(BaseModel):
    """Outbox / sync payload envelope (not implemented in foundation)."""

    artifact_id: str
    version: int = Field(ge=1)
    kind: SyncArtifactKind
    organization_id: str
    workspace_id: str
    project_id: str
    payload: dict[str, object] = Field(default_factory=dict)
