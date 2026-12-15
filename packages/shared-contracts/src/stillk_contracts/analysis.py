"""Analysis request/response and RPC handshake types."""

from __future__ import annotations

from pydantic import BaseModel, Field

from stillk_contracts.graph import GraphSnapshot
from stillk_contracts.identity import AnalysisRunId, ProjectRef


class PingParams(BaseModel):
    message: str = "ping"


class PingResult(BaseModel):
    message: str
    engine_version: str


class VersionResult(BaseModel):
    engine_version: str
    protocol_version: str


class LanguageDetection(BaseModel):
    languages: list[str] = Field(default_factory=list)
    primary: str | None = None


class AnalyzeProjectRequest(BaseModel):
    project: ProjectRef
    include_paths: list[str] = Field(default_factory=list)
    exclude_paths: list[str] = Field(default_factory=list)
    run_id: AnalysisRunId | None = None


class AnalyzeProjectResult(BaseModel):
    run_id: AnalysisRunId
    languages: LanguageDetection
    graph: GraphSnapshot = Field(default_factory=GraphSnapshot)
    entity_count: int = 0
    edge_count: int = 0


class ProgressEvent(BaseModel):
    run_id: str
    percent: float | None = Field(default=None, ge=0, le=100)
    message: str | None = None
