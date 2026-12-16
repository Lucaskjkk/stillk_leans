//! Shared extracted entity/edge shapes.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha1::{Digest, Sha1};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedEntity {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub qualified_name: String,
    pub file_path: String,
    pub line_start: u32,
    pub line_end: u32,
    pub language: String,
    pub payload: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedEdge {
    pub id: String,
    pub from_id: String,
    pub to_id: String,
    pub edge_type: String,
    pub payload: Map<String, Value>,
}

pub fn entity_id(parts: &[&str]) -> String {
    let raw = parts.join("|");
    let digest = Sha1::digest(raw.as_bytes());
    hex::encode(&digest[..8])
}

pub fn relative_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

pub fn ensure_within_root(root: &Path, candidate: &Path) -> Result<PathBuf, String> {
    let root_resolved = root
        .canonicalize()
        .map_err(|e| format!("project root not found: {e}"))?;
    let resolved = candidate
        .canonicalize()
        .map_err(|e| format!("path not found: {e}"))?;
    if resolved != root_resolved && !resolved.starts_with(&root_resolved) {
        return Err(format!(
            "path escapes project root: {}",
            candidate.display()
        ));
    }
    Ok(resolved)
}

pub fn empty_payload() -> Map<String, Value> {
    Map::new()
}

pub fn payload_with(pairs: &[(&str, Value)]) -> Map<String, Value> {
    let mut map = Map::new();
    for (k, v) in pairs {
        map.insert((*k).to_string(), v.clone());
    }
    map
}
