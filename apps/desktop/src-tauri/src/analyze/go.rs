//! Go outline analyzer (static). Never executes code.

use super::deny::is_denied_dir;
use super::models::{entity_id, payload_with, relative_path, ExtractedEdge, ExtractedEntity};
use regex::Regex;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

fn package_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?m)^package\s+([A-Za-z_]\w*)\b").unwrap())
}

fn import_single_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?m)^import\s+(?:([A-Za-z_]\w*|\.|_)\s+)?"([^"]+)""#).unwrap()
    })
}

fn import_block_head_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?m)^import\s*\(").unwrap())
}

fn import_line_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?m)^\s*(?:([A-Za-z_]\w*|\.|_)\s+)?"([^"]+)""#).unwrap())
}

fn type_struct_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?m)^type\s+(?P<name>[A-Za-z_]\w*)(?:\[[^\]]+\])?\s+(?P<kind>struct|interface)\b",
        )
        .unwrap()
    })
}

fn type_block_head_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?m)^type\s*\(").unwrap())
}

fn type_spec_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?m)^\s*(?P<name>[A-Za-z_]\w*)(?:\[[^\]]+\])?\s+(?P<body>.+)$").unwrap()
    })
}

fn func_head_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?m)^func\s+(?:\((?P<recv>[^)]*)\)\s*)?(?P<name>[A-Za-z_]\w*)\s*(?:\[[^\]]*\]\s*)?\(",
        )
        .unwrap()
    })
}

fn go_mod_module_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?m)^module\s+(\S+)").unwrap())
}

fn go_mod_require_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?m)^\s*([A-Za-z0-9.\-_~/]+)\s+v[\w.\-+]+").unwrap())
}

fn ident_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b([A-Za-z_]\w*)\b").unwrap())
}

fn line_at(source: &str, index: usize) -> u32 {
    (source[..index.min(source.len())]
        .bytes()
        .filter(|b| *b == b'\n')
        .count()
        + 1) as u32
}

fn balanced_close(source: &str, open_index: usize, opener: char, closer: char) -> Option<usize> {
    let bytes = source.as_bytes();
    if open_index >= bytes.len() || bytes[open_index] as char != opener {
        return None;
    }
    let mut depth = 1usize;
    let mut i = open_index + 1;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch == opener {
            depth += 1;
        } else if ch == closer {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn find_opening_brace(source: &str, mut index: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    while index < bytes.len() {
        match bytes[index] as char {
            ' ' | '\t' | '\r' | '\n' => index += 1,
            '{' => return Some(index),
            _ => return None,
        }
    }
    None
}

fn parse_go_mod(directory: &Path) -> (Option<String>, Vec<String>, bool) {
    let path = directory.join("go.mod");
    if path.is_symlink() {
        return (None, Vec::new(), true);
    }
    if !path.is_file() {
        return (None, Vec::new(), false);
    }
    let Ok(text) = std::fs::read_to_string(&path) else {
        return (None, Vec::new(), true);
    };
    let module = go_mod_module_re()
        .captures(&text)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_string()));
    let mut deps = Vec::new();
    let mut in_require = false;
    for line in text.lines() {
        let stripped = line.trim();
        if stripped.starts_with("require (") {
            in_require = true;
            continue;
        }
        if in_require {
            if stripped == ")" {
                in_require = false;
                continue;
            }
            if let Some(c) = go_mod_require_re().captures(stripped) {
                deps.push(c[1].to_string());
            }
            continue;
        }
        if let Some(rest) = stripped.strip_prefix("require ") {
            if let Some(c) = go_mod_require_re().captures(rest) {
                deps.push(c[1].to_string());
            }
        }
    }
    (module, deps, false)
}

fn module_dir_for_file(root: &Path, file_path: &Path) -> Option<PathBuf> {
    let root_resolved = root.canonicalize().ok()?;
    let mut current = file_path.parent()?.canonicalize().ok()?;
    loop {
        let (module, _, blocked) = parse_go_mod(&current);
        if blocked {
            return None;
        }
        if module.is_some() {
            return Some(current);
        }
        if current == root_resolved {
            return None;
        }
        let parent = current.parent()?.to_path_buf();
        if parent == current {
            return None;
        }
        if !parent.starts_with(&root_resolved) && parent != root_resolved {
            return None;
        }
        current = parent;
    }
}

