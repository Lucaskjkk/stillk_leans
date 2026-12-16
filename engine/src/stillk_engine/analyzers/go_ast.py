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
from stillk_engine.core.deny import is_denied_dir
from stillk_engine.core.fs import is_safe_project_file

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
    r"(?P<alias>=\s*)?(?P<underlying>\S.*?)\s*$"
)
_TYPE_BLOCK_HEAD_RE = re.compile(r"(?m)^type\s*\(")
_TYPE_SPEC_START_RE = re.compile(r"(?m)^\s*(?P<name>[A-Za-z_]\w*)(?:\[[^\]]+\])?\s+")
_STRUCT_OR_INTERFACE_RE = re.compile(r"^(?:struct|interface)\b")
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


def parse_go_mod(
    directory: Path,
    *,
    project_root: Path | None = None,
) -> tuple[str | None, list[str], bool]:
    """Parse go.mod.

    Returns ``(module, deps, blocked)``. ``blocked`` is True when a go.mod
    exists but is unsafe/unreadable — callers must not walk past that directory
    to a parent module.
    """
    path = directory / "go.mod"
    if not path.is_file() and not path.is_symlink():
        return None, [], False
    if path.is_symlink() or (
        project_root is not None and not is_safe_project_file(project_root, path)
    ):
        return None, [], True
    if not path.is_file():
        return None, [], False
    try:
        text = path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return None, [], True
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
    return module, deps, False


def module_dir_for_file(root: Path, file_path: Path) -> Path | None:
    """Directory of the nearest go.mod for a file (supports nested modules)."""
    root_resolved = root.resolve()
    current = file_path.parent.resolve()
    while True:
        module, _, blocked = parse_go_mod(current, project_root=root_resolved)
        if blocked:
            # Nested go.mod is present but unsafe — do not inherit the parent.
            return None
        if module:
            return current
        if current == root_resolved:
            return None
        parent = current.parent
        if parent == current:
            return None
        if root_resolved not in parent.parents and parent != root_resolved:
            return None
        current = parent


def module_path_for_file(root: Path, file_path: Path) -> str | None:
    """Nearest go.mod module path for a file (supports nested modules)."""
    directory = module_dir_for_file(root, file_path)
    if directory is None:
        return None
    module, _, blocked = parse_go_mod(directory, project_root=root)
    if blocked:
        return None
    return module


def _package_qname(module_path: str | None, rel_to_module: str, package: str) -> str:
    """Go import path is module_path + path relative to the owning go.mod directory."""
    parent = str(Path(rel_to_module).parent).replace("\\", "/")
    if parent in {"", "."}:
        return module_path or package
    if module_path:
        return f"{module_path}/{parent}"
    return parent.replace("/", ".")


def _skip_ws(source: str, index: int) -> int:
    """Skip spaces, tabs, and newlines (struct/interface `{` may be on the next line)."""
    n = len(source)
    while index < n and source[index] in " \t\r\n":
        index += 1
    return index


def _find_opening_brace(source: str, index: int) -> int:
    """Return index of `{` after optional whitespace, or -1."""
    index = _skip_ws(source, index)
    if index < len(source) and source[index] == "{":
        return index
    return -1


def _consume_type_expr(content: str, start: int) -> int:
    """Return end index of a (possibly multiline) type expression in a type group."""
    i = start
    n = len(content)
    while i < n and content[i] in " \t":
        i += 1
    if i < n and content[i] == "=":
        i += 1
        while i < n and content[i] in " \t":
            i += 1
    depth_paren = depth_brack = depth_brace = 0
    started = False
    while i < n:
        ch = content[i]
        if ch in "\"'`":
            i = _skip_string(content, i)
            started = True
            continue
        if ch == "(":
            depth_paren += 1
            started = True
        elif ch == ")":
            depth_paren = max(0, depth_paren - 1)
        elif ch == "[":
            depth_brack += 1
            started = True
        elif ch == "]":
            depth_brack = max(0, depth_brack - 1)
        elif ch == "{":
            depth_brace += 1
            started = True
        elif ch == "}":
            depth_brace = max(0, depth_brace - 1)
        elif ch == "\n" and started and depth_paren == depth_brack == depth_brace == 0:
            return i
        elif ch not in " \t\r\n":
            started = True
        i += 1
    return n


