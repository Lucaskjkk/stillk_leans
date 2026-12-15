"""Documentation and evidence contracts."""

from __future__ import annotations

from enum import StrEnum

from pydantic import BaseModel, Field

from stillk_contracts.identity import EntityId


class Provenance(StrEnum):
    """How a statement was produced."""

    FACT = "fact"
    INFERRED = "inferred"
    AI = "ai"


class Evidence(BaseModel):
    """Verifiable pointer into source."""

    path: str = Field(description="Path relative to project root")
    line_start: int = Field(ge=1)
    line_end: int = Field(ge=1)
    snippet_hash: str | None = Field(
        default=None,
        description="Optional hash of the evidenced snippet for integrity checks",
    )


class DocEntity(BaseModel):
    """Structural documentation for one entity."""

    entity_id: EntityId
    title: str
    summary: str | None = None
    responsibility: str | None = None
    inputs: list[str] = Field(default_factory=list)
    outputs: list[str] = Field(default_factory=list)
    validations: list[str] = Field(default_factory=list)
    dependencies: list[str] = Field(default_factory=list)
    consumers: list[str] = Field(default_factory=list)
    evidence: list[Evidence] = Field(default_factory=list)
    provenance: Provenance = Provenance.FACT
    body_json: dict[str, object] = Field(default_factory=dict)
