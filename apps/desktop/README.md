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

Installers bundle a standalone `stillk-engine` sidecar (PyInstaller), so end users do not need Python/`uv`.

Local installer/app:

```bash
pnpm build:engine-sidecar   # or --dev-shim for local tauri dev
pnpm release:desktop
```

Artifacts land in `releases/<version>-<sha>-<os>-<arch>/`, with a `releases/latest-<os>-<arch>/` pointer.

Every `v*` tag (and manual `workflow_dispatch`) runs `.github/workflows/release-desktop.yml`, which builds:

- Windows: `.exe` (NSIS) + `.msi`
- Linux: `.AppImage` + `.deb`
- macOS: `.dmg` / `.app.zip` (arm64 + intel)

Artifacts are named `stillk-lens-<version>-<sha>-<platform>` and kept for 90 days. Tags `v*` publish a GitHub Release with the installers attached.
