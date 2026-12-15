# Stillk Lens — Roadmap

Each stage requires explicit scope approval before implementation. Do not auto-advance.

## Etapa 1 — Foundation (current)

- Monorepo scaffold
- Architecture and security docs
- Shared contracts (`stillk_contracts`)
- Tauri + React desktop skeleton
- Python Engine skeleton with JSON-RPC ping
- Cloud API stub
- Toolchains, tests, CI

## Etapa 2 — Desktop

- Main shell UI
- Local project management
- Directory / Git repo selection
- Tauri ↔ Python lifecycle (production packaging)
- SQLite persistence and migrations

## Etapa 3 — Analysis Engine

- Python parser (AST + Tree-sitter as needed)
- Extract functions, classes, imports
- Dependency structure
- Precision tests

## Etapa 4 — Database Intelligence

- Read-only PostgreSQL connector
- Tables, columns, keys, relationships
- Code ↔ database references

## Etapa 5 — Documentation Intelligence

- Structural docs for functions, classes, views, services, models, endpoints
- Verifiable evidence
- Documentation search

## Etapa 6 — Dependency Graph

- Node/edge model
- Interactive graph (XYFlow)
- Navigation and layer/type filters

## Etapa 7 — Change Impact Analysis

- Change identification
- Dependency tracing
- Impact reports and history

## Etapa 8 — Cloud Workspace

- FastAPI multi-tenant API
- Auth, orgs, members, RBAC
- Shared workspaces and projects
- Selective sync and versions
- Reuse `stillk_contracts`; no duplicated domain logic

## Etapa 9 — Advanced intelligence

- JavaScript / TypeScript support
- REST / OpenAPI
- GitHub and PR analysis
- Docker integration
- Observability
- AI explanations (complementary to deterministic analysis; evidence required)
- MCP and IDE integrations

## AI policy

AI complements deterministic analysis; it does not replace it. Distinguish facts, identified relationships, semantic inferences, and AI explanations. Do not add RAG/embeddings/vector DBs without demonstrated need; MVP uses metadata and textual search.
