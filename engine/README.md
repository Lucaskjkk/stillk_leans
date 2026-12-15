# stillk-engine

Independent Analysis Engine for Stillk Lens. Communicates with the Desktop via JSON-RPC 2.0 over stdio.

```bash
uv run --directory engine stillk-engine version
echo '{"jsonrpc":"2.0","id":"1","method":"ping","params":{"message":"hello"}}' \
  | uv run --directory engine stillk-engine rpc
```

Does not own SQLite or Cloud API access. Does not execute analyzed application code.
