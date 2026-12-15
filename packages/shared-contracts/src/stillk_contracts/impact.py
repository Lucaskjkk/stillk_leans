"""Change impact analysis contracts."""

from __future__ import annotations

from pydantic import BaseModel, Field

from stillk_contracts.docs import Evidence
from stillk_contracts.identity import AnalysisRunId, EntityId


class ImpactQuery(BaseModel):
    """Query describing a contemplated change."""

    target_qualified_name: str
    change_kind: str = Field(description="e.g. field_change, rename, delete")
    run_id: AnalysisRunId | None = None


class ImpactEdge(BaseModel):
    from_id: EntityId
    to_id: EntityId
    reason: str
    evidence: Evidence | None = None


class ImpactReport(BaseModel):
    query: ImpactQuery
    impacted_entity_ids: list[EntityId] = Field(default_factory=list)
    edges: list[ImpactEdge] = Field(default_factory=list)
    files: list[str] = Field(default_factory=list)
    summary: str | None = None
