# stillk-contracts

Canonical Pydantic v2 models shared by the Analysis Engine, Desktop (via generated TypeScript), and Cloud API.

```bash
# Export JSON Schema
uv run --directory packages/shared-contracts python ../../scripts/generate-schemas.py

# Generate TypeScript into apps/desktop/src/contracts
node scripts/generate-types.mjs
```
