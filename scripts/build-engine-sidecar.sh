#!/usr/bin/env bash
# Build a standalone stillk-engine binary for Tauri externalBin.
# Usage:
#   ./scripts/build-engine-sidecar.sh [target-triple]
#   ./scripts/build-engine-sidecar.sh --dev-shim [target-triple]
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

export PATH="${HOME}/Library/pnpm/bin:${HOME}/.cargo/bin:${PATH:-}"

DEV_SHIM=0
if [[ "${1:-}" == "--dev-shim" ]]; then
  DEV_SHIM=1
  shift
fi

TRIPLE="${1:-}"
if [[ -z "$TRIPLE" ]]; then
  TRIPLE="$(rustc -vV | sed -n 's/^host: //p')"
fi
if [[ -z "$TRIPLE" ]]; then
  echo "error: could not determine Rust target triple" >&2
  exit 1
fi

BIN_DIR="${ROOT}/apps/desktop/src-tauri/binaries"
mkdir -p "$BIN_DIR"

EXT=""
case "$TRIPLE" in
  *-windows-*|*-windows) EXT=".exe" ;;
esac

OUT_NAME="stillk-engine-${TRIPLE}${EXT}"
OUT_PATH="${BIN_DIR}/${OUT_NAME}"

echo "==> Engine sidecar for ${TRIPLE}"
echo "    output: ${OUT_PATH}"

if [[ "$DEV_SHIM" -eq 1 ]]; then
  if [[ -n "$EXT" ]]; then
    echo "error: --dev-shim is only for Unix local development" >&2
    exit 1
  fi
  cat > "$OUT_PATH" <<EOF
#!/usr/bin/env bash
set -euo pipefail
exec uv run --directory "${ROOT}/engine" stillk-engine "\$@"
EOF
  chmod +x "$OUT_PATH"
  echo "Wrote dev shim ${OUT_PATH}"
  exit 0
fi

uv sync --all-packages --extra packaging

WORK="${ROOT}/engine/build/sidecar"
rm -rf "$WORK"
mkdir -p "$WORK"

# One-file binary so Tauri can treat it as a single externalBin entry.
uv run --directory engine --extra packaging pyinstaller \
  --noconfirm \
  --clean \
  --onefile \
  --name "stillk-engine" \
  --distpath "$WORK/dist" \
  --workpath "$WORK/work" \
  --specpath "$WORK" \
  --paths "${ROOT}/packages/shared-contracts/src" \
  --paths "${ROOT}/engine/src" \
  --hidden-import stillk_contracts \
  --hidden-import stillk_engine \
  --hidden-import stillk_engine.cli.main \
  --hidden-import stillk_engine.cli.rpc \
  --hidden-import psycopg \
  --hidden-import psycopg_binary \
  --collect-all stillk_contracts \
  --collect-all stillk_engine \
  --collect-all pydantic \
  --collect-all psycopg \
  "${ROOT}/engine/src/stillk_engine/cli/main.py"

BUILT="$WORK/dist/stillk-engine${EXT}"
if [[ ! -f "$BUILT" ]]; then
  echo "error: PyInstaller did not produce ${BUILT}" >&2
  exit 1
fi

cp "$BUILT" "$OUT_PATH"
chmod +x "$OUT_PATH" 2>/dev/null || true

echo "==> Verifying sidecar"
"$OUT_PATH" version

echo "Saved ${OUT_PATH}"
