#!/usr/bin/env bash
# Build Stillk Lens and archive the installer/binary under releases/.
# Usage: ./scripts/release-desktop.sh [--skip-build]
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

export PATH="${HOME}/Library/pnpm/bin:${HOME}/.cargo/bin:${PATH}"

SKIP_BUILD=0
if [[ "${1:-}" == "--skip-build" ]]; then
  SKIP_BUILD=1
fi

VERSION="$(python3 -c "import json; print(json.load(open('apps/desktop/src-tauri/tauri.conf.json'))['version'])")"
SHA="$(git rev-parse --short HEAD 2>/dev/null || echo local)"
OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH="$(uname -m)"
STAMP="${VERSION}-${SHA}-${OS}-${ARCH}"
OUT_DIR="${ROOT}/releases/${STAMP}"

echo "==> Stillk Lens release ${STAMP}"

if [[ "$SKIP_BUILD" -eq 0 ]]; then
  if command -v uv >/dev/null 2>&1; then
    uv sync --all-packages --dev
    uv run --directory packages/shared-contracts python ../../scripts/generate-schemas.py
  fi
  pnpm install
  node scripts/generate-types.mjs
  ./scripts/build-engine-sidecar.sh
  pnpm --filter @stillk/desktop tauri build
fi

TARGET_ROOT="${CARGO_TARGET_DIR:-${ROOT}/apps/desktop/src-tauri/target}"
BUNDLE="${TARGET_ROOT}/release/bundle"
if [[ ! -d "$BUNDLE" ]]; then
  # Cross-target builds (or redirected CARGO_TARGET_DIR) may nest under a triple.
  BUNDLE="$(find "$TARGET_ROOT" -type d -path '*/release/bundle' 2>/dev/null | head -n 1 || true)"
fi
if [[ -z "${BUNDLE}" || ! -d "$BUNDLE" ]]; then
  echo "Bundle not found under ${TARGET_ROOT}" >&2
  echo "Run without --skip-build, or build first with: pnpm --filter @stillk/desktop tauri build" >&2
  exit 1
fi

echo "Using bundle: ${BUNDLE}"
rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR"

if [[ -z "${TAURI_SIGNING_PRIVATE_KEY:-}" ]]; then
  echo "NOTE: TAURI_SIGNING_PRIVATE_KEY not set — updater .sig artifacts will not be produced." >&2
  echo "      export TAURI_SIGNING_PRIVATE_KEY=\"\$HOME/.tauri/stillk-lens.key\"" >&2
fi

copied=0
while IFS= read -r -d '' file; do
  cp -R "$file" "$OUT_DIR/"
  copied=$((copied + 1))
done < <(find "$BUNDLE" \( \
  -type f \( \
    -name '*.dmg' -o -name '*.exe' -o -name '*.msi' -o -name '*.AppImage' -o \
    -name '*.deb' -o -name '*.sig' -o -name '*.app.tar.gz' \
  \) \
  -o -type d -name '*.app' \
\) -print0 2>/dev/null)

if [[ "$copied" -eq 0 ]]; then
  echo "No installer/app found under $BUNDLE" >&2
  find "$BUNDLE" -maxdepth 3 -print >&2 || true
  exit 1
fi

# Stable "latest" pointer for the current machine
LATEST="${ROOT}/releases/latest-${OS}-${ARCH}"
rm -rf "$LATEST"
mkdir -p "$LATEST"
cp -R "$OUT_DIR"/. "$LATEST/"

cat > "${OUT_DIR}/BUILD.txt" <<EOF
product=Stillk Lens
version=${VERSION}
commit=${SHA}
platform=${OS}-${ARCH}
built_at=$(date -u +"%Y-%m-%dT%H:%M:%SZ")
EOF
cp "${OUT_DIR}/BUILD.txt" "${LATEST}/BUILD.txt"

echo ""
echo "Saved:"
echo "  ${OUT_DIR}"
echo "  ${LATEST}"
ls -la "$OUT_DIR"