def _split_go_params(params: str) -> list[str]:
    """Split parameter list on top-level commas only."""
    parts: list[str] = []
    buf: list[str] = []
    depth_paren = depth_brack = depth_brace = 0
    i = 0
    n = len(params)
    while i < n:
        ch = params[i]
        if ch in "\"'`":
            end = _skip_string(params, i)
            buf.extend(params[i:end])
            i = end
            continue
        if ch == "(":
            depth_paren += 1
        elif ch == ")":
            depth_paren -= 1
        elif ch == "[":
            depth_brack += 1
        elif ch == "]":
            depth_brack -= 1
        elif ch == "{":
            depth_brace += 1
        elif ch == "}":
            depth_brace -= 1
        elif ch == "," and depth_paren == depth_brack == depth_brace == 0:
            part = "".join(buf).strip()
            if part:
                parts.append(part)
            buf = []
            i += 1
            continue
        buf.append(ch)
        i += 1
    part = "".join(buf).strip()
    if part:
        parts.append(part)
    return parts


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
        # Use the name start so the first spec after `type (` is not attributed
        # to the `type (` line when leading whitespace includes a newline.
        abs_start = block_content_start + match.start("name")
        after = match.end()
        rest = block_content[after:].lstrip()
        leading_ws = len(block_content[after:]) - len(rest)
        body_abs = block_content_start + after + leading_ws
        go_kind = "defined"
        check = rest
        if check.startswith("="):
            go_kind = "alias"
            check = check[1:].lstrip()
            body_abs = block_content_start + after + (len(block_content[after:]) - len(check))

        if _STRUCT_OR_INTERFACE_RE.match(check):
            kind = "struct" if check.startswith("struct") else "interface"
            brace = _find_opening_brace(source, body_abs + len(kind))
            if brace >= 0:
                end_idx = _scan_matching_brace(source, brace)
                end_line = _line_at(source, end_idx)
                pos = end_idx - block_content_start + 1
                underlying = source[body_abs : end_idx + 1].strip()
            else:
                end_line = _line_at(source, abs_start)
                pos = after + leading_ws + len(kind)
                underlying = kind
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
                go_kind=kind if go_kind == "defined" else "alias",
                underlying=underlying if go_kind == "alias" else None,
            )
            continue

        # Alias / defined type — consume a balanced expression so multiline
        # func types (and similar) do not leak continuation lines as fake types.
        expr_end = _consume_type_expr(block_content, after)
        underlying = block_content[after:expr_end].strip()
        if underlying.startswith("="):
            underlying = underlying[1:].strip()
            go_kind = "alias"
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
                end=_line_at(source, block_content_start + max(after, expr_end - 1)),
                go_kind=go_kind,
                underlying=underlying,
            )
        pos = expr_end + 1 if expr_end < len(block_content) else expr_end


