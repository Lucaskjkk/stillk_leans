"""Stillk Lens shared contracts."""

from stillk_contracts.analysis import (
    AnalyzeProjectRequest,
    AnalyzeProjectResult,
    LanguageDetection,
    PingParams,
    PingResult,
    ProgressEvent,
    VersionResult,
)
from stillk_contracts.docs import DocEntity, Evidence, Provenance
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
from stillk_contracts.sync import SyncArtifactKind, SyncEnvelope

__all__ = [
    "AnalysisRunId",
    "AnalyzeProjectRequest",
    "AnalyzeProjectResult",
    "CodeDbRef",
    "DbColumn",
    "DbTable",
    "DjangoModel",
    "DocEntity",
    "EntityId",
    "Evidence",
    "GraphEdge",
    "GraphNode",
    "GraphSnapshot",
    "ImpactEdge",
    "ImpactQuery",
    "ImpactReport",
    "ImportEdge",
    "LanguageDetection",
    "Module",
    "PingParams",
    "PingResult",
    "ProgressEvent",
    "ProjectRef",
    "Provenance",
    "Symbol",
    "SyncArtifactKind",
    "SyncEnvelope",
    "VersionResult",
]

PROTOCOL_VERSION = "0.1.0"
ENGINE_CONTRACT_VERSION = "0.1.0"
