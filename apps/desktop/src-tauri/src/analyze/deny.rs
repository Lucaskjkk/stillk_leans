//! Path deny list for safe static analysis.

use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;

fn deny_dirs() -> &'static HashSet<&'static str> {
    static DIRS: OnceLock<HashSet<&'static str>> = OnceLock::new();
    DIRS.get_or_init(|| {
        HashSet::from([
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
        ])
    })
}

const DENY_SUFFIXES: &[&str] = &[".pyc", ".pyo", ".so", ".dylib", ".dll", ".exe", ".bin"];

pub fn is_denied_dir(name: &str) -> bool {
    deny_dirs().contains(name) || name.starts_with('.')
}

pub fn is_denied_file(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if name == ".env" || name.starts_with(".env.") {
        return true;
    }
    if name.ends_with(".pem")
        || name.ends_with(".key")
        || name.ends_with(".p12")
        || name.ends_with(".pfx")
    {
        return true;
    }
    if name.starts_with("id_rsa") {
        return true;
    }
    if name.starts_with("service-account") && name.ends_with(".json") {
        return true;
    }
    let suffix = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_ascii_lowercase()))
        .unwrap_or_default();
    DENY_SUFFIXES.contains(&suffix.as_str())
}