def analyze_go_file(
    root: Path,
    path: Path,
    *,
    module_path: str | None = None,
) -> tuple[list[ExtractedEntity], list[ExtractedEdge]]:
    if not is_safe_project_file(root, path):
        return [], []
    rel = relative_path(root, path)
    try:
        raw = path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return [], []

    module_dir = module_dir_for_file(root, path)
    if module_path is None and module_dir is not None:
        module_path, _, blocked = parse_go_mod(module_dir, project_root=root)
        if blocked:
            module_path = None
    elif module_path is None:
        module_path = module_path_for_file(root, path)

    if module_dir is not None:
        # Use the lexical tree location (symlink path), not the resolved target,
        # so package import paths match where the file appears in the module.
        try:
            rel_to_module = str(path.absolute().relative_to(module_dir.absolute())).replace(
                "\\", "/"
            )
        except ValueError:
            try:
                rel_to_module = str(path.resolve().relative_to(module_dir.resolve())).replace(
                    "\\", "/"
                )
            except ValueError:
                rel_to_module = Path(rel).name
    else:
        rel_to_module = rel

    source = _strip_comments(raw)
    package_match = _PACKAGE_RE.search(source)
    package = package_match.group(1) if package_match else path.stem
    pkg_qname = _package_qname(module_path, rel_to_module, package)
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
    # Use balanced parentheses so method signatures inside interfaces do not
    # truncate the type group at the first `)`.
    blocked_spans: list[tuple[int, int]] = []
    for head in _TYPE_BLOCK_HEAD_RE.finditer(source):
        open_idx = head.end() - 1
        close_idx = _balanced_close(source, open_idx, "(", ")")
        if close_idx < 0:
            continue
        blocked_spans.append((head.start(), close_idx + 1))
        _extract_type_specs_from_block(
            source,
            source[open_idx + 1 : close_idx],
            open_idx + 1,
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
        # Scan the type body brace directly — do not reuse func signature
        # scanning, which skips struct/interface bodies.
        brace = _find_opening_brace(source, match.end())
        end = _line_at(source, _scan_matching_brace(source, brace)) if brace >= 0 else start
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
        is_alias = bool(match.group("alias"))
        # Skip non-alias struct/interface definitions (handled above). Keep
        # aliases like `type H = interface{ Do() }` and avoid false skips for
        # identifiers such as `interfaces.Reader`.
        if _STRUCT_OR_INTERFACE_RE.match(underlying) and not is_alias:
            continue
        go_kind = "alias" if is_alias else "defined"
        lineno = _line_at(source, match.start())
        end_line = lineno
        if _STRUCT_OR_INTERFACE_RE.match(underlying):
            kind_word = "struct" if underlying.startswith("struct") else "interface"
            brace = _find_opening_brace(source, match.start("underlying") + len(kind_word))
            if brace >= 0:
                end_line = _line_at(source, _scan_matching_brace(source, brace))
        _add_type_entity(
            entities=entities,
            edges=edges,
            type_ids=type_ids,
            module_id=module_id,
            pkg_qname=pkg_qname,
            rel=rel,
            name=name,
            start=lineno,
            end=end_line,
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
        args = [p.split()[0] for p in _split_go_params(params) if not p.startswith("...")]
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
    *,
    exclude_paths: list[str] | None = None,
) -> tuple[list[ExtractedEntity], list[ExtractedEdge], str | None]:
    """Collect go.mod dependency entities for every go.mod under root."""
    entities: list[ExtractedEntity] = []
    edges: list[ExtractedEdge] = []
    root_module: str | None = None
    exclude = {p.replace("\\", "/") for p in (exclude_paths or [])}

    mod_files = sorted(root.rglob("go.mod"))
    # Prefer shallow paths first so the project root module is recorded first.
    mod_files.sort(key=lambda p: len(p.relative_to(root).parts))

    for mod_path in mod_files:
        if mod_path.is_symlink():
            continue
        rel_parts = mod_path.relative_to(root).parts
        if any(is_denied_dir(part) for part in rel_parts[:-1]):
            continue
        mod_rel = relative_path(root, mod_path)
        if any(mod_rel == ex or mod_rel.startswith(ex.rstrip("/") + "/") for ex in exclude):
            continue
        if not is_safe_project_file(root, mod_path):
            continue
        directory = mod_path.parent
        module_path, deps, blocked = parse_go_mod(directory, project_root=root)
        if blocked:
            continue
        if directory.resolve() == root.resolve():
            root_module = module_path
        if not module_path and not deps:
            continue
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
        root_module, _, blocked = parse_go_mod(root, project_root=root)
        if blocked:
            root_module = None
    return entities, edges, root_module
