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
_IMPORT_ALIAS = r"(?:([A-Za-z_]\w*|\.|_)\s+)?"
_IMPORT_SINGLE_RE = re.compile(rf'(?m)^import\s+{_IMPORT_ALIAS}"([^"]+)"')
_IMPORT_BLOCK_RE = re.compile(r"(?ms)^import\s*\((.*?)\)")
_IMPORT_LINE_RE = re.compile(rf'(?m)^\s*{_IMPORT_ALIAS}"([^"]+)"')
_FUNC_HEAD_RE = re.compile(
    r"(?m)^func\s+"
    r"(?:\((?P<recv>[^)]*)\)\s*)?"
    r"(?P<name>[A-Za-z_]\w*)\s*"
    r"(?:\[[^\]]*\]\s*)?"
    r"\("
)
_TYPE_STRUCT_RE = re.compile(
    r"(?m)^type\s+(?P<name>[A-Za-z_]\w*)(?:\[[^\]]+\])?\s+(?P<kind>struct|interface)\b"
)
_TYPE_DEF_RE = re.compile(
    r"(?m)^type\s+(?P<name>[A-Za-z_]\w*)(?:\[[^\]]+\])?\s+"
    r"(?P<alias>=\s*)?(?P<underlying>\S.+?)\s*$"
)
_TYPE_BLOCK_RE = re.compile(r"(?ms)^type\s*\((.*?)\)")
_TYPE_SPEC_START_RE = re.compile(r"(?m)^\s*(?P<name>[A-Za-z_]\w*)(?:\[[^\]]+\])?\s+")
_IDENT_RE = re.compile(r"\b([A-Za-z_]\w*)\b")
_GO_MOD_MODULE_RE = re.compile(r"(?m)^module\s+(\S+)")
_GO_MOD_REQUIRE_RE = re.compile(r"(?m)^\s*([A-Za-z0-9.\-_~/]+)\s+v[\w.\-+]+")
_TOPLEVEL_DECL_RE = re.compile(r"(?m)^(func|type|var|const|import|package)\b")

_GO_KEYWORDS = frozenset(
    {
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
        "any",
        "comparable",
    }
)


def _line_at(source: str, index: int) -> int:
    return source.count("\n", 0, index) + 1


def _skip_string(source: str, i: int) -> int:
    """Advance past a string/rune/raw-string starting at i."""
    n = len(source)
    quote = source[i]
    i += 1
    if quote == "`":
        while i < n and source[i] != "`":
            i += 1
        return i + 1 if i < n else i
    while i < n:
        ch = source[i]
        if ch == "\\":
            i += 2
            continue
        if ch == quote:
            return i + 1
        i += 1
    return i


def _skip_line_comment(source: str, i: int) -> int:
    n = len(source)
    while i < n and source[i] != "\n":
        i += 1
    return i


def _skip_block_comment(source: str, i: int) -> int:
    n = len(source)
    i += 2
    while i + 1 < n and not (source[i] == "*" and source[i + 1] == "/"):
        i += 1
    return i + 2 if i + 1 < n else n


def _scan_matching_brace(source: str, start_brace: int) -> int:
    """Return index of the matching `}`, ignoring braces in strings/comments."""
    depth = 0
    i = start_brace
    n = len(source)
    while i < n:
        ch = source[i]
        if ch == "/" and i + 1 < n:
            nxt = source[i + 1]
            if nxt == "/":
                i = _skip_line_comment(source, i)
                continue
            if nxt == "*":
                i = _skip_block_comment(source, i)
                continue
        if ch in "\"'`":
            i = _skip_string(source, i)
            continue
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return start_brace


def _find_body_brace(source: str, pos: int) -> int:
    """Find the opening `{` of a func/type body after a signature, or -1 if bodyless.

    Skips `interface{}` / `struct{}` (and non-empty variants) that appear in signatures.
    """
    i = pos
    n = len(source)
    while i < n:
        while i < n and source[i] in " \t\r":
            i += 1
        if i >= n:
            return -1
        ch = source[i]
        if ch == "\n":
            j = i + 1
            while j < n and source[j] in " \t":
                j += 1
            if j < n and _TOPLEVEL_DECL_RE.match(source, j):
                return -1
            i = j
            continue
        if ch == ";":
            return -1
        if ch == "/" and i + 1 < n:
            if source[i + 1] == "/":
                i = _skip_line_comment(source, i)
                continue
            if source[i + 1] == "*":
                i = _skip_block_comment(source, i)
                continue
        if source.startswith("interface", i) or source.startswith("struct", i):
            keyword = "interface" if source.startswith("interface", i) else "struct"
            i += len(keyword)
            while i < n and source[i] in " \t":
                i += 1
            if i < n and source[i] == "{":
                i = _scan_matching_brace(source, i) + 1
            continue
        if ch == "{":
            return i
        if ch in "\"'`":
            i = _skip_string(source, i)
            continue
        if ch in "([":
            opener = ch
            closer = ")" if ch == "(" else "]"
            depth = 1
            i += 1
            while i < n and depth:
                c = source[i]
                if c == "/" and i + 1 < n:
                    if source[i + 1] == "/":
                        i = _skip_line_comment(source, i)
                        continue
                    if source[i + 1] == "*":
                        i = _skip_block_comment(source, i)
                        continue
                if c in "\"'`":
                    i = _skip_string(source, i)
                    continue
                if c == opener:
                    depth += 1
                elif c == closer:
                    depth -= 1
                i += 1
            continue
        i += 1
    return -1


