# Stillk Lens — Architecture

## Overview

Stillk Lens uses four layers:

1. **Desktop Application** (Tauri 2 + React)
2. **Analysis Engine** (Python, independent process)
3. **Local Storage** (SQLite, owned by Desktop)
4. **Cloud Workspace** (FastAPI + PostgreSQL, Etapa 8+)

```text
┌─────────────────────────────────────────────────────────┐
│  React UI (TypeScript)                                   │
│  invoke / events                                         │
└──────────────────────────┬──────────────────────────────┘
                           │
┌──────────────────────────▼──────────────────────────────┐
│  Tauri / Rust                                            │
│  • sidecar lifecycle  • path sanitize  • SQLite          │
│  • keychain secrets   • sync outbox (future)             │
└──────────────────────────┬──────────────────────────────┘
                           │ JSON-RPC 2.0 over stdio (NDJSON)
┌──────────────────────────▼──────────────────────────────┐
│  stillk_engine (Python sidecar / CLI)                    │
│  analyzers • connectors • graph • documentation          │
└─────────────────────────────────────────────────────────┘

Shared: packages/shared-contracts (Pydantic → JSON Schema → TS)
Cloud (future): services/cloud-api imports same Python contracts
```

## Separation of responsibilities

| Component | Owns | Must not |
|-----------|------|----------|
| Desktop UI | Presentation, UX | Parsing, SQL against analyzed DBs, business analysis |
| Desktop Rust | Process lifecycle, FS dialogs, SQLite, secret refs, IPC | Analysis algorithms |
| Engine | Static analysis, DB metadata read, graph/docs/impact payloads | SQLite of the app, Cloud HTTP, executing target code |
| Cloud API | Auth, RBAC, multi-tenant storage, sync APIs | Running analysis on customer source by default |
| shared-contracts | Canonical request/response/domain shapes | Runtime side effects |

## Tauri ↔ Engine communication

**Decision:** Python Engine as a **sidecar** managed by Rust. Protocol: **JSON-RPC 2.0 over stdin/stdout** (one JSON object per line).

- Human CLI: `stillk-engine version`, `stillk-engine rpc`
- Methods (foundation): `ping`, later `analyze_project`, `cancel`, etc.
- Progress: JSON-RPC notifications (`progress`)
- Cancel: RPC `cancel` with run id; process kill as last resort on app quit

Rust responsibilities:

- Spawn/health/timeouts/kill on quit
- Sanitize paths (must remain under project root)
- Never forward `.env` contents or secrets beyond connection refs / allowlists

Packaging of the sidecar binary/venv is detailed in Etapa 2.

## Shared contracts

Canonical source: Python package `stillk_contracts` under `packages/shared-contracts`.

- Pydantic v2 models
- Export JSON Schema via `scripts/generate-schemas.py`
- Generate TypeScript types for the desktop app via `scripts/generate-types.mjs`
- Cloud API (Etapa 8) depends on the same Python package

Provenance for statements: `fact` | `inferred` | `ai`. Structural facts should carry `Evidence` (path + line range + optional snippet hash).

## Local storage (SQLite)

Owned **only** by Desktop (Rust). Engine returns serialized results; Desktop persists.

Conceptual tables:

- `projects`, `analysis_runs`, `entities`, `edges`, `documents`
- `db_connections` (DSN stored as OS keychain ref, not plaintext)
- `db_schema_snapshots`, `impact_reports`
- `sync_outbox` (schema present early; unused until Etapa 8)
- `settings`

Migrations live under `apps/desktop/src-tauri/migrations/`.

## Future sync (design only)

Outbox + selective sync:

1. User authorizes project and artifact kinds (`graph`, `docs`, `impact`, `metadata`) — not `source_code` by default
2. Desktop writes structured artifacts to `sync_outbox`
3. Cloud validates org/workspace RBAC; every row scoped by `organization_id`
4. Idempotent push/pull on `(artifact_id, version)`

## Monorepo layout

```text
apps/desktop/           Tauri + React
engine/                 stillk_engine
services/cloud-api/     FastAPI (stub in foundation)
packages/shared-contracts/
docs/
scripts/
.github/workflows/
```

## Non-goals for foundation

- Product analyzers, graph UI, Postgres connector, project CRUD UI
- Real cloud auth, multi-tenancy enforcement, or sync runtime
- AI / RAG / embeddings
