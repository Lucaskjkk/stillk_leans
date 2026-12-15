"""Python AST analyzer — classes, functions, imports. Never executes code."""

from __future__ import annotations

import ast
import hashlib
from dataclasses import dataclass, field
from pathlib import Path


@dataclass
class ExtractedEntity:
    id: str
    kind: str
    name: str
    qualified_name: str
    file_path: str
    line_start: int
    line_end: int
    language: str = "python"
    payload: dict[str, object] = field(default_factory=dict)


@dataclass
class ExtractedEdge:
    id: str
    from_id: str
    to_id: str
    edge_type: str
    payload: dict[str, object] = field(default_factory=dict)


def _eid(*parts: object) -> str:
    raw = "|".join(str(p) for p in parts)
    return hashlib.sha1(raw.encode("utf-8")).hexdigest()[:16]


def _rel(root: Path, path: Path) -> str:
    try:
        return str(path.resolve().relative_to(root.resolve())).replace("\\", "/")
    except ValueError:
        return str(path)


def analyze_python_file(
    root: Path, path: Path
) -> tuple[list[ExtractedEntity], list[ExtractedEdge]]:
    rel = _rel(root, path)
    try:
        source = path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return [], []

    try:
        tree = ast.parse(source, filename=rel)
    except SyntaxError:
        return [], []

    module_qname = rel.replace("/", ".").removesuffix(".py")
    if module_qname.endswith(".__init__"):
        module_qname = module_qname[: -len(".__init__")]
    module_id = _eid("module", rel)
    entities: list[ExtractedEntity] = [
        ExtractedEntity(
            id=module_id,
            kind="module",
            name=path.stem,
            qualified_name=module_qname or path.stem,
            file_path=rel,
            line_start=1,
            line_end=max(1, source.count("\n") + 1),
            payload={"docstring": ast.get_docstring(tree)},
        )
    ]
    edges: list[ExtractedEdge] = []

    class Visitor(ast.NodeVisitor):
        def __init__(self) -> None:
            self.class_stack: list[str] = []

        def visit_Import(self, node: ast.Import) -> None:
            for alias in node.names:
                target = alias.name
                edge_id = _eid("import", rel, node.lineno, target)
                edges.append(
                    ExtractedEdge(
                        id=edge_id,
                        from_id=module_id,
                        to_id=_eid("ext", target),
                        edge_type="imports",
                        payload={"name": target, "external": True},
                    )
                )
                entities.append(
                    ExtractedEntity(
                        id=_eid("ext", target),
                        kind="external_module",
                        name=target.split(".")[0],
                        qualified_name=target,
                        file_path=rel,
                        line_start=node.lineno,
                        line_end=getattr(node, "end_lineno", node.lineno) or node.lineno,
                        payload={"external": True},
                    )
                )

        def visit_ImportFrom(self, node: ast.ImportFrom) -> None:
            module = node.module or ""
            for alias in node.names:
                target = f"{module}.{alias.name}" if module else alias.name
                edges.append(
                    ExtractedEdge(
                        id=_eid("importfrom", rel, node.lineno, target),
                        from_id=module_id,
                        to_id=_eid("ext", target),
                        edge_type="imports",
                        payload={"name": target, "level": node.level, "external": True},
                    )
                )

        def visit_ClassDef(self, node: ast.ClassDef) -> None:
            qname = f"{module_qname}.{'.'.join(self.class_stack + [node.name])}"
            class_id = _eid("class", rel, qname)
            bases = [_base_name(b) for b in node.bases]
            is_django = any(b.endswith("Model") or b == "models.Model" for b in bases)
            entities.append(
                ExtractedEntity(
                    id=class_id,
                    kind="django_model" if is_django else "class",
                    name=node.name,
                    qualified_name=qname,
                    file_path=rel,
                    line_start=node.lineno,
                    line_end=getattr(node, "end_lineno", node.lineno) or node.lineno,
                    payload={
                        "docstring": ast.get_docstring(node),
                        "bases": bases,
                        "decorators": [_call_name(d) for d in node.decorator_list],
                        "is_django_model": is_django,
                    },
                )
            )
            edges.append(
                ExtractedEdge(
                    id=_eid("contains", module_id, class_id),
                    from_id=module_id,
                    to_id=class_id,
                    edge_type="contains",
                )
            )
            self.class_stack.append(node.name)
            self.generic_visit(node)
            self.class_stack.pop()

        def visit_FunctionDef(self, node: ast.FunctionDef) -> None:
            self._visit_function(node)

        def visit_AsyncFunctionDef(self, node: ast.AsyncFunctionDef) -> None:
            self._visit_function(node)

        def _visit_function(self, node: ast.FunctionDef | ast.AsyncFunctionDef) -> None:
            owner = ".".join(self.class_stack)
            qname = (
                f"{module_qname}.{owner}.{node.name}" if owner else f"{module_qname}.{node.name}"
            )
            kind = "method" if owner else "function"
            fn_id = _eid(kind, rel, qname)
            args = [_arg_name(a) for a in node.args.args]
            entities.append(
                ExtractedEntity(
                    id=fn_id,
                    kind=kind,
                    name=node.name,
                    qualified_name=qname,
                    file_path=rel,
                    line_start=node.lineno,
                    line_end=getattr(node, "end_lineno", node.lineno) or node.lineno,
                    payload={
                        "docstring": ast.get_docstring(node),
                        "args": args,
                        "async": isinstance(node, ast.AsyncFunctionDef),
                        "decorators": [_call_name(d) for d in node.decorator_list],
                    },
                )
            )
            parent_id = _eid("class", rel, f"{module_qname}.{owner}") if owner else module_id
            edges.append(
                ExtractedEdge(
                    id=_eid("contains", parent_id, fn_id),
                    from_id=parent_id,
                    to_id=fn_id,
                    edge_type="contains",
                )
            )
            # Capture name/attr references inside function body for impact alpha
            for child in ast.walk(node):
                if isinstance(child, ast.Name) and isinstance(child.ctx, ast.Load):
                    edges.append(
                        ExtractedEdge(
                            id=_eid("uses", fn_id, child.id, getattr(child, "lineno", 0)),
                            from_id=fn_id,
                            to_id=_eid("name", child.id),
                            edge_type="uses_name",
                            payload={"name": child.id},
                        )
                    )
                if isinstance(child, ast.Attribute) and isinstance(child.ctx, ast.Load):
                    edges.append(
                        ExtractedEdge(
                            id=_eid(
                                "usesattr",
                                fn_id,
                                child.attr,
                                getattr(child, "lineno", 0),
                            ),
                            from_id=fn_id,
                            to_id=_eid("name", child.attr),
                            edge_type="uses_name",
                            payload={"name": child.attr},
                        )
                    )
            self.generic_visit(node)

    Visitor().visit(tree)
    return entities, edges


def _base_name(node: ast.expr) -> str:
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        return f"{_base_name(node.value)}.{node.attr}"
    return ast.dump(node)


def _call_name(node: ast.expr) -> str:
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        return f"{_call_name(node.value)}.{node.attr}"
    if isinstance(node, ast.Call):
        return _call_name(node.func)
    return ast.dump(node)


def _arg_name(arg: ast.arg) -> str:
    return arg.arg
