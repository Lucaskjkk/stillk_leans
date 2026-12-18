#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

export PATH="${HOME}/Library/pnpm/bin:${HOME}/.cargo/bin:${PATH:-}"

echo "==> Stillk Lens bootstrap"
echo "    root: $ROOT"

if ! command -v pnpm >/dev/null 2>&1; then
  echo "error: pnpm not found. Install from https://pnpm.io/installation" >&2
  exit 1
fi
if ! command -v uv >/dev/null 2>&1; then
  echo "error: uv not found. Install from https://docs.astral.sh/uv/" >&2
  exit 1
fi
if ! command -v cargo >/dev/null 2>&1; then
  echo "error: cargo/rust not found. Install from https://rustup.rs/" >&2
  exit 1
fi

echo "==> pnpm install"
pnpm install

echo "==> uv sync (Python workspace)"
uv sync --all-packages --dev

echo "==> generate contracts"
pnpm generate

echo "==> engine sidecar shim (for tauri externalBin during local dev)"
chmod +x scripts/build-engine-sidecar.sh
./scripts/build-engine-sidecar.sh --dev-shim || true

echo "==> bootstrap complete"
echo "    Desktop: pnpm --filter @stillk/desktop tauri dev"
echo "    Engine:  uv run --directory engine stillk-engine version"
echo "    Release: pnpm release:desktop"
echo "    Checks:  ./scripts/check-all.sh"
