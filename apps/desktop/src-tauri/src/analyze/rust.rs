//! Rust outline: modules, top-level items, and file links from `mod` / `use`.

use super::models::{
    empty_payload, entity_id, payload_with, relative_path, ExtractedEdge, ExtractedEntity,
};
use regex::Regex;
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::OnceLock;

pub fn analyze_rust_file(
    root: &Path,
    path: &Path,
) -> Result<(Vec<ExtractedEntity>, Vec<ExtractedEdge>), String> {
    let rel = relative_path(root, path);
    let source = std::fs::read_to_string(path).unwrap_or_default();
    let cleaned = strip_rust_comments(&source);
    let module_id = entity_id(&["module", "rust", &rel]);
    let line_end = source.lines().count().max(1) as u32;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("mod")
        .to_string();
    let mut entities = vec![ExtractedEntity {
        id: module_id.clone(),
        kind: "module".into(),
        name: stem,
        qualified_name: rel.trim_end_matches(".rs").replace('/', "."),
        file_path: rel.clone(),
        line_start: 1,
        line_end,
        language: "rust".into(),
        payload: empty_payload(),
    }];
    let mut edges = Vec::new();

    for (name, lineno) in mod_decls(&cleaned) {
        edges.push(ExtractedEdge {
            id: entity_id(&["rust-mod", &rel, &lineno.to_string(), &name]),
            from_id: module_id.clone(),
            to_id: entity_id(&["ext", "rust-mod", &rel, &name]),
            edge_type: "imports".into(),
            payload: payload_with(&[
                ("name", json!(name)),
                ("rust_ref", json!("mod")),
                ("relation", json!("module")),
                ("external", json!(true)),
            ]),
        });
    }
    for (path_use, lineno) in use_paths(&cleaned) {
        edges.push(ExtractedEdge {
            id: entity_id(&["rust-use", &rel, &lineno.to_string(), &path_use]),
            from_id: module_id.clone(),
            to_id: entity_id(&["ext", "rust-use", &rel, &path_use]),
            edge_type: "imports".into(),
            payload: payload_with(&[
                ("name", json!(path_use)),
                ("rust_ref", json!("use")),
                ("relation", json!("import")),
                ("external", json!(true)),
            ]),
        });
    }

    for (kind, name, lineno) in top_level_items(&cleaned) {
        let id = entity_id(&["rust-item", &rel, kind, &name, &lineno.to_string()]);
        entities.push(ExtractedEntity {
            id: id.clone(),
            kind: kind.into(),
            name,
            qualified_name: format!("{rel}::{lineno}"),
            file_path: rel.clone(),
            line_start: lineno,
            line_end: lineno,
            language: "rust".into(),
            payload: empty_payload(),
        });
        edges.push(ExtractedEdge {
            id: entity_id(&["contains", &module_id, &id]),
            from_id: module_id.clone(),
            to_id: id,
            edge_type: "contains".into(),
            payload: empty_payload(),
        });
    }

    Ok((entities, edges))
}

pub fn resolve_rust_links(edges: &mut [ExtractedEdge], entities: &[ExtractedEntity]) {
    let files: HashSet<String> = entities
        .iter()
        .filter(|entity| entity.language == "rust" && entity.kind == "module")
        .map(|entity| entity.file_path.clone())
        .collect();
    let by_path: HashMap<&str, &ExtractedEntity> = entities
        .iter()
        .filter(|entity| entity.language == "rust" && entity.kind == "module")
        .map(|entity| (entity.file_path.as_str(), entity))
        .collect();
    for edge in edges.iter_mut() {
        let Some(kind) = edge.payload.get("rust_ref").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(source) = entities.iter().find(|entity| entity.id == edge.from_id) else {
            continue;
        };
        let Some(name) = edge.payload.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        let target_path = if kind == "mod" {
            find_module_file(&module_dir(&source.file_path), name, &files)
        } else {
            resolve_use_path(&source.file_path, name, &files)
        };
        let Some(target_path) = target_path else {
            continue;
        };
        if target_path == source.file_path {
            continue;
        }
        let Some(target) = by_path.get(target_path.as_str()) else {
            continue;
        };
        edge.to_id = target.id.clone();
        edge.payload.insert("external".into(), json!(false));
    }
}

