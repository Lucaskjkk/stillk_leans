"""JSON-RPC 2.0 server over stdin/stdout (NDJSON)."""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Any, TextIO

from stillk_contracts import PROTOCOL_VERSION, PingParams, PingResult, VersionResult
from stillk_engine import __version__
from stillk_engine.application.analyze import analyze_project
from stillk_engine.application.impact import impact_query
from stillk_engine.connectors.postgres import fetch_db_schema, link_code_to_db
from stillk_engine.core.fs import detect_languages, ensure_within_root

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
    raw = params if isinstance(params, dict) else {}

    if method == "ping":
        ping = PingParams.model_validate(raw)
        return PingResult(message=ping.message, engine_version=__version__).model_dump()

    if method == "version":
        return VersionResult(
            engine_version=__version__,
            protocol_version=PROTOCOL_VERSION,
        ).model_dump()

    if method == "detect_languages":
        root = str(raw.get("root_path") or "")
        path = ensure_within_root(Path(root), Path(root))
        return detect_languages(path)

    if method == "analyze_project":
        root = str(raw.get("root_path") or "")
        exclude = raw.get("exclude_paths") or []
        if not isinstance(exclude, list):
            exclude = []
        result = analyze_project(root, exclude_paths=[str(x) for x in exclude])
        dsn = raw.get("postgres_dsn")
        if isinstance(dsn, str) and dsn.strip():
            schema = str(raw.get("postgres_schema") or "public")
            db = fetch_db_schema(dsn.strip(), schema=schema)
            result["db_schema"] = db
            refs = link_code_to_db(
                list(result.get("entities") or []),  # type: ignore[arg-type]
                list(db.get("tables") or []),  # type: ignore[arg-type]
            )
            result["code_db_refs"] = refs
            # merge db entities/edges into graph-ish payload
            ents = list(result.get("entities") or [])
            ents.extend(db.get("entities") or [])
            result["entities"] = ents
            edgs = list(result.get("edges") or [])
            edgs.extend(db.get("edges") or [])
            result["edges"] = edgs
            # add references_table edges
            for ref in refs:
                edgs.append(
                    {
                        "id": ref["id"],
                        "from_id": ref["code_entity_id"],
                        "to_id": next(
                            (
                                t["id"]
                                for t in db.get("tables") or []
                                if t.get("name") == ref.get("db_table")
                            ),
                            ref["id"],
                        ),
                        "edge_type": "references_table",
                        "payload": ref,
                    }
                )
            from stillk_engine.analyzers.python_ast import ExtractedEdge, ExtractedEntity
            from stillk_engine.graph.builder import build_graph

            rebuilt_entities = [
                ExtractedEntity(
                    id=str(e["id"]),
                    kind=str(e["kind"]),
                    name=str(e["name"]),
                    qualified_name=str(e["qualified_name"]),
                    file_path=str(e.get("file_path") or ""),
                    line_start=int(e.get("line_start") or 1),
                    line_end=int(e.get("line_end") or 1),
                    language=str(e.get("language") or "python"),
                    payload=dict(e.get("payload") or {}),
                )
                for e in ents
                if isinstance(e, dict)
            ]
            rebuilt_edges = [
                ExtractedEdge(
                    id=str(e["id"]),
                    from_id=str(e["from_id"]),
                    to_id=str(e["to_id"]),
                    edge_type=str(e["edge_type"]),
                    payload=dict(e.get("payload") or {}),
                )
                for e in edgs
                if isinstance(e, dict)
            ]
            result["graph"] = build_graph(rebuilt_entities, rebuilt_edges)
        return result

    if method == "impact_query":
        target = str(raw.get("target_qualified_name") or "")
        if not target:
            raise JsonRpcError(-32602, "target_qualified_name is required")
        analysis = raw.get("analysis") if isinstance(raw.get("analysis"), dict) else None
        root = raw.get("root_path")
        return impact_query(
            root_path=str(root) if root else None,
            target_qualified_name=target,
            change_kind=str(raw.get("change_kind") or "field_change"),
            analysis=analysis,
        )

    if method == "fetch_db_schema":
        dsn = str(raw.get("postgres_dsn") or "")
        if not dsn:
            raise JsonRpcError(-32602, "postgres_dsn is required")
        schema = str(raw.get("postgres_schema") or "public")
        return fetch_db_schema(dsn, schema=schema)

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
    except Exception as exc:  # noqa: BLE001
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
    inp = stdin or sys.stdin
    out = stdout or sys.stdout
    for line in inp:
        response = process_line(line)
        if response is not None:
            _write(response, out)
    return 0
