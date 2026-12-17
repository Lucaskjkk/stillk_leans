//! Analyze project use case (native Rust).

use super::docs::{document_entity, should_document};
use super::fs::{detect_languages, iter_source_files, language_by_suffix};
use super::go::{analyze_go_file, analyze_go_mod_deps};
use super::graph::build_graph;
use super::javascript::{analyze_js_ts_file, analyze_package_json};
use super::models::{
    empty_payload, ensure_within_root, entity_id, relative_path, ExtractedEdge, ExtractedEntity,
};
use super::python::analyze_python_file;
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use uuid::Uuid;

pub fn analyze_project(
    root_path: &str,
    exclude_paths: &[String],
) -> Result<Map<String, Value>, String> {
    let root = ensure_within_root(
        std::path::Path::new(root_path),
        std::path::Path::new(root_path),
    )?;
    if !root.is_dir() {
        return Err(format!("project root not found: {root_path}"));
    }

    let languages = detect_languages(&root);
    let mut entities: Vec<ExtractedEntity> = Vec::new();
    let mut edges: Vec<ExtractedEdge> = Vec::new();
    let mut seen_ids: HashSet<String> = HashSet::new();
    let exclude: HashSet<String> = exclude_paths.iter().map(|p| p.replace('\\', "/")).collect();

    let (go_mod_entities, go_mod_edges, _root_module) = analyze_go_mod_deps(&root);
    for entity in go_mod_entities {
        if seen_ids.insert(entity.id.clone()) {
            entities.push(entity);
        }
    }
    edges.extend(go_mod_edges);

    let (pkg_entities, pkg_edges) = analyze_package_json(&root);
    for entity in pkg_entities {
        if seen_ids.insert(entity.id.clone()) {
            entities.push(entity);
        }
    }
    edges.extend(pkg_edges);

    for path in iter_source_files(&root, 5000) {
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if exclude
            .iter()
            .any(|ex| rel == *ex || rel.starts_with(&(ex.trim_end_matches('/').to_string() + "/")))
        {
            continue;
        }
        let suffix = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let lang = language_by_suffix(&suffix);
        let (file_entities, file_edges) = match lang {
            Some("python") if suffix == "pyi" => continue,
            Some("python") => analyze_python_file(&root, &path)?,
            Some("go") => analyze_go_file(&root, &path, None)?,
            Some("javascript") | Some("typescript") => analyze_js_ts_file(&root, &path)?,
            Some(language) => file_marker(&root, &path, language),
            None => continue,
        };
        for entity in file_entities {
            if seen_ids.insert(entity.id.clone()) {
                entities.push(entity);
            }
        }
        edges.extend(file_edges);
    }

    resolve_imports(&mut edges, &entities);

    let documents: Vec<Value> = entities
        .iter()
        .filter(|e| should_document(&e.kind))
        .map(|e| Value::Object(document_entity(e)))
        .collect();
    let graph = build_graph(&entities, &edges);
    let run_id = Uuid::new_v4().to_string();

    let entity_values: Vec<Value> = entities
        .iter()
        .map(|e| {
            json!({
                "id": e.id,
                "kind": e.kind,
                "name": e.name,
                "qualified_name": e.qualified_name,
                "file_path": e.file_path,
                "line_start": e.line_start,
                "line_end": e.line_end,
                "language": e.language,
                "payload": e.payload,
            })
        })
        .collect();

    let edge_values: Vec<Value> = edges
        .iter()
        .filter(|e| e.edge_type != "uses_name")
        .map(|e| {
            json!({
                "id": e.id,
                "from_id": e.from_id,
                "to_id": e.to_id,
                "edge_type": e.edge_type,
                "payload": e.payload,
            })
        })
        .collect();

    let name_uses: Vec<Value> = edges
        .iter()
        .filter(|e| e.edge_type == "uses_name")
        .map(|e| {
            json!({
                "id": e.id,
                "from_id": e.from_id,
                "to_id": e.to_id,
                "edge_type": e.edge_type,
                "payload": e.payload,
            })
        })
        .collect();

    let file_count = entities
        .iter()
        .filter(|e| e.kind == "module")
        .map(|e| e.file_path.as_str())
        .collect::<HashSet<_>>()
        .len();

    let mut out = Map::new();
    out.insert("run_id".into(), json!(run_id));
    out.insert("languages".into(), Value::Object(languages));
    out.insert("entities".into(), Value::Array(entity_values));
    out.insert("edges".into(), Value::Array(edge_values));
    out.insert("name_uses".into(), Value::Array(name_uses));
    out.insert("documents".into(), Value::Array(documents));
    out.insert("graph".into(), Value::Object(graph));
    out.insert(
        "stats".into(),
        json!({
            "entity_count": entities.len(),
            "edge_count": edges.len(),
            "document_count": entities.iter().filter(|e| should_document(&e.kind)).count(),
            "file_count": file_count,
            "engine": "rust",
        }),
    );
    Ok(out)
}

