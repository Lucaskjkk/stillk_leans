"""Go static analyzer — packages, funcs, types, imports. Never executes code."""

from __future__ import annotations

import re
from pathlib import Path

from stillk_engine.analyzers.models import (
    ExtractedEdge,
    ExtractedEntity,
    entity_id,
    relative_path,
)

_PACKAGE_RE = re.compile(r"(?m)^package\s+([A-Za-z_]\w*)\b")
_IMPORT_SINGLE_RE = re.compile(r'(?m)^import\s+(?:([A-Za-z_]\w*)\s+)?"([^"]+)"')
_IMPORT_BLOCK_RE = re.compile(r"(?ms)^import\s*\((.*?)\)")
_IMPORT_LINE_RE = re.compile(r'(?m)^\s*(?:([A-Za-z_]\w*)\s+)?"([^"]+)"')
_FUNC_RE = re.compile(
    r"(?m)^func\s+"
    r"(?:\((?P<recv>[^)]*)\)\s*)?"
    r"(?P<name>[A-Za-z_]\w*)\s*"
    r"\((?P<params>[^)]*)\)"
)
_TYPE_RE = re.compile(
    r"(?m)^type\s+(?P<name>[A-Za-z_]\w*)\s+(?P<kind>struct|interface)\b"
)
_TYPE_ALIAS_RE = re.compile(
    r"(?m)^type\s+(?P<name>[A-Za-z_]\w*)\s+(?P<underlying>[A-Za-z_]\w*(?:\.[A-Za-z_]\w*)?)"
)
_IDENT_RE = re.compile(r"\b([A-Za-z_]\w*)\b")
_GO_MOD_MODULE_RE = re.compile(r"(?m)^module\s+(\S+)")
_GO_MOD_REQUIRE_RE = re.compile(r"(?m)^\s*([A-Za-z0-9.\-_~/]+)\s+v[\w.\-+]+")


def _line_at(source: str, index: int) -> int:
    return source.count("\n", 0, index) + 1


def _block_end_line(source: str, start_index: int) -> int:
    """Estimate end line by scanning braces after the declaration."""
    brace = source.find("{", start_index)
    if brace < 0:
        return _line_at(source, start_index)
    depth = 0
    i = brace
    while i < len(source):
        ch = source[i]
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return _line_at(source, i)
        i += 1
    return _line_at(source, start_index)


def _strip_line_comments(source: str) -> str:
    out: list[str] = []
    for line in source.splitlines(keepends=True):
        if "//" in line:
            # Keep strings roughly intact; good enough for static outlines.
            in_str = False
            buf: list[str] = []
            i = 0
            while i < len(line):
                ch = line[i]
                if ch == '"' and (i == 0 or line[i - 1] != "\\"):
                    in_str = not in_str
                    buf.append(ch)
                elif not in_str and ch == "/" and i + 1 < len(line) and line[i + 1] == "/":
                    buf.append("\n" if line.endswith("\n") else "")
                    break
                else:
                    buf.append(ch)
                i += 1
            out.append("".join(buf))
        else:
            out.append(line)
    return "".join(out)


def parse_go_mod(root: Path) -> tuple[str | None, list[str]]:
    path = root / "go.mod"
    if not path.is_file():
        return None, []
    try:
        text = path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return None, []
    module_match = _GO_MOD_MODULE_RE.search(text)
    module = module_match.group(1) if module_match else None
    deps: list[str] = []
    in_require = False
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("require ("):
            in_require = True
            continue
        if in_require:
            if stripped == ")":
                in_require = False
                continue
            match = _GO_MOD_REQUIRE_RE.match(stripped)
            if match:
                deps.append(match.group(1))
            continue
        if stripped.startswith("require "):
            match = _GO_MOD_REQUIRE_RE.match(stripped[len("require ") :])
            if match:
                deps.append(match.group(1))
    return module, deps


