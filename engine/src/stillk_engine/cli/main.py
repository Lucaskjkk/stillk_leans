"""stillk-engine CLI."""

from __future__ import annotations

import argparse
import json
import sys

from stillk_contracts import PROTOCOL_VERSION
from stillk_engine import __version__
from stillk_engine.cli.rpc import serve_rpc


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="stillk-engine",
        description="Stillk Lens analysis engine",
    )
    sub = parser.add_subparsers(dest="command", required=True)

    sub.add_parser("version", help="Print engine and protocol versions as JSON")
    sub.add_parser("rpc", help="Serve JSON-RPC 2.0 over stdin/stdout (NDJSON)")
    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)

    if args.command == "version":
        payload = {
            "engine_version": __version__,
            "protocol_version": PROTOCOL_VERSION,
        }
        sys.stdout.write(json.dumps(payload) + "\n")
        return 0

    if args.command == "rpc":
        return serve_rpc()

    parser.error(f"Unknown command: {args.command}")
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
