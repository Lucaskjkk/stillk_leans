"""JSON-RPC 2.0 server over stdin/stdout (NDJSON)."""

from __future__ import annotations

import json
import sys
from typing import Any, TextIO

from stillk_contracts import PROTOCOL_VERSION, PingParams, PingResult, VersionResult
from stillk_engine import __version__

JsonDict = dict[str, Any]


class JsonRpcError(Exception):
    def __init__(self, code: int, message: str, data: Any = None) -> None:
        super().__init__(message)
        self.code = code
        self.message = message
        self.data = data


def _write(obj: JsonDict, out: TextIO) -> None:
    out.write(json.dumps(obj, separators=(",", ":"), ensure_ascii=False))
    out.write("\n")
    out.flush()


def handle_method(method: str, params: JsonDict | list[Any] | None) -> Any:
    if method == "ping":
        raw = params if isinstance(params, dict) else {}
        ping = PingParams.model_validate(raw)
        return PingResult(message=ping.message, engine_version=__version__).model_dump()
    if method == "version":
        return VersionResult(
            engine_version=__version__,
            protocol_version=PROTOCOL_VERSION,
        ).model_dump()
    raise JsonRpcError(-32601, f"Method not found: {method}")


def process_line(line: str) -> JsonDict | None:
    line = line.strip()
    if not line:
        return None
    try:
        request = json.loads(line)
    except json.JSONDecodeError as exc:
        return {
            "jsonrpc": "2.0",
            "id": None,
            "error": {"code": -32700, "message": "Parse error", "data": str(exc)},
        }

    if not isinstance(request, dict):
        return {
            "jsonrpc": "2.0",
            "id": None,
            "error": {"code": -32600, "message": "Invalid Request", "data": None},
        }

    req_id = request.get("id")
    method = request.get("method")
    params = request.get("params")

    # Notifications (no id) are ignored in foundation except we still validate method.
    is_notification = "id" not in request

    if request.get("jsonrpc") != "2.0" or not isinstance(method, str):
        if is_notification:
            return None
        return {
            "jsonrpc": "2.0",
            "id": req_id,
            "error": {"code": -32600, "message": "Invalid Request", "data": None},
        }

    try:
        result = handle_method(method, params if isinstance(params, (dict, list)) else {})
    except JsonRpcError as exc:
        if is_notification:
            return None
        return {
            "jsonrpc": "2.0",
            "id": req_id,
            "error": {"code": exc.code, "message": exc.message, "data": exc.data},
        }
    except Exception as exc:  # noqa: BLE001 — map unexpected errors to JSON-RPC
        if is_notification:
            return None
        return {
            "jsonrpc": "2.0",
            "id": req_id,
            "error": {"code": -32603, "message": "Internal error", "data": str(exc)},
        }

    if is_notification:
        return None
    return {"jsonrpc": "2.0", "id": req_id, "result": result}


def serve_rpc(stdin: TextIO | None = None, stdout: TextIO | None = None) -> int:
    """Read NDJSON requests from stdin until EOF."""
    inp = stdin or sys.stdin
    out = stdout or sys.stdout
    for line in inp:
        response = process_line(line)
        if response is not None:
            _write(response, out)
    return 0