fn file_marker(
    root: &std::path::Path,
    path: &std::path::Path,
    language: &str,
) -> (Vec<ExtractedEntity>, Vec<ExtractedEdge>) {
    let rel = relative_path(root, path);
    let name = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(language)
        .to_string();
    let entity = ExtractedEntity {
        id: entity_id(&["module", language, &rel]),
        kind: "module".into(),
        name,
        qualified_name: rel.replace('/', "."),
        file_path: rel,
        line_start: 1,
        line_end: 1,
        language: language.into(),
        payload: empty_payload(),
    };
    (vec![entity], vec![])
}

fn resolve_imports(edges: &mut [ExtractedEdge], entities: &[ExtractedEntity]) {
    let modules: Vec<&ExtractedEntity> = entities.iter().filter(|e| e.kind == "module").collect();
    for edge in edges.iter_mut() {
        if edge.edge_type != "imports" {
            continue;
        }
        let Some(name) = edge.payload.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        let source = entities.iter().find(|e| e.id == edge.from_id);
        let source_lang = source.map(|s| s.language.as_str());
        let js_family = matches!(source_lang, Some("javascript") | Some("typescript"));
        let candidates: Vec<&ExtractedEntity> = modules
            .iter()
            .copied()
            .filter(|m| {
                let same_lang = Some(m.language.as_str()) == source_lang;
                let js_compat =
                    js_family && matches!(m.language.as_str(), "javascript" | "typescript");
                (same_lang || js_compat)
                    && m.payload.get("manifest").and_then(|v| v.as_bool()) != Some(true)
            })
            .collect();
        let mut target = candidates
            .iter()
            .find(|m| m.qualified_name == name)
            .copied();
        if target.is_none() && source_lang == Some("python") {
            if let Some((parent, _)) = name.rsplit_once('.') {
                target = candidates
                    .iter()
                    .find(|m| m.qualified_name == parent)
                    .copied();
            }
        }
        if target.is_none() && js_family {
            if let Some(src) = source {
                target = resolve_js_import(name, src, &candidates);
            }
        }
        if let Some(t) = target {
            edge.to_id = t.id.clone();
            edge.payload.insert("external".into(), json!(false));
        }
    }
}

fn resolve_js_import<'a>(
    name: &str,
    source: &ExtractedEntity,
    candidates: &[&'a ExtractedEntity],
) -> Option<&'a ExtractedEntity> {
    // Bare / package imports stay external unless qname matches exactly.
    if !name.starts_with('.') && !name.starts_with('/') {
        return candidates
            .iter()
            .find(|m| m.qualified_name == name)
            .copied();
    }
    let src_dir = std::path::Path::new(&source.file_path)
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let joined = if name.starts_with('/') {
        std::path::PathBuf::from(name.trim_start_matches('/'))
    } else {
        src_dir.join(name)
    };
    let norm = joined
        .components()
        .fold(std::path::PathBuf::new(), |mut acc, c| {
            match c {
                std::path::Component::ParentDir => {
                    acc.pop();
                }
                std::path::Component::CurDir => {}
                other => acc.push(other),
            }
            acc
        })
        .to_string_lossy()
        .replace('\\', "/");
    let suffixes = [
        "",
        ".ts",
        ".tsx",
        ".mts",
        ".cts",
        ".js",
        ".jsx",
        ".mjs",
        ".cjs",
        "/index",
        "/index.ts",
        "/index.tsx",
        "/index.mts",
        "/index.cts",
        "/index.js",
        "/index.jsx",
        "/index.mjs",
        "/index.cjs",
    ];
    for suffix in suffixes {
        let candidate = format!("{norm}{suffix}");
        let mut q = candidate.clone();
        for ext in [".tsx", ".mts", ".cts", ".ts", ".jsx", ".mjs", ".cjs", ".js"] {
            if let Some(stripped) = q.strip_suffix(ext) {
                q = stripped.to_string();
                break;
            }
        }
        if let Some(stripped) = q.strip_suffix("/index") {
            q = stripped.to_string();
        }
        let q = q.replace('/', ".");
        if let Some(m) = candidates
            .iter()
            .find(|m| m.qualified_name == q || m.file_path == candidate)
        {
            return Some(*m);
        }
    }
    None
}