def _block_end_line(source: str, start_index: int) -> int:
    brace = _find_body_brace(source, start_index)
    if brace < 0:
        return _line_at(source, start_index)
    end = _scan_matching_brace(source, brace)
    return _line_at(source, end)


def _strip_comments(source: str) -> str:
    """Strip // and /* */ comments while preserving newlines and string contents."""
    out: list[str] = []
    i = 0
    n = len(source)
    while i < n:
        ch = source[i]
        if ch in "\"'`":
            end = _skip_string(source, i)
            out.append(source[i:end])
            i = end
            continue
        if ch == "/" and i + 1 < n:
            if source[i + 1] == "/":
                i = _skip_line_comment(source, i)
                if i < n and source[i] == "\n":
                    out.append("\n")
                    i += 1
                continue
            if source[i + 1] == "*":
                end = _skip_block_comment(source, i)
                # Preserve newlines inside the comment so line numbers stay aligned.
                out.append("\n" * source[i:end].count("\n"))
                i = end
                continue
        out.append(ch)
        i += 1
    return "".join(out)


def parse_go_mod(directory: Path) -> tuple[str | None, list[str]]:
    path = directory / "go.mod"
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


def module_path_for_file(root: Path, file_path: Path) -> str | None:
    """Nearest go.mod module path for a file (supports nested modules)."""
    root_resolved = root.resolve()
    current = file_path.parent.resolve()
    while True:
        module, _ = parse_go_mod(current)
        if module:
            return module
        if current == root_resolved:
            return None
        parent = current.parent
        if parent == current:
            return None
        if root_resolved not in parent.parents and parent != root_resolved:
            return None
        current = parent


def _package_qname(module_path: str | None, rel: str, package: str) -> str:
    """Go import path is the directory path, not package_name under the module root."""
    parent = str(Path(rel).parent).replace("\\", "/")
    if parent in {"", "."}:
        return module_path or package
    if module_path:
        return f"{module_path}/{parent}"
    return parent.replace("/", ".")


def _balanced_close(source: str, open_index: int, opener: str, closer: str) -> int:
    """Return index of matching closer for source[open_index] == opener, or -1."""
    if open_index >= len(source) or source[open_index] != opener:
        return -1
    depth = 1
    i = open_index + 1
    n = len(source)
    while i < n and depth:
        ch = source[i]
        if ch == "/" and i + 1 < n:
            if source[i + 1] == "/":
                i = _skip_line_comment(source, i)
                continue
            if source[i + 1] == "*":
                i = _skip_block_comment(source, i)
                continue
        if ch in "\"'`":
            i = _skip_string(source, i)
            continue
        if ch == opener:
            depth += 1
        elif ch == closer:
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return -1


def _receiver_type_name(recv: str) -> str | None:
    parts = recv.split()
    if not parts:
        return None
    type_expr = parts[-1].lstrip("*")
    # Stack[T] / *Map[K, V] → Stack / Map
    if "[" in type_expr:
        type_expr = type_expr.split("[", 1)[0]
    return type_expr or None


def _add_type_entity(
    *,
    entities: list[ExtractedEntity],
    edges: list[ExtractedEdge],
    type_ids: dict[str, str],
    module_id: str,
    pkg_qname: str,
    rel: str,
    name: str,
    start: int,
    end: int,
    go_kind: str,
    underlying: str | None = None,
) -> None:
    if name in type_ids:
        return
    qname = f"{pkg_qname}.{name}"
    type_id = entity_id("class", rel, qname)
    type_ids[name] = type_id
    payload: dict[str, object] = {"go_kind": go_kind}
    if underlying is not None:
        payload["underlying"] = underlying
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
            payload=payload,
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


