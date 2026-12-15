/* eslint-disable */
/** AUTO-GENERATED from packages/shared-contracts/schemas — do not edit. */
export type Provenance = "fact" | "inferred" | "ai";
export type SyncArtifactKind = "metadata" | "graph" | "docs" | "impact" | "source_code";

export interface AnalysisRunId {
  /** Opaque run id */
  value: string;
}

export interface AnalyzeProjectRequest {
  exclude_paths?: Array<string>;
  include_paths?: Array<string>;
  project: ProjectRef;
  run_id?: AnalysisRunId | null;
}

export interface AnalyzeProjectResult {
  edge_count?: number;
  entity_count?: number;
  graph?: GraphSnapshot;
  languages: LanguageDetection;
  run_id: AnalysisRunId;
}

export interface CodeDbRef {
  code_entity_id: EntityId;
  db_column?: string | null;
  db_table: string;
  evidence?: Evidence | null;
  id: EntityId;
}

export interface DbColumn {
  data_type: string;
  is_nullable?: boolean;
  is_primary_key?: boolean;
  name: string;
}

export interface DbTable {
  columns?: Array<DbColumn>;
  foreign_keys?: Array<string>;
  id: EntityId;
  name: string;
  schema_name?: string;
}

export interface DjangoModel {
  app_label?: string | null;
  db_table?: string | null;
  evidence?: Evidence | null;
  fields?: Array<string>;
  id: EntityId;
  name: string;
}

export interface DocEntity {
  body_json?: Record<string, unknown>;
  consumers?: Array<string>;
  dependencies?: Array<string>;
  entity_id: EntityId;
  evidence?: Array<Evidence>;
  inputs?: Array<string>;
  outputs?: Array<string>;
  provenance?: Provenance;
  responsibility?: string | null;
  summary?: string | null;
  title: string;
  validations?: Array<string>;
}

export interface EntityId {
  /** Opaque entity id */
  value: string;
}

export interface Evidence {
  line_end: number;
  line_start: number;
  /** Path relative to project root */
  path: string;
  /** Optional hash of the evidenced snippet for integrity checks */
  snippet_hash?: string | null;
}

export interface GraphEdge {
  edge_type: string;
  from_id: EntityId;
  id: EntityId;
  payload?: Record<string, unknown>;
  to_id: EntityId;
}

export interface GraphNode {
  id: EntityId;
  kind: string;
  label: string;
  /** e.g. frontend, backend, database */
  layer?: string | null;
  payload?: Record<string, unknown>;
}

export interface GraphSnapshot {
  edges?: Array<GraphEdge>;
  nodes?: Array<GraphNode>;
}

export interface ImpactEdge {
  evidence?: Evidence | null;
  from_id: EntityId;
  reason: string;
  to_id: EntityId;
}

export interface ImpactQuery {
  /** e.g. field_change, rename, delete */
  change_kind: string;
  run_id?: AnalysisRunId | null;
  target_qualified_name: string;
}

export interface ImpactReport {
  edges?: Array<ImpactEdge>;
  files?: Array<string>;
  impacted_entity_ids?: Array<EntityId>;
  query: ImpactQuery;
  summary?: string | null;
}

export interface ImportEdge {
  evidence?: Evidence | null;
  from_id: EntityId;
  id: EntityId;
  import_name?: string | null;
  to_id: EntityId;
}

export interface LanguageDetection {
  languages?: Array<string>;
  primary?: string | null;
}

export interface Module {
  id: EntityId;
  language: string;
  path: string;
  symbols?: Array<EntityId>;
}

export interface PingParams {
  message?: string;
}

export interface PingResult {
  engine_version: string;
  message: string;
}

export interface ProgressEvent {
  message?: string | null;
  percent?: number | null;
  run_id: string;
}

export interface ProjectRef {
  /** Stable project identifier */
  id: string;
  /** Display name */
  name: string;
  /** Absolute local root path; omitted for cloud-only refs */
  root_path?: string | null;
}

export interface Symbol {
  evidence?: Evidence | null;
  id: EntityId;
  /** e.g. function, class, method, variable */
  kind: string;
  language: string;
  name: string;
  qualified_name: string;
}

export interface SyncEnvelope {
  artifact_id: string;
  kind: SyncArtifactKind;
  organization_id: string;
  payload?: Record<string, unknown>;
  project_id: string;
  version: number;
  workspace_id: string;
}

export interface VersionResult {
  engine_version: string;
  protocol_version: string;
}

