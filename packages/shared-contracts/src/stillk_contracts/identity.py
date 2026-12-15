"""Identity and reference types."""

from __future__ import annotations

from pydantic import BaseModel, Field


class ProjectRef(BaseModel):
    """Reference to a local or cloud project."""

    id: str = Field(description="Stable project identifier")
    name: str = Field(description="Display name")
    root_path: str | None = Field(
        default=None,
        description="Absolute local root path; omitted for cloud-only refs",
    )


class AnalysisRunId(BaseModel):
    """Identifier for a single analysis run."""

    value: str = Field(description="Opaque run id")


class EntityId(BaseModel):
    """Identifier for a graph/doc entity within a run."""

    value: str = Field(description="Opaque entity id")