fn package_qname(module_path: Option<&str>, rel_to_module: &str, package: &str) -> String {
    let parent = Path::new(rel_to_module)
        .parent()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default();
    if parent.is_empty() || parent == "." {
        return module_path.unwrap_or(package).to_string();
    }
    if let Some(module_path) = module_path {
        format!("{module_path}/{parent}")
    } else {
        parent.replace('/', ".")
    }
}

pub fn analyze_go_mod_deps(
    root: &Path,
) -> (Vec<ExtractedEntity>, Vec<ExtractedEdge>, Option<String>) {
    let mut entities = Vec::new();
    let mut edges = Vec::new();
    let mut root_module = None;
    let Ok(root_canon) = root.canonicalize() else {
        return (entities, edges, None);
    };

    let mut mod_files: Vec<PathBuf> = walkdir::WalkDir::new(&root_canon)
        .into_iter()
        .filter_map(|e| e.ok())
        .map(|e| e.into_path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()) == Some("go.mod") && !p.is_symlink())
        .collect();
    mod_files.sort_by_key(|p| p.strip_prefix(&root_canon).map(|r| r.components().count()).unwrap_or(99));

    for mod_path in mod_files {
        let Ok(rel_parts) = mod_path.strip_prefix(&root_canon) else {
            continue;
        };
        if rel_parts
            .components()
            .filter_map(|c| match c {
                std::path::Component::Normal(n) => Some(n.to_string_lossy().to_string()),
                _ => None,
            })
            .take(rel_parts.components().count().saturating_sub(1))
            .any(|n| is_denied_dir(&n))
        {
            continue;
        }
        let directory = mod_path.parent().unwrap_or(Path::new("."));
        let (module_path, deps, blocked) = parse_go_mod(directory);
        if blocked {
            continue;
        }
        if directory.canonicalize().ok().as_ref() == Some(&root_canon) {
            root_module = module_path.clone();
        }
        if module_path.is_none() && deps.is_empty() {
            continue;
        }
        let mod_rel = relative_path(&root_canon, &mod_path);
        let mod_id = entity_id(&["module", &mod_rel]);
        entities.push(ExtractedEntity {
            id: mod_id.clone(),
            kind: "module".into(),
            name: "go.mod".into(),
            qualified_name: module_path.clone().unwrap_or_else(|| mod_rel.clone()),
            file_path: mod_rel.clone(),
            line_start: 1,
            line_end: 1,
            language: "go".into(),
            payload: payload_with(&[
                ("module_path", json!(module_path)),
                ("manifest", json!(true)),
            ]),
        });
        for dep in deps {
            let ext_id = entity_id(&["ext", &dep]);
            entities.push(ExtractedEntity {
                id: ext_id.clone(),
                kind: "external_module".into(),
                name: dep.rsplit('/').next().unwrap_or(&dep).to_string(),
                qualified_name: dep.clone(),
                file_path: mod_rel.clone(),
                line_start: 1,
                line_end: 1,
                language: "go".into(),
                payload: payload_with(&[("external", json!(true)), ("from_go_mod", json!(true))]),
            });
            edges.push(ExtractedEdge {
                id: entity_id(&["import", &mod_rel, &dep]),
                from_id: mod_id.clone(),
                to_id: ext_id,
                edge_type: "imports".into(),
                payload: payload_with(&[
                    ("name", json!(dep)),
                    ("external", json!(true)),
                    ("from_go_mod", json!(true)),
                ]),
            });
        }
    }

    if root_module.is_none() {
        let (m, _, blocked) = parse_go_mod(&root_canon);
        if !blocked {
            root_module = m;
        }
    }
    (entities, edges, root_module)
}

