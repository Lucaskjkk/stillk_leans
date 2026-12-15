"""Core domain entities extracted from code and databases."""

from __future__ import annotations

from pydantic import BaseModel, Field

from stillk_contracts.docs import Evidence
from stillk_contracts.identity import EntityId


class Symbol(BaseModel):
    """Function, method, class, or similar code symbol."""

    id: EntityId
    kind: str = Field(description="e.g. function, class, method, variable")
    name: str
    qualified_name: str
    language: str
    evidence: Evidence | None = None


class Module(BaseModel):
    """Source module / file unit."""

    id: EntityId
    path: str
    language: str
    symbols: list[EntityId] = Field(default_factory=list)


class ImportEdge(BaseModel):
    """Import / dependency edge between modules or symbols."""

    id: EntityId
    from_id: EntityId
    to_id: EntityId
    import_name: str | None = None
    evidence: Evidence | None = None


class DjangoModel(BaseModel):
    """Django model metadata (populated in later stages)."""

    id: EntityId
    name: str
    app_label: str | None = None
    db_table: str | None = None
    fields: list[str] = Field(default_factory=list)
    evidence: Evidence | None = None


class DbColumn(BaseModel):
    """Database column metadata."""

    name: str
    data_type: str
    is_nullable: bool = True
    is_primary_key: bool = False


class DbTable(BaseModel):
    """Database table metadata."""

    id: EntityId
    schema_name: str = "public"
    name: str
    columns: list[DbColumn] = Field(default_factory=list)
    foreign_keys: list[str] = Field(default_factory=list)


class CodeDbRef(BaseModel):
    """Link between a code entity and a database object."""

    id: EntityId
    code_entity_id: EntityId
    db_table: str
    db_column: str | None = None
    evidence: Evidence | None = None