def _extract_type_specs_from_block(
    source: str,
    block_content: str,
    block_content_start: int,
    *,
    entities: list[ExtractedEntity],
    edges: list[ExtractedEdge],
    type_ids: dict[str, str],
    module_id: str,
    pkg_qname: str,
    rel: str,
) -> None:
    pos = 0
    while pos < len(block_content):
        match = _TYPE_SPEC_START_RE.match(block_content, pos)
        if not match:
            pos += 1
            continue
        name = match.group("name")
        abs_start = block_content_start + match.start()
        after = match.end()
        rest = block_content[after:].lstrip()
        leading_ws = len(block_content[after:]) - len(rest)
        body_abs = block_content_start + after + leading_ws
        if rest.startswith("struct") or rest.startswith("interface"):
            kind = "struct" if rest.startswith("struct") else "interface"
            brace = _find_body_brace(source, body_abs + len(kind))
            if brace >= 0:
                end_idx = _scan_matching_brace(source, brace)
                end_line = _line_at(source, end_idx)
                pos = end_idx - block_content_start + 1
            else:
                end_line = _line_at(source, abs_start)
                pos = after + leading_ws + len(kind)
            _add_type_entity(
                entities=entities,
                edges=edges,
                type_ids=type_ids,
                module_id=module_id,
                pkg_qname=pkg_qname,
                rel=rel,
                name=name,
                start=_line_at(source, abs_start),
                end=end_line,
                go_kind=kind,
            )
            continue

        # Alias / defined type until end of line (or `=` form).
        line_end = block_content.find("\n", after)
        if line_end < 0:
            line_end = len(block_content)
        underlying = block_content[after:line_end].strip()
        if underlying.startswith("="):
            underlying = underlying[1:].strip()
            go_kind = "alias"
        else:
            go_kind = "defined"
        if underlying:
            _add_type_entity(
                entities=entities,
                edges=edges,
                type_ids=type_ids,
                module_id=module_id,
                pkg_qname=pkg_qname,
                rel=rel,
                name=name,
                start=_line_at(source, abs_start),
                end=_line_at(source, abs_start),
                go_kind=go_kind,
                underlying=underlying,
            )
        pos = line_end + 1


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

    if module_path is None:
        module_path = module_path_for_file(root, path)

    source = _strip_comments(raw)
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
        content_start = block.start(1)
        for line_match in _IMPORT_LINE_RE.finditer(block.group(1)):
            imports.append(
                (
                    line_match.group(2),
                    _line_at(source, content_start + line_match.start()),
                )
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

    # Grouped type declarations first so we can skip overlapping singles.
    blocked_spans: list[tuple[int, int]] = []
    for block in _TYPE_BLOCK_RE.finditer(source):
        blocked_spans.append((block.start(), block.end()))
        _extract_type_specs_from_block(
            source,
            block.group(1),
            block.start(1),
            entities=entities,
            edges=edges,
            type_ids=type_ids,
            module_id=module_id,
            pkg_qname=pkg_qname,
            rel=rel,
        )

    def _in_type_block(index: int) -> bool:
        return any(start <= index < end for start, end in blocked_spans)

    for match in _TYPE_STRUCT_RE.finditer(source):
        if _in_type_block(match.start()):
            continue
        name = match.group("name")
        kind = match.group("kind")
        start = _line_at(source, match.start())
        end = _block_end_line(source, match.start())
        _add_type_entity(
            entities=entities,
            edges=edges,
            type_ids=type_ids,
            module_id=module_id,
            pkg_qname=pkg_qname,
            rel=rel,
            name=name,
            start=start,
            end=end,
            go_kind=kind,
        )

    for match in _TYPE_DEF_RE.finditer(source):
        if _in_type_block(match.start()):
            continue
        name = match.group("name")
        if name in type_ids:
            continue
        underlying = match.group("underlying").strip()
        if underlying.startswith("struct") or underlying.startswith("interface"):
            continue
        go_kind = "alias" if match.group("alias") else "defined"
        lineno = _line_at(source, match.start())
        _add_type_entity(
            entities=entities,
            edges=edges,
            type_ids=type_ids,
            module_id=module_id,
            pkg_qname=pkg_qname,
            rel=rel,
            name=name,
            start=lineno,
            end=lineno,
            go_kind=go_kind,
            underlying=underlying,
        )

    for match in _FUNC_HEAD_RE.finditer(source):
        name = match.group("name")
        recv = (match.group("recv") or "").strip()
        params_open = match.end() - 1  # points at '('
        params_close = _balanced_close(source, params_open, "(", ")")
        if params_close < 0:
            continue
        params = source[params_open + 1 : params_close]
        sig_end = params_close + 1
        start = _line_at(source, match.start())
        body_brace = _find_body_brace(source, sig_end)
        if body_brace < 0:
            end = start
            body = ""
        else:
            body_end = _scan_matching_brace(source, body_brace)
            end = _line_at(source, body_end)
            body = source[body_brace : body_end + 1]

        receiver_type = _receiver_type_name(recv) if recv else None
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

        for ident in _IDENT_RE.findall(body):
            if ident in _GO_KEYWORDS:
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
    """Collect go.mod dependency entities for every go.mod under root."""
    entities: list[ExtractedEntity] = []
    edges: list[ExtractedEdge] = []
    root_module: str | None = None

    mod_files = sorted(root.rglob("go.mod"))
    # Prefer shallow paths first so the project root module is recorded first.
    mod_files.sort(key=lambda p: len(p.relative_to(root).parts))

    for mod_path in mod_files:
        directory = mod_path.parent
        module_path, deps = parse_go_mod(directory)
        if directory.resolve() == root.resolve():
            root_module = module_path
        if not module_path and not deps:
            continue
        mod_rel = relative_path(root, mod_path)
        mod_id = entity_id("module", mod_rel)
        entities.append(
            ExtractedEntity(
                id=mod_id,
                kind="module",
                name="go.mod",
                qualified_name=module_path or mod_rel,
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

    if root_module is None:
        root_module, _ = parse_go_mod(root)
    return entities, edges, root_module
