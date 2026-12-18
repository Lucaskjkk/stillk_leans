#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

export PATH="${HOME}/Library/pnpm/bin:${HOME}/.cargo/bin:${PATH:-}"

echo "==> Python: ruff"
uv run ruff check packages/shared-contracts/src engine/src services/cloud-api/app scripts/generate-schemas.py
uv run ruff format --check packages/shared-contracts/src engine/src services/cloud-api/app scripts/generate-schemas.py

echo "==> Python: pytest"
uv run pytest

echo "==> TypeScript: lint / typecheck / test"
pnpm -r --if-present lint
pnpm -r --if-present typecheck
pnpm -r --if-present test

echo "==> Rust: fmt / clippy / test (desktop)"
./scripts/build-engine-sidecar.sh --dev-shim
(
  cd apps/desktop/src-tauri
  cargo fmt --check
  cargo clippy --all-targets -- -D warnings
  cargo test
)

echo "==> all checks passed"
