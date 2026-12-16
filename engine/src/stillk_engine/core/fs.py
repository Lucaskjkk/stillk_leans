"""Safe filesystem walking under a project root."""

from __future__ import annotations

from collections.abc import Iterator
from pathlib import Path

from stillk_engine.core.deny import is_denied_dir, is_denied_file

LANGUAGE_BY_SUFFIX = {
    ".py": "python",
    ".pyi": "python",
    ".go": "go",
    ".js": "javascript",
    ".jsx": "javascript",
    ".ts": "typescript",
    ".tsx": "typescript",
    ".sql": "sql",
    ".rs": "rust",
}


def ensure_within_root(root: Path, candidate: Path) -> Path:
    root_resolved = root.resolve()
    resolved = candidate.resolve()
    if root_resolved != resolved and root_resolved not in resolved.parents:
        raise ValueError(f"path escapes project root: {candidate}")
    return resolved


def is_safe_project_file(root: Path, path: Path) -> bool:
    """True when path resolves inside root and avoids deny-listed dirs/files.

    Lexical walks can see a symlink whose name looks allowed while the target
    points at `.env`, `secrets/`, or a path outside the project root.
    """
    try:
        resolved = ensure_within_root(root, path)
    except (ValueError, OSError):
        return False
    try:
        rel_parts = resolved.relative_to(root.resolve()).parts
    except ValueError:
        return False
    if any(is_denied_dir(part) for part in rel_parts[:-1]):
        return False
    return not (is_denied_file(resolved) or is_denied_file(path))


def iter_source_files(root: Path, *, max_files: int = 5000) -> Iterator[Path]:
    root = root.resolve()
    count = 0
    for path in root.rglob("*"):
        if not path.is_file():
            continue
        # Analyze the real tree only — symlinks create duplicate identities
        # (lexical vs resolved) and can point at denied targets.
        if path.is_symlink():
            continue
        if any(is_denied_dir(part) for part in path.relative_to(root).parts[:-1]):
            continue
        if is_denied_file(path):
            continue
        if path.suffix.lower() not in LANGUAGE_BY_SUFFIX:
            continue
        # Resolved targets must also stay inside root / deny policy.
        if not is_safe_project_file(root, path):
            continue
        yield path
        count += 1
        if count >= max_files:
            return


def detect_languages(root: Path) -> dict[str, object]:
    counts: dict[str, int] = {}
    for path in iter_source_files(root):
        lang = LANGUAGE_BY_SUFFIX.get(path.suffix.lower())
        if not lang:
            continue
        counts[lang] = counts.get(lang, 0) + 1
    ordered = sorted(counts.items(), key=lambda item: (-item[1], item[0]))
    languages = [name for name, _ in ordered]
    return {
        "languages": languages,
        "primary": languages[0] if languages else None,
        "counts": counts,
    }
