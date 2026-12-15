"""Minimal FastAPI stub for foundation."""

from __future__ import annotations

from fastapi import FastAPI

app = FastAPI(title="Stillk Lens Cloud API", version="0.1.0")


@app.get("/health")
def health() -> dict[str, str]:
    return {"status": "ok"}