fn mod_decls(source: &str) -> Vec<(String, u32)> {
    mod_re()
        .captures_iter(source)
        .filter_map(|caps| {
            let name = caps.get(1)?.as_str().to_string();
            let lineno = line_at(source, caps.get(0)?.start());
            Some((name, lineno))
        })
        .collect()
}

fn use_paths(source: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    for caps in use_re().captures_iter(source) {
        let lineno = line_at(source, caps.get(0).map(|m| m.start()).unwrap_or(0));
        let raw = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        for path in expand_use(raw) {
            if path.is_empty() || path == "self" || path == "super" || path == "crate" {
                continue;
            }
            out.push((path, lineno));
        }
    }
    out
}

fn top_level_items(source: &str) -> Vec<(&'static str, String, u32)> {
    let mut out = Vec::new();
    for caps in fn_re().captures_iter(source) {
        if let Some(name) = caps.get(1).map(|m| m.as_str()) {
            out.push((
                "function",
                name.to_string(),
                line_at(source, caps.get(0).map(|m| m.start()).unwrap_or(0)),
            ));
        }
    }
    for caps in type_re().captures_iter(source) {
        let kind = match caps.get(1).map(|m| m.as_str()) {
            Some("struct") => "struct",
            Some("enum") => "enum",
            Some("trait") => "trait",
            _ => continue,
        };
        if let Some(name) = caps.get(2).map(|m| m.as_str()) {
            out.push((
                kind,
                name.to_string(),
                line_at(source, caps.get(0).map(|m| m.start()).unwrap_or(0)),
            ));
        }
    }
    out
}

fn expand_use(path: &str) -> Vec<String> {
    let path = path
        .split(" as ")
        .next()
        .unwrap_or(path)
        .trim()
        .trim_end_matches(';');
    if let Some(open) = path.find('{') {
        let prefix = path[..open].trim().trim_end_matches("::").trim();
        let close = path.rfind('}').unwrap_or(path.len());
        return split_top_commas(&path[open + 1..close])
            .into_iter()
            .flat_map(|part| {
                let part = part.trim().trim_end_matches(';');
                if part.is_empty() {
                    return Vec::new();
                }
                let full = if prefix.is_empty() {
                    part.to_string()
                } else {
                    format!("{prefix}::{part}")
                };
                expand_use(&full)
            })
            .collect();
    }
    let path = path
        .trim()
        .trim_matches(|c: char| c == '{' || c == '}' || c == ',');
    if path.is_empty() {
        Vec::new()
    } else {
        vec![path.to_string()]
    }
}

