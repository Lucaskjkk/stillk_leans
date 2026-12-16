//! Safe filesystem walking under a project root.

use super::deny::{is_denied_dir, is_denied_file};
use super::models::ensure_within_root;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub fn language_by_suffix(suffix: &str) -> Option<&'static str> {
    match suffix {
        "py" => Some("python"),
        "pyi" => Some("python"),
        "go" => Some("go"),
        "js" | "jsx" => Some("javascript"),
        "ts" | "tsx" => Some("typescript"),
        "sql" => Some("sql"),
        "rs" => Some("rust"),
        _ => None,
    }
}

pub fn is_safe_project_file(root: &Path, path: &Path) -> bool {
    let Ok(resolved) = ensure_within_root(root, path) else {
        return false;
    };
    let Ok(rel) = resolved.strip_prefix(
        root.canonicalize()
            .unwrap_or_else(|_| root.to_path_buf()),
    ) else {
        return false;
    };
    let parts: Vec<_> = rel.components().collect();
    if parts.len() > 1 {
        for part in &parts[..parts.len() - 1] {
            if let std::path::Component::Normal(name) = part {
                if is_denied_dir(&name.to_string_lossy()) {
                    return false;
                }
            }
        }
    }
    !is_denied_file(&resolved) && !is_denied_file(path)
}

pub fn iter_source_files(root: &Path, max_files: usize) -> Vec<PathBuf> {
    let Ok(root) = root.canonicalize() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in WalkDir::new(&root).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if !path.is_file() || path.is_symlink() {
            continue;
        }
        let Ok(rel) = path.strip_prefix(&root) else {
            continue;
        };
        let mut denied = false;
        for part in rel.components() {
            if let std::path::Component::Normal(name) = part {
                // skip file name itself for dir deny
                if part == rel.components().next_back().unwrap() {
                    break;
                }
                if is_denied_dir(&name.to_string_lossy()) {
                    denied = true;
                    break;
                }
            }
        }
        if denied || is_denied_file(path) {
            continue;
        }
        let suffix = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if language_by_suffix(&suffix).is_none() {
            continue;
        }
        if !is_safe_project_file(&root, path) {
            continue;
        }
        out.push(path.to_path_buf());
        if out.len() >= max_files {
            break;
        }
    }
    out
}

pub fn detect_languages(root: &Path) -> Map<String, Value> {
    let mut counts: HashMap<String, u64> = HashMap::new();
    for path in iter_source_files(root, 5000) {
        let suffix = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if let Some(lang) = language_by_suffix(&suffix) {
            *counts.entry(lang.to_string()).or_insert(0) += 1;
        }
    }
    let mut ordered: Vec<_> = counts.iter().collect();
    ordered.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    let languages: Vec<Value> = ordered
        .iter()
        .map(|(name, _)| Value::String((*name).clone()))
        .collect();
    let primary = languages.first().cloned().unwrap_or(Value::Null);
    let counts_obj: Map<String, Value> = counts
        .into_iter()
        .map(|(k, v)| (k, json!(v)))
        .collect();
    let mut out = Map::new();
    out.insert("languages".into(), Value::Array(languages));
    out.insert("primary".into(), primary);
    out.insert("counts".into(), Value::Object(counts_obj));
    out
}
