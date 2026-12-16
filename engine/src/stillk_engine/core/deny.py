"""Default path exclusions for safe static analysis."""

from __future__ import annotations

from pathlib import Path

DENY_DIR_NAMES = {
    ".git",
    ".hg",
    ".svn",
    ".venv",
    "venv",
    "node_modules",
    "__pycache__",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    ".tox",
    "dist",
    "build",
    ".next",
    "target",
    "vendor",
    ".idea",
    ".vscode",
    "secrets",
    "credentials",
}

DENY_FILE_GLOBS = (
    ".env",
    ".env.*",
    "*.pem",
    "*.key",
    "*.p12",
    "*.pfx",
    "id_rsa",
    "id_rsa.*",
    "service-account*.json",
)

DENY_SUFFIXES = {".pyc", ".pyo", ".so", ".dylib", ".dll", ".exe", ".bin"}


def is_denied_dir(name: str) -> bool:
    return name in DENY_DIR_NAMES or name.startswith(".")


def is_denied_file(path: Path) -> bool:
    name = path.name
    if name == ".env" or name.startswith(".env."):
        return True
    if name.endswith((".pem", ".key", ".p12", ".pfx")):
        return True
    if name.startswith("id_rsa"):
        return True
    if name.startswith("service-account") and name.endswith(".json"):
        return True
    return path.suffix.lower() in DENY_SUFFIXES
