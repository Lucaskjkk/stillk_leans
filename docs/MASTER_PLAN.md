# Stillk Lens — Master Plan

## Product vision

Stillk Lens is a software intelligence platform that analyzes applications and turns code, databases, APIs, and dependencies into visual, searchable, documented knowledge.

It helps developers and teams understand:

- How an application works
- What each function, class, method, view, and endpoint does
- How frontend, backend, and database relate
- What parts of the system a change will affect
- How architecture evolves over time
- How to share that knowledge with teammates

The product works for individuals and teams.

## Five pillars

1. **Architecture Intelligence** — map frontend, backend, database, APIs, modules, and relationships; interactive architecture views.
2. **Documentation Intelligence** — structural docs for functions, classes, Django models/views/serializers, React components, tables, with verifiable code evidence.
3. **Change Impact Analysis** — before changing something (for example `Produto.preco`), show likely impacts across models, views, React, SQL, and integrations.
4. **Data Intelligence** — PostgreSQL metadata (read-only by default), table/column/FK mapping, code↔database references.
5. **Collaborative Workspace** — organizations, shared projects, docs, graphs, impact history, comments, RBAC (Cloud, post-MVP).

## Architecture posture

**Desktop-first, Local-first, Cloud-enabled.**

| Layer | Tech | Role |
|-------|------|------|
| Desktop | Tauri 2, Rust, React, TypeScript, Vite, Tailwind, shadcn/ui, XYFlow | UI, local projects, graphs, docs, connections, optional cloud sync |
| Analysis Engine | Python, AST, Tree-sitter, Pydantic, Pytest, Pyright, Ruff, uv | Static analysis, graph, docs, impact; runs independently of the UI |
| Local Storage | SQLite (owned by Desktop/Rust) | Projects, analysis results, graph, docs, history, sync outbox |
| Cloud Workspace | FastAPI + managed PostgreSQL | Multi-tenant orgs, workspaces, RBAC, selective sync (Etapa 8) |

Hard rules:

- Essential features must work offline.
- Source code, secrets, and `.env` stay local by default.
- Engine never executes analyzed application code.
- Cloud is not required for MVP (Etapas 1–7).

## Sync principle

**Stay local by default:** full source, private files, env vars, credentials, user exclusions.

**May sync when authorized:** project metadata, dependency graphs, technical docs, file/line references, analysis results, team notes.

Source sync is a separate, explicit opt-in feature.

## Engineering principles

1. Modular architecture and clear separation of responsibilities
2. No coupling between UI, Engine, and Cloud API beyond shared contracts
3. No unnecessary complexity (no Redis/Celery/K8s in MVP without justification)
4. Clear contracts between components
5. Tests for critical paths; document architectural decisions
6. Cancelable local analysis; resource limits
7. Do not advance roadmap stages without explicit scope approval

## MVP (first useful desktop release)

Local projects, language detection, Python/Django analysis, read-only PostgreSQL connector, code↔DB refs, interactive dependency graph, search, structural docs with evidence, change impact, SQLite persistence — no cloud dependency.

## Roadmap summary

1. Foundation (this stage)
2. Desktop shell and persistence
3. Analysis Engine (Python)
4. Database Intelligence
5. Documentation Intelligence
6. Dependency Graph
7. Change Impact Analysis
8. Cloud Workspace
9. Advanced intelligence (JS/TS, OpenAPI, GitHub, AI explanations, MCP, IDEs)

See [ROADMAP.md](ROADMAP.md) for detail.
