# Stillk Lens — API and IPC Contracts

This document describes the **Engine JSON-RPC API** (local) and the reserved shape of the **Cloud REST API** (Etapa 8). Canonical types live in `packages/shared-contracts` (`stillk_contracts`).

## Engine JSON-RPC (stdio)

Transport: NDJSON over stdin/stdout. One JSON object per line.

### Request

```json
{"jsonrpc":"2.0","id":"1","method":"ping","params":{"message":"hello"}}
```

### Success response

```json
{"jsonrpc":"2.0","id":"1","result":{"message":"hello","engine_version":"0.1.0"}}
```

### Error response

```json
{"jsonrpc":"2.0","id":"1","error":{"code":-32601,"message":"Method not found","data":null}}
```

### Notification (no `id`)

```json
{"jsonrpc":"2.0","method":"progress","params":{"run_id":"...","percent":42,"message":"Parsing modules"}}
```

### Methods (foundation)

| Method | Params | Result | Status |
|--------|--------|--------|--------|
| `ping` | `{ "message"?: string }` | `{ "message": string, "engine_version": string }` | Implemented |
| `version` | `{}` | `{ "engine_version": string, "protocol_version": string }` | Implemented |

### Methods (reserved for later stages)

| Method | Purpose | Stage |
|--------|---------|-------|
| `detect_languages` | Language detection for a project root | 3 |
| `analyze_project` | Full/static analysis run | 3+ |
| `cancel` | Cancel an in-flight run | 3+ |
| `impact_query` | Change impact analysis | 7 |
| `fetch_db_schema` | Read-only PostgreSQL metadata | 4 |

## Domain contract groups

See Pydantic models in `stillk_contracts`:

- **Identity:** `ProjectRef`, `AnalysisRunId`, `EntityId`
- **Analysis:** `AnalyzeProjectRequest`, `AnalyzeProjectResult`, `LanguageDetection`
- **Domain:** `Symbol`, `Module`, `ImportEdge`, `DjangoModel`, `DbTable`, `DbColumn`, `CodeDbRef`
- **Graph:** `GraphNode`, `GraphEdge`, `GraphSnapshot`
- **Docs:** `DocEntity`, `Evidence`
- **Impact:** `ImpactQuery`, `ImpactReport`, `ImpactEdge`
- **Sync (reserved):** `SyncEnvelope`, `SyncArtifactKind`

## Cloud REST API (Etapa 8 — reserved)

Base path (planned): `/v1`

| Area | Examples |
|------|----------|
| Auth | `POST /v1/auth/...` |
| Organizations | `GET/POST /v1/organizations` |
| Workspaces | `GET/POST /v1/organizations/{org_id}/workspaces` |
| Projects | `GET/POST .../projects` |
| Sync | `POST /v1/sync/push`, `POST /v1/sync/pull` |
| Artifacts | graphs, docs, impact reports as structured JSON |

Foundation stub: `GET /health` → `{ "status": "ok" }` only.

All mutating and read APIs in production must enforce authentication and RBAC server-side with organization isolation.