pub fn analyze_go_file(
    root: &Path,
    path: &Path,
    module_path: Option<&str>,
) -> Result<(Vec<ExtractedEntity>, Vec<ExtractedEdge>), String> {
    let rel = relative_path(root, path);
    let raw = std::fs::read_to_string(path).unwrap_or_default();
    let source = strip_line_comments(&raw);

    let module_dir = module_dir_for_file(root, path);
    let resolved_module = module_path
        .map(|s| s.to_string())
        .or_else(|| {
            module_dir
                .as_ref()
                .and_then(|d| parse_go_mod(d).0)
        });

    let rel_to_module = if let Some(dir) = &module_dir {
        path.canonicalize()
            .ok()
            .and_then(|p| p.strip_prefix(dir).ok().map(|r| r.to_string_lossy().replace('\\', "/")))
            .unwrap_or_else(|| rel.clone())
    } else {
        rel.clone()
    };

    let package = package_re()
        .captures(&source)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
        .unwrap_or_else(|| {
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("main")
                .to_string()
        });
    let pkg_qname = package_qname(resolved_module.as_deref(), &rel_to_module, &package);
    let module_id = entity_id(&["module", &rel]);
    let mut entities = vec![ExtractedEntity {
        id: module_id.clone(),
        kind: "module".into(),
        name: package.clone(),
        qualified_name: pkg_qname.clone(),
        file_path: rel.clone(),
        line_start: 1,
        line_end: raw.lines().count().max(1) as u32,
        language: "go".into(),
        payload: payload_with(&[
            ("package", json!(package)),
            ("module_path", json!(resolved_module)),
        ]),
    }];
    let mut edges = Vec::new();

    let mut imports = Vec::new();
    for caps in import_single_re().captures_iter(&source) {
        let target = caps.get(2).map(|m| m.as_str()).unwrap_or("").to_string();
        let lineno = line_at(&source, caps.get(0).map(|m| m.start()).unwrap_or(0));
        imports.push((target, lineno));
    }
    for head in import_block_head_re().find_iter(&source) {
        let open = head.end() - 1;
        if let Some(close) = balanced_close(&source, open, '(', ')') {
            let content = &source[open + 1..close];
            for line in import_line_re().captures_iter(content) {
                let target = line.get(2).map(|m| m.as_str()).unwrap_or("").to_string();
                let lineno = line_at(&source, open + 1 + line.get(0).map(|m| m.start()).unwrap_or(0));
                imports.push((target, lineno));
            }
        }
    }
    for (target, lineno) in imports {
        let ext_id = entity_id(&["ext", &target]);
        edges.push(ExtractedEdge {
            id: entity_id(&["import", &rel, &lineno.to_string(), &target]),
            from_id: module_id.clone(),
            to_id: ext_id.clone(),
            edge_type: "imports".into(),
            payload: payload_with(&[("name", json!(target)), ("external", json!(true))]),
        });
        entities.push(ExtractedEntity {
            id: ext_id,
            kind: "external_module".into(),
            name: target.rsplit('/').next().unwrap_or(&target).to_string(),
            qualified_name: target,
            file_path: rel.clone(),
            line_start: lineno,
            line_end: lineno,
            language: "go".into(),
            payload: payload_with(&[("external", json!(true))]),
        });
    }

    let mut type_ids = std::collections::HashMap::new();
    let mut blocked = Vec::new();
    for head in type_block_head_re().find_iter(&source) {
        let open = head.end() - 1;
        if let Some(close) = balanced_close(&source, open, '(', ')') {
            blocked.push((head.start(), close + 1));
            let content = &source[open + 1..close];
            for caps in type_spec_re().captures_iter(content) {
                let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
                let body = caps.name("body").map(|m| m.as_str()).unwrap_or("").trim();
                let abs = open + 1 + caps.name("name").map(|m| m.start()).unwrap_or(0);
                let lineno = line_at(&source, abs);
                let kind = if body.starts_with("struct") {
                    "struct"
                } else if body.starts_with("interface") {
                    "interface"
                } else if body.starts_with('=') {
                    "alias"
                } else {
                    "defined"
                };
                let qname = format!("{pkg_qname}.{name}");
                let type_id = entity_id(&["class", &rel, &qname]);
                type_ids.insert(name.to_string(), type_id.clone());
                entities.push(ExtractedEntity {
                    id: type_id.clone(),
                    kind: "class".into(),
                    name: name.to_string(),
                    qualified_name: qname,
                    file_path: rel.clone(),
                    line_start: lineno,
                    line_end: lineno,
                    language: "go".into(),
                    payload: payload_with(&[("go_kind", json!(kind))]),
                });
                edges.push(ExtractedEdge {
                    id: entity_id(&["contains", &module_id, &type_id]),
                    from_id: module_id.clone(),
                    to_id: type_id,
                    edge_type: "contains".into(),
                    payload: Default::default(),
                });
            }
        }
    }

    for caps in type_struct_re().captures_iter(&source) {
        let start = caps.get(0).map(|m| m.start()).unwrap_or(0);
        if blocked.iter().any(|(a, b)| start >= *a && start < *b) {
            continue;
        }
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        let kind = caps.name("kind").map(|m| m.as_str()).unwrap_or("struct");
        let lineno = line_at(&source, start);
        let end = find_opening_brace(&source, caps.get(0).map(|m| m.end()).unwrap_or(start))
            .and_then(|b| balanced_close(&source, b, '{', '}'))
            .map(|i| line_at(&source, i))
            .unwrap_or(lineno);
        let qname = format!("{pkg_qname}.{name}");
        let type_id = entity_id(&["class", &rel, &qname]);
        type_ids.insert(name.to_string(), type_id.clone());
        entities.push(ExtractedEntity {
            id: type_id.clone(),
            kind: "class".into(),
            name: name.to_string(),
            qualified_name: qname,
            file_path: rel.clone(),
            line_start: lineno,
            line_end: end,
            language: "go".into(),
            payload: payload_with(&[("go_kind", json!(kind))]),
        });
        edges.push(ExtractedEdge {
            id: entity_id(&["contains", &module_id, &type_id]),
            from_id: module_id.clone(),
            to_id: type_id,
            edge_type: "contains".into(),
            payload: Default::default(),
        });
    }

    for caps in func_head_re().captures_iter(&source) {
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        let recv = caps.name("recv").map(|m| m.as_str()).unwrap_or("").trim();
        let open = caps.get(0).map(|m| m.end()).unwrap_or(0) - 1;
        let Some(close) = balanced_close(&source, open, '(', ')') else {
            continue;
        };
        let params = &source[open + 1..close];
        let lineno = line_at(&source, caps.get(0).map(|m| m.start()).unwrap_or(0));
        let receiver = recv
            .split_whitespace()
            .last()
            .map(|t| t.trim_start_matches('*').split('[').next().unwrap_or(t).to_string());
        let kind = if receiver.is_some() { "method" } else { "function" };
        let qname = match &receiver {
            Some(r) => format!("{pkg_qname}.{r}.{name}"),
            None => format!("{pkg_qname}.{name}"),
        };
        let fn_id = entity_id(&[kind, &rel, &qname]);
        let body_start = find_opening_brace(&source, close + 1);
        let (end, body) = if let Some(b) = body_start {
            let end_idx = balanced_close(&source, b, '{', '}').unwrap_or(b);
            (line_at(&source, end_idx), &source[b..=end_idx])
        } else {
            (lineno, "")
        };
        entities.push(ExtractedEntity {
            id: fn_id.clone(),
            kind: kind.into(),
            name: name.to_string(),
            qualified_name: qname,
            file_path: rel.clone(),
            line_start: lineno,
            line_end: end,
            language: "go".into(),
            payload: payload_with(&[
                ("params_raw", json!(params.trim())),
                ("receiver", json!(receiver)),
            ]),
        });
        let parent_id = receiver
            .as_ref()
            .and_then(|r| type_ids.get(r).cloned())
            .unwrap_or_else(|| module_id.clone());
        edges.push(ExtractedEdge {
            id: entity_id(&["contains", &parent_id, &fn_id]),
            from_id: parent_id,
            to_id: fn_id.clone(),
            edge_type: "contains".into(),
            payload: Default::default(),
        });
        for ident in ident_re().find_iter(body) {
            let id = ident.as_str();
            if matches!(
                id,
                "if" | "for"
                    | "range"
                    | "return"
                    | "var"
                    | "const"
                    | "func"
                    | "go"
                    | "defer"
                    | "true"
                    | "false"
                    | "nil"
                    | "string"
                    | "int"
                    | "bool"
                    | "error"
                    | "make"
                    | "append"
                    | "len"
            ) {
                continue;
            }
            edges.push(ExtractedEdge {
                id: entity_id(&["uses", &fn_id, id, &lineno.to_string()]),
                from_id: fn_id.clone(),
                to_id: entity_id(&["name", id]),
                edge_type: "uses_name".into(),
                payload: payload_with(&[("name", json!(id))]),
            });
        }
    }

    Ok((entities, edges))
}

fn strip_line_comments(source: &str) -> String {
    source
        .lines()
        .map(|line| {
            if let Some(idx) = line.find("//") {
                // naive: ignore strings
                format!("{}\n", &line[..idx])
            } else {
                format!("{line}\n")
            }
        })
        .collect()
}
