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

## Auto-updates (Windows / macOS / Linux)

Installed apps check GitHub Releases on startup and can update in-place (no re-download of a new installer by the user).

### One-time signing setup

1. Generate a keypair (already created locally at `~/.tauri/stillk-lens.key` if you ran the setup):

```bash
pnpm --filter @stillk/desktop tauri signer generate -w ~/.tauri/stillk-lens.key
```

2. Put the **public** key in `src-tauri/tauri.conf.json` → `plugins.updater.pubkey` (already filled for this repo).
3. Add GitHub Actions secrets (repo → Settings → Secrets → Actions):
   - `TAURI_SIGNING_PRIVATE_KEY` — full contents of `~/.tauri/stillk-lens.key`
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` — only if the key was created with a password

Keep the private key offline/backed up. Losing it breaks updates for every install that already trusts this public key.

### How a release updates users

1. Bump `version` in `apps/desktop/src-tauri/tauri.conf.json` (and matching `package.json` / `Cargo.toml` if you keep them aligned).
2. Tag `vX.Y.Z` and push — CI builds signed installers, uploads them, and publishes `latest.json`.
3. Clients poll `…/releases/latest/download/latest.json`, download the platform bundle, verify the signature, install, and relaunch.

Manual check: **Configurações → Sistema → Verificar atualização**.

Local signed builds:

```bash
export TAURI_SIGNING_PRIVATE_KEY="$HOME/.tauri/stillk-lens.key"
pnpm release:desktop
```

> Updater downloads need publicly readable release assets. If the GitHub repo is private, host `latest.json` + signed bundles on a public CDN (or make the release assets public) and point `plugins.updater.endpoints` there.
