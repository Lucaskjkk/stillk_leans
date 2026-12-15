# @stillk/desktop

Stillk Lens desktop shell (Tauri 2 + React + TypeScript).

## Development

From the monorepo root (after `./scripts/bootstrap.sh`):

```bash
pnpm --filter @stillk/desktop tauri dev
```

The foundation UI can ping the Python engine sidecar (`engine_ping` → JSON-RPC `ping` over stdio).

Override the engine binary with `STILLK_ENGINE_BIN` if needed. By default Rust runs:

```bash
uv run --directory <repo>/engine stillk-engine rpc
```
