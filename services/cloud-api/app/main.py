"""Minimal FastAPI stub for Cloud Workspace (Etapa 8 — alpha placeholders)."""

from __future__ import annotations

from fastapi import FastAPI

app = FastAPI(title="Stillk Lens Cloud API", version="0.1.0")


@app.get("/health")
def health() -> dict[str, str]:
    return {"status": "ok"}


@app.get("/v1/meta")
def meta() -> dict[str, object]:
    """Reserved cloud surface for the alpha — not wired to the desktop yet."""
    return {
        "product": "stillk-lens",
        "stage": "alpha-stub",
        "features": {
            "organizations": False,
            "workspaces": False,
            "selective_sync": False,
            "rbac": False,
        },
        "message": "Cloud collaboration arrives in Etapa 8; desktop remains local-first.",
    }
