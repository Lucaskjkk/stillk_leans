# Stillk Lens — Security

## Threat model (summary)

Stillk Lens analyzes repositories that may contain confidential business code and credentials. Primary threats:

1. Accidental execution of analyzed application code
2. Leakage of secrets (`.env`, keys, tokens) to disk logs, sync, or AI providers
3. Over-privileged database access when connecting to PostgreSQL
4. Abuse of the local Engine process (network bind, path traversal)
5. Cloud multi-tenant data bleed (Etapa 8+)
6. Over-trusted UI-only permission checks

## Controls

### Analysis safety

- Never execute analyzed application code
- Use static analysis only (AST, Tree-sitter, file reads)
- Do not load `.env` files into the Engine process environment
- Do not run scripts found in the target repository
- Honor user exclusion patterns
- Support canceling any long-running analysis
- Limit CPU/memory where practical (Etapa 2+)

### Default deny list (files / paths)

Engine and Desktop must treat these as excluded unless the user explicitly overrides (overrides must be deliberate and logged locally):

- `.env`, `.env.*`
- `*.pem`, `*.key`, `*.p12`, `*.pfx`
- `**/secrets/**`, `**/credentials/**`
- OS keychain / credential stores
- Common secret filenames (`id_rsa`, `service-account*.json`, etc.)

### PostgreSQL connector

- Prefer least-privilege, **read-only** database roles
- Store DSNs / passwords in the OS keychain; SQLite holds only a reference id
- Engine must not issue DDL/DML writes
- Connections are project-scoped and user-initiated

### Sidecar / IPC

- Communicate over stdio only (no listening TCP port for the Engine in MVP)
- Validate that analysis roots stay within the selected project directory
- Kill sidecar on application quit
- Timeouts on RPC calls

### Sync and cloud (Etapa 8+)

- Source code is **not** synced by default
- Selective artifact kinds only after explicit authorization
- Authentication required; RBAC enforced on the server for every operation
- Multi-tenant isolation via `organization_id` (and workspace/project scopes)
- TLS in transit; encryption at rest for managed databases
- Activity audit for sensitive actions; access revocation
- Retention and deletion policies documented and enforceable
- Never rely on UI permissions alone

### AI (Etapa 9+)

- No sending source to AI models without explicit user consent
- Mark provenance (`fact` | `inferred` | `ai`)
- Prefer citing local evidence over unconstrained generation

## Security checklist for contributors

- [ ] Change does not execute target project code
- [ ] Change does not read or sync `.env` / secrets by default
- [ ] New network surface is justified and documented
- [ ] Cloud endpoints validate authz server-side
- [ ] Tests cover deny-list / path boundary behavior where applicable
