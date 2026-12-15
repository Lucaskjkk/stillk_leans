"""Read-only PostgreSQL metadata connector."""

from __future__ import annotations

import hashlib
from typing import Any
from urllib.parse import urlparse, urlunparse


def _eid(*parts: object) -> str:
    raw = "|".join(str(p) for p in parts)
    return hashlib.sha1(raw.encode("utf-8")).hexdigest()[:16]


def _force_readonly_dsn(dsn: str) -> str:
    """Append default transaction read-only when using libpq URI options."""
    if "options=" in dsn:
        return dsn
    sep = "&" if "?" in dsn else "?"
    return f"{dsn}{sep}options=-c%20default_transaction_read_only%3Don"


def fetch_db_schema(dsn: str, *, schema: str = "public") -> dict[str, Any]:
    try:
        import psycopg
    except ImportError as exc:  # pragma: no cover
        raise RuntimeError(
            "psycopg is not installed. Add the engine postgres extra to fetch schemas."
        ) from exc

    safe_dsn = _force_readonly_dsn(dsn)
    tables: list[dict[str, Any]] = []
    entities: list[dict[str, Any]] = []
    edges: list[dict[str, Any]] = []

    with psycopg.connect(safe_dsn, connect_timeout=8) as conn:
        conn.execute("SET default_transaction_read_only = on")
        with conn.cursor() as cur:
            cur.execute(
                """
                SELECT table_name
                FROM information_schema.tables
                WHERE table_schema = %s AND table_type = 'BASE TABLE'
                ORDER BY table_name
                """,
                (schema,),
            )
            table_names = [row[0] for row in cur.fetchall()]

            for table_name in table_names:
                cur.execute(
                    """
                    SELECT column_name, data_type, is_nullable,
                           CASE WHEN EXISTS (
                             SELECT 1 FROM information_schema.table_constraints tc
                             JOIN information_schema.key_column_usage kcu
                               ON tc.constraint_name = kcu.constraint_name
                              AND tc.table_schema = kcu.table_schema
                             WHERE tc.table_schema = %s
                               AND tc.table_name = %s
                               AND tc.constraint_type = 'PRIMARY KEY'
                               AND kcu.column_name = c.column_name
                           ) THEN true ELSE false END AS is_pk
                    FROM information_schema.columns c
                    WHERE table_schema = %s AND table_name = %s
                    ORDER BY ordinal_position
                    """,
                    (schema, table_name, schema, table_name),
                )
                columns = [
                    {
                        "name": r[0],
                        "data_type": r[1],
                        "is_nullable": r[2] == "YES",
                        "is_primary_key": bool(r[3]),
                    }
                    for r in cur.fetchall()
                ]

                cur.execute(
                    """
                    SELECT
                      kcu.column_name,
                      ccu.table_name AS foreign_table,
                      ccu.column_name AS foreign_column
                    FROM information_schema.table_constraints AS tc
                    JOIN information_schema.key_column_usage AS kcu
                      ON tc.constraint_name = kcu.constraint_name
                     AND tc.table_schema = kcu.table_schema
                    JOIN information_schema.constraint_column_usage AS ccu
                      ON ccu.constraint_name = tc.constraint_name
                     AND ccu.table_schema = tc.table_schema
                    WHERE tc.constraint_type = 'FOREIGN KEY'
                      AND tc.table_schema = %s
                      AND tc.table_name = %s
                    """,
                    (schema, table_name),
                )
                fks = [f"{r[0]}->{r[1]}.{r[2]}" for r in cur.fetchall()]
                table_id = _eid("db_table", schema, table_name)
                table = {
                    "id": table_id,
                    "schema_name": schema,
                    "name": table_name,
                    "columns": columns,
                    "foreign_keys": fks,
                }
                tables.append(table)
                entities.append(
                    {
                        "id": table_id,
                        "kind": "db_table",
                        "name": table_name,
                        "qualified_name": f"{schema}.{table_name}",
                        "file_path": f"db://{schema}/{table_name}",
                        "line_start": 1,
                        "line_end": 1,
                        "language": "sql",
                        "payload": table,
                    }
                )

            # FK edges between tables
            for table in tables:
                for fk in table["foreign_keys"]:
                    # col->ftable.fcol
                    try:
                        _, right = fk.split("->", 1)
                        ftable = right.split(".", 1)[0]
                    except ValueError:
                        continue
                    edges.append(
                        {
                            "id": _eid("fk", table["id"], ftable, fk),
                            "from_id": table["id"],
                            "to_id": _eid("db_table", schema, ftable),
                            "edge_type": "fk",
                            "payload": {"fk": fk},
                        }
                    )

    # Never return the DSN
    parsed = urlparse(dsn)
    redacted = urlunparse(
        parsed._replace(netloc=f"{parsed.username or ''}:***@{parsed.hostname or ''}")
    )
    return {
        "schema": schema,
        "tables": tables,
        "entities": entities,
        "edges": edges,
        "connection": {
            "host": parsed.hostname,
            "database": (parsed.path or "/").lstrip("/"),
            "redacted_uri": redacted,
        },
    }


def link_code_to_db(
    analysis_entities: list[dict[str, Any]],
    db_tables: list[dict[str, Any]],
) -> list[dict[str, Any]]:
    """Heuristic: Django models with db_table / class name matching table names."""
    refs: list[dict[str, Any]] = []
    table_by_name = {t["name"].lower(): t for t in db_tables}
    for entity in analysis_entities:
        if entity.get("kind") not in {"django_model", "class"}:
            continue
        name = str(entity.get("name") or "")
        # Product -> product / products heuristic
        candidates = {
            name.lower(),
            name.lower() + "s",
            "".join(["_" + c.lower() if c.isupper() else c for c in name]).lstrip("_"),
        }
        payload = entity.get("payload") or {}
        if isinstance(payload, dict) and payload.get("db_table"):
            candidates.add(str(payload["db_table"]).lower())
        for cand in candidates:
            table = table_by_name.get(cand)
            if not table:
                continue
            refs.append(
                {
                    "id": _eid("code_db", entity["id"], table["id"]),
                    "code_entity_id": entity["id"],
                    "db_table": table["name"],
                    "db_column": None,
                    "evidence": {
                        "path": entity.get("file_path"),
                        "line_start": entity.get("line_start"),
                        "line_end": entity.get("line_end"),
                    },
                }
            )
            break
    return refs
