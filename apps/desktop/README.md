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

## Release builds

Local installer/app (macOS on this machine; Windows `.exe` comes from CI):

```bash
pnpm release:desktop
```

Artifacts land in `releases/<version>-<sha>-<os>-<arch>/`, with a `releases/latest-<os>-<arch>/` pointer.

Every push to `main` (and every `v*` tag) runs `.github/workflows/release-desktop.yml`, which builds Windows + macOS and uploads GitHub Actions artifacts named `stillk-lens-<version>-<sha>-<platform>` (kept 90 days). Tags also attach files to the GitHub Release.