def _package_qname(module_path: str | None, rel: str, package: str) -> str:
    parent = str(Path(rel).parent).replace("\\", "/")
    if parent in {"", "."}:
        if module_path:
            return module_path if package == "main" else f"{module_path}/{package}"
        return package
    if module_path:
        return f"{module_path}/{parent}"
    return parent.replace("/", ".")


def analyze_go_file(
    root: Path,
    path: Path,
    *,
    module_path: str | None = None,
) -> tuple[list[ExtractedEntity], list[ExtractedEdge]]:
    rel = relative_path(root, path)
    try:
        raw = path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return [], []

    source = _strip_line_comments(raw)
    package_match = _PACKAGE_RE.search(source)
    package = package_match.group(1) if package_match else path.stem
    pkg_qname = _package_qname(module_path, rel, package)
    module_id = entity_id("module", rel)
    entities: list[ExtractedEntity] = [
        ExtractedEntity(
            id=module_id,
            kind="module",
            name=package,
            qualified_name=pkg_qname,
            file_path=rel,
            line_start=1,
            line_end=max(1, raw.count("\n") + 1),
            language="go",
            payload={"package": package, "module_path": module_path},
        )
    ]
    edges: list[ExtractedEdge] = []

    imports: list[tuple[str, int]] = []
    for match in _IMPORT_SINGLE_RE.finditer(source):
        imports.append((match.group(2), _line_at(source, match.start())))
    for block in _IMPORT_BLOCK_RE.finditer(source):
        for line_match in _IMPORT_LINE_RE.finditer(block.group(1)):
            imports.append(
                (line_match.group(2), _line_at(source, block.start() + line_match.start()))
            )

    for target, lineno in imports:
        ext_id = entity_id("ext", target)
        edges.append(
            ExtractedEdge(
                id=entity_id("import", rel, lineno, target),
                from_id=module_id,
                to_id=ext_id,
                edge_type="imports",
                payload={"name": target, "external": True},
            )
        )
        entities.append(
            ExtractedEntity(
                id=ext_id,
                kind="external_module",
                name=target.rsplit("/", 1)[-1],
                qualified_name=target,
                file_path=rel,
                line_start=lineno,
                line_end=lineno,
                language="go",
                payload={"external": True},
            )
        )

    type_ids: dict[str, str] = {}
    for match in _TYPE_RE.finditer(source):
        name = match.group("name")
        kind = match.group("kind")
        qname = f"{pkg_qname}.{name}"
        type_id = entity_id("class", rel, qname)
        type_ids[name] = type_id
        start = _line_at(source, match.start())
        end = _block_end_line(source, match.start())
        entities.append(
            ExtractedEntity(
                id=type_id,
                kind="class",
                name=name,
                qualified_name=qname,
                file_path=rel,
                line_start=start,
                line_end=end,
                language="go",
                payload={"go_kind": kind},
            )
        )
        edges.append(
            ExtractedEdge(
                id=entity_id("contains", module_id, type_id),
                from_id=module_id,
                to_id=type_id,
                edge_type="contains",
            )
        )

    for match in _TYPE_ALIAS_RE.finditer(source):
        name = match.group("name")
        if name in type_ids:
            continue
        underlying = match.group("underlying")
        if underlying in {"struct", "interface"}:
            continue
        qname = f"{pkg_qname}.{name}"
        type_id = entity_id("class", rel, qname)
        type_ids[name] = type_id
        lineno = _line_at(source, match.start())
        entities.append(
            ExtractedEntity(
                id=type_id,
                kind="class",
                name=name,
                qualified_name=qname,
                file_path=rel,
                line_start=lineno,
                line_end=lineno,
                language="go",
                payload={"go_kind": "alias", "underlying": underlying},
            )
        )
        edges.append(
            ExtractedEdge(
                id=entity_id("contains", module_id, type_id),
                from_id=module_id,
                to_id=type_id,
                edge_type="contains",
            )
        )

    for match in _FUNC_RE.finditer(source):
        name = match.group("name")
        recv = (match.group("recv") or "").strip()
        params = match.group("params") or ""
        start = _line_at(source, match.start())
        end = _block_end_line(source, match.start())
        receiver_type = None
        if recv:
            # (u *User) or (u User)
            parts = recv.split()
            if parts:
                receiver_type = parts[-1].lstrip("*")
        kind = "method" if receiver_type else "function"
        owner = receiver_type or ""
        qname = f"{pkg_qname}.{owner}.{name}" if owner else f"{pkg_qname}.{name}"
        fn_id = entity_id(kind, rel, qname)
        args = [
            p.strip().split()[0]
            for p in params.split(",")
            if p.strip() and not p.strip().startswith("...")
        ]
        entities.append(
            ExtractedEntity(
                id=fn_id,
                kind=kind,
                name=name,
                qualified_name=qname,
                file_path=rel,
                line_start=start,
                line_end=end,
                language="go",
                payload={
                    "args": args,
                    "receiver": receiver_type,
                    "params_raw": params.strip(),
                },
            )
        )
        parent_id = type_ids.get(receiver_type or "", module_id)
        edges.append(
            ExtractedEdge(
                id=entity_id("contains", parent_id, fn_id),
                from_id=parent_id,
                to_id=fn_id,
                edge_type="contains",
            )
        )

        body_start = source.find("{", match.end())
        body_end = body_start
        if body_start >= 0:
            depth = 0
            i = body_start
            while i < len(source):
                if source[i] == "{":
                    depth += 1
                elif source[i] == "}":
                    depth -= 1
                    if depth == 0:
                        body_end = i
                        break
                i += 1
            body = source[body_start : body_end + 1]
            for ident in _IDENT_RE.findall(body):
                if ident in {
                    "if",
                    "for",
                    "range",
                    "return",
                    "var",
                    "const",
                    "func",
                    "go",
                    "defer",
                    "select",
                    "switch",
                    "case",
                    "default",
                    "true",
                    "false",
                    "nil",
                    "err",
                    "error",
                    "string",
                    "int",
                    "bool",
                    "byte",
                    "package",
                    "import",
                    "type",
                    "struct",
                    "interface",
                    "map",
                    "chan",
                    "make",
                    "append",
                    "len",
                    "cap",
                    "new",
                    "panic",
                    "recover",
                }:
                    continue
                edges.append(
                    ExtractedEdge(
                        id=entity_id("uses", fn_id, ident, start),
                        from_id=fn_id,
                        to_id=entity_id("name", ident),
                        edge_type="uses_name",
                        payload={"name": ident},
                    )
                )

    return entities, edges


