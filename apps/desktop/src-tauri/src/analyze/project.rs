//! Analyze project use case (native Rust).

use super::docs::{document_entity, should_document};
use super::fs::{detect_languages, iter_source_files, language_by_suffix};
use super::go::{analyze_go_file, analyze_go_mod_deps};
use super::graph::build_graph;
use super::javascript::{analyze_js_ts_file, analyze_package_json};
use super::models::{
    empty_payload, ensure_within_root, entity_id, payload_with, relative_path, ExtractedEdge,
    ExtractedEntity,
};
use super::python::analyze_python_file;
use super::rust::{analyze_rust_file, resolve_rust_links};
use super::sql::{analyze_sql_file, resolve_sql_links};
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
            Some("rust") => analyze_rust_file(&root, &path)?,
            Some("sql") => analyze_sql_file(&root, &path)?,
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

fn resolve_imports(edges: &mut Vec<ExtractedEdge>, entities: &[ExtractedEntity]) {
    let modules: Vec<&ExtractedEntity> = entities.iter().filter(|e| e.kind == "module").collect();
    let mut extra = Vec::new();
    for edge in edges.iter_mut() {
        if edge.edge_type != "imports" {
            continue;
        }
        if edge.payload.get("rust_ref").is_some() || edge.payload.get("sql_ref").is_some() {
            continue;
        }
        let Some(name) = edge
            .payload
            .get("name")
            .and_then(|v| v.as_str())
            .map(str::to_string)
        else {
            continue;
        };
        let Some(source) = entities.iter().find(|e| e.id == edge.from_id) else {
            continue;
        };
        let targets = resolve_named_import(&name, source, &modules);
        let Some(first) = targets.first() else {
            continue;
        };
        edge.to_id = first.id.clone();
        edge.payload.insert("external".into(), json!(false));
        for target in targets.iter().skip(1) {
            let mut clone = edge.clone();
            clone.id = entity_id(&["import-extra", &edge.id, &target.id]);
            clone.to_id = target.id.clone();
            extra.push(clone);
        }
    }
    edges.extend(extra);
    resolve_rust_links(edges, entities);
    resolve_sql_links(edges, entities);
    link_go_packages(edges, entities);
}

fn resolve_named_import<'a>(
    name: &str,
    source: &ExtractedEntity,
    modules: &[&'a ExtractedEntity],
) -> Vec<&'a ExtractedEntity> {
    let js_family = matches!(source.language.as_str(), "javascript" | "typescript");
    let candidates: Vec<&ExtractedEntity> = modules
        .iter()
        .copied()
        .filter(|module| {
            let same_lang = module.language == source.language;
            let js_compat =
                js_family && matches!(module.language.as_str(), "javascript" | "typescript");
            (same_lang || js_compat)
                && module.payload.get("manifest").and_then(|v| v.as_bool()) != Some(true)
                && module.file_path != source.file_path
        })
        .collect();
    if source.language == "python" {
        return resolve_python_import(name, source, &candidates)
            .into_iter()
            .collect();
    }
    if source.language == "go" {
        return resolve_go_import(name, &candidates);
    }
    if js_family {
        return resolve_js_import(name, source, &candidates)
            .into_iter()
            .collect();
    }
    candidates
        .iter()
        .copied()
        .find(|module| module.qualified_name == name)
        .into_iter()
        .collect()
}

fn resolve_python_import<'a>(
    name: &str,
    source: &ExtractedEntity,
    candidates: &[&'a ExtractedEntity],
) -> Option<&'a ExtractedEntity> {
    let wanted = if name.starts_with('.') {
        python_absolute_from_relative(name, &source.qualified_name)
            .unwrap_or_else(|| name.to_string())
    } else {
        name.to_string()
    };
    best_python_module(&wanted, candidates)
}

fn python_absolute_from_relative(name: &str, source_qname: &str) -> Option<String> {
    if !name.starts_with('.') {
        return None;
    }
    let dots = name.chars().take_while(|ch| *ch == '.').count();
    let rest = name[dots..].trim_matches('.');
    let mut parts: Vec<&str> = source_qname
        .split('.')
        .filter(|part| !part.is_empty())
        .collect();
    for _ in 0..dots {
        parts.pop()?;
    }
    if !rest.is_empty() {
        parts.extend(rest.split('.').filter(|part| !part.is_empty()));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("."))
    }
}

fn push_probe(probes: &mut Vec<String>, value: &str) {
    let value = value.trim_matches('.');
    if !value.is_empty() && !probes.iter().any(|probe| probe == value) {
        probes.push(value.to_string());
    }
}

