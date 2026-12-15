# stillk-cloud-api

Cloud Workspace backend (Etapa 8). Foundation ships a health-check stub only.

```bash
uv run --directory services/cloud-api uvicorn app.main:app --reload --port 8080
curl http://127.0.0.1:8080/health
```

Will reuse `stillk-contracts` for sync envelopes and shared domain models. Multi-tenancy and RBAC are required before any real data APIs.