def analyze_go_mod_deps(
    root: Path,
) -> tuple[list[ExtractedEntity], list[ExtractedEdge], str | None]:
    module_path, deps = parse_go_mod(root)
    entities: list[ExtractedEntity] = []
    edges: list[ExtractedEdge] = []
    if not module_path and not deps:
        return entities, edges, module_path

    mod_rel = "go.mod"
    mod_id = entity_id("module", mod_rel)
    entities.append(
        ExtractedEntity(
            id=mod_id,
            kind="module",
            name="go.mod",
            qualified_name=module_path or "go.mod",
            file_path=mod_rel,
            line_start=1,
            line_end=1,
            language="go",
            payload={"module_path": module_path, "manifest": True},
        )
    )
    for dep in deps:
        ext_id = entity_id("ext", dep)
        entities.append(
            ExtractedEntity(
                id=ext_id,
                kind="external_module",
                name=dep.rsplit("/", 1)[-1],
                qualified_name=dep,
                file_path=mod_rel,
                line_start=1,
                line_end=1,
                language="go",
                payload={"external": True, "from_go_mod": True},
            )
        )
        edges.append(
            ExtractedEdge(
                id=entity_id("import", mod_rel, dep),
                from_id=mod_id,
                to_id=ext_id,
                edge_type="imports",
                payload={"name": dep, "external": True, "from_go_mod": True},
            )
        )
    return entities, edges, module_path
