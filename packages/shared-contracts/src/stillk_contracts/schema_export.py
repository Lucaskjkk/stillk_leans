"""Helpers to export JSON Schema for all public contract models."""

from __future__ import annotations

from typing import Any

from stillk_contracts.analysis import (
    AnalyzeProjectRequest,
    AnalyzeProjectResult,
    LanguageDetection,
    PingParams,
    PingResult,
    ProgressEvent,
    VersionResult,
)
from stillk_contracts.docs import DocEntity, Evidence
from stillk_contracts.domain import (
    CodeDbRef,
    DbColumn,
    DbTable,
    DjangoModel,
    ImportEdge,
    Module,
    Symbol,
)
from stillk_contracts.graph import GraphEdge, GraphNode, GraphSnapshot
from stillk_contracts.identity import AnalysisRunId, EntityId, ProjectRef
from stillk_contracts.impact import ImpactEdge, ImpactQuery, ImpactReport
from stillk_contracts.sync import SyncEnvelope

EXPORT_MODELS: dict[str, type] = {
    "ProjectRef": ProjectRef,
    "AnalysisRunId": AnalysisRunId,
    "EntityId": EntityId,
    "PingParams": PingParams,
    "PingResult": PingResult,
    "VersionResult": VersionResult,
    "LanguageDetection": LanguageDetection,
    "AnalyzeProjectRequest": AnalyzeProjectRequest,
    "AnalyzeProjectResult": AnalyzeProjectResult,
    "ProgressEvent": ProgressEvent,
    "Evidence": Evidence,
    "DocEntity": DocEntity,
    "Symbol": Symbol,
    "Module": Module,
    "ImportEdge": ImportEdge,
    "DjangoModel": DjangoModel,
    "DbColumn": DbColumn,
    "DbTable": DbTable,
    "CodeDbRef": CodeDbRef,
    "GraphNode": GraphNode,
    "GraphEdge": GraphEdge,
    "GraphSnapshot": GraphSnapshot,
    "ImpactQuery": ImpactQuery,
    "ImpactEdge": ImpactEdge,
    "ImpactReport": ImpactReport,
    "SyncEnvelope": SyncEnvelope,
}


def export_schemas() -> dict[str, Any]:
    """Return a mapping of model name → JSON Schema draft."""
    return {name: model.model_json_schema() for name, model in EXPORT_MODELS.items()}
