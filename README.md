# Stillk Lens

Desktop-first, local-first software intelligence platform. Analyzes applications and turns structure into searchable documentation, dependency graphs, and change-impact insights. Cloud collaboration is optional (Etapa 8).

## Repository layout

```text
apps/desktop/                 Tauri 2 + React + TypeScript
engine/                       Python analysis engine (stillk_engine)
packages/shared-contracts/    Canonical Pydantic contracts + schemas
services/cloud-api/           FastAPI stub (Cloud Workspace)
docs/                         Architecture and product docs
scripts/                      Bootstrap, codegen, checks
```

## Prerequisites

- Node.js 20+
- [pnpm](https://pnpm.io) 9+
- [uv](https://github.com/astral-sh/uv)
- Rust stable + Cargo (for Tauri)
- Python 3.12+ (managed via uv)

## Bootstrap

```bash
export PATH="$HOME/Library/pnpm/bin:$HOME/.cargo/bin:$PATH"
./scripts/bootstrap.sh
```

## Common commands

```bash
./scripts/check-all.sh          # lint, typecheck, tests
./scripts/generate-schemas.py   # export JSON Schema from Pydantic
./scripts/generate-types.mjs    # generate TypeScript contracts

pnpm --filter @stillk/desktop dev
pnpm release:desktop          # build + save installer under releases/
uv run --directory engine stillk-engine version
uv run --directory engine stillk-engine rpc   # JSON-RPC over stdio
```

Tag `v*` (or run the Release Desktop workflow) builds Windows (`.exe`/`.msi`), Linux (`.AppImage`/`.deb`) and macOS (`.dmg`/`.app`) with a bundled engine sidecar, publishes a GitHub Release (including updater `latest.json`), and keeps Actions artifacts for 90 days. Installed apps update in-place via Tauri updater — see [apps/desktop/README.md](apps/desktop/README.md#auto-updates-windows--macos--linux).

## Documentation

- [Master plan](docs/MASTER_PLAN.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Roadmap](docs/ROADMAP.md)
- [Security](docs/SECURITY.md)
- [API / IPC](docs/API.md)

## License

[MIT](LICENSE) © 2026 Lucas Balduino