fn python_probes(wanted: &str) -> Vec<String> {
    let mut probes = Vec::new();
    push_probe(&mut probes, wanted);
    if let Some((parent, _)) = wanted.rsplit_once('.') {
        push_probe(&mut probes, parent);
    }
    let seeds = probes.clone();
    for seed in seeds {
        let parts: Vec<&str> = seed.split('.').filter(|part| !part.is_empty()).collect();
        for index in 1..parts.len() {
            push_probe(&mut probes, &parts[index..].join("."));
        }
    }
    probes
}

fn python_score(module: &ExtractedEntity, wanted: &str) -> Option<i32> {
    if wanted.is_empty() {
        return None;
    }
    let qualified = module.qualified_name.as_str();
    if qualified == wanted {
        return Some(1000);
    }
    let as_path = wanted.replace('.', "/");
    let file = module.file_path.as_str();
    if file == format!("{as_path}.py") || file.ends_with(&format!("/{as_path}.py")) {
        return Some(800);
    }
    if file == format!("{as_path}/__init__.py")
        || file.ends_with(&format!("/{as_path}/__init__.py"))
    {
        return Some(800);
    }
    if qualified.ends_with(&format!(".{wanted}")) {
        return Some(if wanted.contains('.') { 700 } else { 400 });
    }
    None
}

fn best_python_module<'a>(
    wanted: &str,
    candidates: &[&'a ExtractedEntity],
) -> Option<&'a ExtractedEntity> {
    let probes = python_probes(wanted);
    let mut scored = Vec::new();
    for module in candidates {
        let mut best: Option<i32> = None;
        for probe in &probes {
            if let Some(score) = python_score(module, probe) {
                let weighted = score + probe.len() as i32;
                best = Some(best.map_or(weighted, |current| current.max(weighted)));
            }
        }
        if let Some(score) = best {
            scored.push((*module, score));
        }
    }
    let max = scored.iter().map(|(_, score)| *score).max()?;
    let winners: Vec<_> = scored
        .into_iter()
        .filter(|(_, score)| *score == max)
        .map(|(module, _)| module)
        .collect();
    if winners.len() == 1 || max >= 800 {
        winners.first().copied()
    } else {
        None
    }
}

fn resolve_go_import<'a>(
    name: &str,
    candidates: &[&'a ExtractedEntity],
) -> Vec<&'a ExtractedEntity> {
    let exact: Vec<_> = candidates
        .iter()
        .copied()
        .filter(|module| module.qualified_name == name)
        .collect();
    if !exact.is_empty() {
        return exact;
    }
    if !name.contains('/') {
        return Vec::new();
    }
    let suffix = format!("/{name}");
    let by_suffix: Vec<_> = candidates
        .iter()
        .copied()
        .filter(|module| module.qualified_name.ends_with(&suffix))
        .collect();
    if !by_suffix.is_empty() {
        return by_suffix;
    }
    let last = name.rsplit('/').next().unwrap_or(name);
    let mut dirs: std::collections::BTreeMap<String, Vec<&ExtractedEntity>> =
        std::collections::BTreeMap::new();
    for module in candidates {
        let dir = std::path::Path::new(&module.file_path)
            .parent()
            .map(|path| path.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let dir_name = dir.rsplit('/').next().unwrap_or(&dir);
        if dir_name == last {
            dirs.entry(dir).or_default().push(*module);
        }
    }
    if dirs.len() == 1 {
        dirs.into_values().next().unwrap_or_default()
    } else {
        Vec::new()
    }
}

fn link_go_packages(edges: &mut Vec<ExtractedEdge>, entities: &[ExtractedEntity]) {
    let mut groups: std::collections::BTreeMap<String, Vec<&ExtractedEntity>> =
        std::collections::BTreeMap::new();
    for entity in entities
        .iter()
        .filter(|entity| entity.kind == "module" && entity.language == "go")
    {
        let dir = std::path::Path::new(&entity.file_path)
            .parent()
            .map(|path| path.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        let key = format!("{dir}|{}", entity.qualified_name);
        groups.entry(key).or_default().push(entity);
    }
    for group in groups.values_mut() {
        group.sort_by(|a, b| a.file_path.cmp(&b.file_path));
        if group.len() < 2 {
            continue;
        }
        let hub = group[0];
        for other in group.iter().skip(1) {
            if edges.iter().any(|edge| {
                edge.edge_type == "imports"
                    && ((edge.from_id == hub.id && edge.to_id == other.id)
                        || (edge.from_id == other.id && edge.to_id == hub.id))
            }) {
                continue;
            }
            edges.push(ExtractedEdge {
                id: entity_id(&["go-pkg", &hub.file_path, &other.file_path]),
                from_id: hub.id.clone(),
                to_id: other.id.clone(),
                edge_type: "imports".into(),
                payload: payload_with(&[
                    ("name", json!(hub.qualified_name)),
                    ("relation", json!("package")),
                    ("external", json!(false)),
                ]),
            });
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
