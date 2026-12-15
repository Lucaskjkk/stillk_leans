#!/usr/bin/env python3
"""Export stillk_contracts JSON Schema files."""

from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCHEMA_DIR = ROOT / "packages" / "shared-contracts" / "schemas"


def main() -> int:
    # Ensure workspace package is importable when run via uv from that package.
    sys.path.insert(0, str(ROOT / "packages" / "shared-contracts" / "src"))
    from stillk_contracts.schema_export import export_schemas

    SCHEMA_DIR.mkdir(parents=True, exist_ok=True)
    schemas = export_schemas()
    index: dict[str, str] = {}
    for name, schema in schemas.items():
        path = SCHEMA_DIR / f"{name}.json"
        path.write_text(json.dumps(schema, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        index[name] = path.name
    (SCHEMA_DIR / "index.json").write_text(
        json.dumps(index, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
    )
    print(f"Wrote {len(schemas)} schemas to {SCHEMA_DIR}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