fn split_top_commas(input: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth: i32 = 0;
    let mut start = 0;
    for (index, ch) in input.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(&input[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    parts.push(&input[start..]);
    parts
}

fn resolve_use_path(start_file: &str, path: &str, files: &HashSet<String>) -> Option<String> {
    let mut segments: Vec<&str> = path
        .split("::")
        .map(str::trim)
        .filter(|segment| !segment.is_empty() && *segment != "*")
        .collect();
    if segments.is_empty() {
        return None;
    }
    let mut current = match segments[0] {
        "crate" => {
            segments.remove(0);
            crate_root_file(start_file, files)?
        }
        "self" => {
            segments.remove(0);
            start_file.to_string()
        }
        "super" => {
            let mut file = start_file.to_string();
            while segments.first().copied() == Some("super") {
                segments.remove(0);
                file = parent_module_file(&file, files)?;
            }
            file
        }
        _ => crate_root_file(start_file, files)?,
    };
    let mut last_file = current.clone();
    for segment in segments {
        let dir = module_dir(&current);
        match find_module_file(&dir, segment, files) {
            Some(next) => {
                current = next.clone();
                last_file = next;
            }
            None => break,
        }
    }
    if last_file == start_file {
        None
    } else {
        Some(last_file)
    }
}

fn crate_root_dir(file: &str, files: &HashSet<String>) -> String {
    let mut best = String::new();
    let mut found = false;
    for candidate in files {
        let name = file_name(candidate);
        if name != "lib.rs" && name != "main.rs" {
            continue;
        }
        let dir = parent_of(candidate);
        let inside = file == candidate
            || if dir.is_empty() {
                !file.contains('/')
            } else {
                file.starts_with(&format!("{dir}/"))
            };
        if inside && (!found || dir.len() >= best.len()) {
            best = dir;
            found = true;
        }
    }
    best
}

fn crate_root_file(file: &str, files: &HashSet<String>) -> Option<String> {
    let root = crate_root_dir(file, files);
    let lib = join_path(&root, "lib.rs");
    let main = join_path(&root, "main.rs");
    if files.contains(&lib) {
        Some(lib)
    } else if files.contains(&main) {
        Some(main)
    } else {
        None
    }
}

fn parent_module_file(file: &str, files: &HashSet<String>) -> Option<String> {
    let name = file_name(file);
    let parent = parent_of(file);
    if name == "mod.rs" {
        let stem = file_name(&parent);
        let grand = parent_of(&parent);
        let as_file = join_path(&grand, &format!("{stem}.rs"));
        if files.contains(&as_file) {
            return Some(as_file);
        }
        let grand_mod = join_path(&grand, "mod.rs");
        if files.contains(&grand_mod) {
            return Some(grand_mod);
        }
        return crate_root_file(file, files);
    }
    let mod_rs = join_path(&parent, "mod.rs");
    if files.contains(&mod_rs) && mod_rs != file {
        return Some(mod_rs);
    }
    if !parent.is_empty() {
        let stem = file_name(&parent);
        let grand = parent_of(&parent);
        let as_file = join_path(&grand, &format!("{stem}.rs"));
        if files.contains(&as_file) {
            return Some(as_file);
        }
    }
    let root = crate_root_file(file, files)?;
    if root == file {
        None
    } else {
        Some(root)
    }
}

fn module_dir(file: &str) -> String {
    let name = file_name(file);
    let parent = parent_of(file);
    if name == "mod.rs" || name == "lib.rs" || name == "main.rs" {
        parent
    } else {
        let stem = name.trim_end_matches(".rs");
        join_path(&parent, stem)
    }
}

fn find_module_file(dir: &str, name: &str, files: &HashSet<String>) -> Option<String> {
    let file = join_path(dir, &format!("{name}.rs"));
    let module = join_path(&join_path(dir, name), "mod.rs");
    if files.contains(&file) {
        Some(file)
    } else if files.contains(&module) {
        Some(module)
    } else {
        None
    }
}

fn parent_of(path: &str) -> String {
    match path.rsplit_once('/') {
        Some((parent, _)) => parent.to_string(),
        None => String::new(),
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn join_path(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_string()
    } else {
        format!("{dir}/{name}")
    }
}

fn strip_rust_comments(source: &str) -> String {
    let mut out = String::new();
    let mut chars = source.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '/' && chars.peek() == Some(&'/') {
            chars.next();
            for next in chars.by_ref() {
                if next == '\n' {
                    out.push('\n');
                    break;
                }
            }
            continue;
        }
        if ch == '/' && chars.peek() == Some(&'*') {
            chars.next();
            while let Some(next) = chars.next() {
                if next == '*' && chars.peek() == Some(&'/') {
                    chars.next();
                    break;
                }
                if next == '\n' {
                    out.push('\n');
                }
            }
            continue;
        }
        out.push(ch);
    }
    out
}

fn line_at(source: &str, index: usize) -> u32 {
    (source[..index.min(source.len())]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        + 1) as u32
}

fn mod_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?m)^(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_]\w*)\s*;").unwrap()
    })
}

fn use_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)(?m)^(?:pub(?:\([^)]*\))?\s+)?use\s+(.*?);").unwrap())
}

fn fn_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?m)^(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+([A-Za-z_]\w*)").unwrap()
    })
}

fn type_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?m)^(?:pub(?:\([^)]*\))?\s+)?(struct|enum|trait)\s+([A-Za-z_]\w*)").unwrap()
    })
}
