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
    RE.get_or_init(|| Regex::new(r#"(?m)^import\s+(?:([A-Za-z_]\w*|\.|_)\s+)?"([^"]+)""#).unwrap())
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

fn type_spec_start_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\s*(?P<name>[A-Za-z_]\w*)(?:\[[^\]]+\])?\s+").unwrap())
}

fn struct_or_interface_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^(?:struct|interface)\b").unwrap())
}

/// End index of a (possibly multiline) type expression inside a `type (` group.
fn consume_type_expr(content: &str, start: usize) -> usize {
    let bytes = content.as_bytes();
    let n = bytes.len();
    let mut i = start;
    while i < n && matches!(bytes[i] as char, ' ' | '\t') {
        i += 1;
    }
    if i < n && bytes[i] as char == '=' {
        i += 1;
        while i < n && matches!(bytes[i] as char, ' ' | '\t') {
            i += 1;
        }
    }
    let mut depth_paren = 0usize;
    let mut depth_brack = 0usize;
    let mut depth_brace = 0usize;
    let mut started = false;
    while i < n {
        let ch = bytes[i] as char;
        match ch {
            '"' | '\'' | '`' => {
                // Skip to closing quote (naive; comments already stripped).
                let quote = ch;
                i += 1;
                while i < n {
                    if bytes[i] as char == '\\' {
                        i += 2;
                        continue;
                    }
                    if bytes[i] as char == quote {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
                started = true;
                continue;
            }
            '(' => {
                depth_paren += 1;
                started = true;
            }
            ')' => depth_paren = depth_paren.saturating_sub(1),
            '[' => {
                depth_brack += 1;
                started = true;
            }
            ']' => depth_brack = depth_brack.saturating_sub(1),
            '{' => {
                depth_brace += 1;
                started = true;
            }
            '}' => depth_brace = depth_brace.saturating_sub(1),
            '\n' if started && depth_paren == 0 && depth_brack == 0 && depth_brace == 0 => {
                return i;
            }
            c if !matches!(c, ' ' | '\t' | '\r' | '\n') => started = true,
            _ => {}
        }
        i += 1;
    }
    n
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

fn toplevel_decl_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^(func|type|var|const|import|package)\b").unwrap())
}

fn next_char_boundary(s: &str, mut i: usize) -> usize {
    if i >= s.len() {
        return s.len();
    }
    i += 1;
    while i < s.len() && !s.is_char_boundary(i) {
        i += 1;
    }
    i
}

fn is_type_keyword_at(source: &str, pos: usize) -> Option<&'static str> {
    if !source.is_char_boundary(pos) {
        return None;
    }
    for kw in ["interface", "struct"] {
        if source[pos..].starts_with(kw) {
            let after = pos + kw.len();
            let ok_boundary = after >= source.len()
                || (!source.as_bytes()[after].is_ascii_alphanumeric()
                    && source.as_bytes()[after] != b'_');
            if ok_boundary {
                return Some(kw);
            }
        }
    }
    None
}

/// Find the opening `{` of a func body after the parameter list, skipping
/// result types such as `*User`, `map[string]int`, or `interface{}`.
fn find_body_brace(source: &str, mut pos: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let n = bytes.len();
    while pos < n {
        while pos < n && matches!(bytes[pos] as char, ' ' | '\t' | '\r') {
            pos += 1;
        }
        if pos >= n {
            return None;
        }
        if !source.is_char_boundary(pos) {
            pos = next_char_boundary(source, pos);
            continue;
        }
        let ch = bytes[pos] as char;
        if ch == '\n' {
            let mut j = pos + 1;
            while j < n && matches!(bytes[j] as char, ' ' | '\t') {
                j += 1;
            }
            if j < n && source.is_char_boundary(j) && toplevel_decl_re().is_match(&source[j..]) {
                return None;
            }
            pos = j;
            continue;
        }
        if ch == ';' {
            return None;
        }
        if ch == '/' && pos + 1 < n {
            let nxt = bytes[pos + 1] as char;
            if nxt == '/' {
                while pos < n && bytes[pos] as char != '\n' {
                    pos += 1;
                }
                continue;
            }
            if nxt == '*' {
                pos += 2;
                while pos + 1 < n {
                    if bytes[pos] as char == '*' && bytes[pos + 1] as char == '/' {
                        pos += 2;
                        break;
                    }
                    pos = next_char_boundary(source, pos);
                }
                continue;
            }
        }
        if let Some(keyword) = is_type_keyword_at(source, pos) {
            pos += keyword.len();
            while pos < n && matches!(bytes[pos] as char, ' ' | '\t') {
                pos += 1;
            }
            if pos < n && bytes[pos] as char == '{' {
                pos = balanced_close(source, pos, '{', '}')
                    .map(|i| i + 1)
                    .unwrap_or_else(|| next_char_boundary(source, pos));
            }
            continue;
        }
        if ch == '{' {
            return Some(pos);
        }
        if matches!(ch, '"' | '\'' | '`') {
            let quote = ch;
            pos += 1;
            while pos < n {
                if !source.is_char_boundary(pos) {
                    pos = next_char_boundary(source, pos);
                    continue;
                }
                if bytes[pos] as char == '\\' {
                    pos = next_char_boundary(source, pos);
                    continue;
                }
                if bytes[pos] as char == quote {
                    pos += 1;
                    break;
                }
                pos = next_char_boundary(source, pos);
            }
            continue;
        }
        if matches!(ch, '(' | '[') {
            let closer = if ch == '(' { ')' } else { ']' };
            pos = balanced_close(source, pos, ch, closer)
                .map(|i| i + 1)
                .unwrap_or(n);
            continue;
        }
        pos = next_char_boundary(source, pos);
    }
    None
}

fn type_def_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?m)^type\s+(?P<name>[A-Za-z_]\w*)(?:\[[^\]]+\])?\s+(?P<alias>=\s*)?(?P<underlying>\S.*?)\s*$",
        )
        .unwrap()
    })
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
    mod_files.sort_by_key(|p| {
        p.strip_prefix(&root_canon)
            .map(|r| r.components().count())
            .unwrap_or(99)
    });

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

#[allow(clippy::too_many_arguments)]
fn add_type_entity(
    entities: &mut Vec<ExtractedEntity>,
    edges: &mut Vec<ExtractedEdge>,
    type_ids: &mut std::collections::HashMap<String, String>,
    module_id: &str,
    pkg_qname: &str,
    rel: &str,
    name: &str,
    start: u32,
    end: u32,
    go_kind: &str,
    underlying: Option<&str>,
) {
    let qname = format!("{pkg_qname}.{name}");
    let type_id = entity_id(&["class", rel, &qname]);
    type_ids.insert(name.to_string(), type_id.clone());
    let payload = match underlying {
        Some(u) => payload_with(&[("go_kind", json!(go_kind)), ("underlying", json!(u))]),
        None => payload_with(&[("go_kind", json!(go_kind))]),
    };
    entities.push(ExtractedEntity {
        id: type_id.clone(),
        kind: "class".into(),
        name: name.to_string(),
        qualified_name: qname,
        file_path: rel.to_string(),
        line_start: start,
        line_end: end,
        language: "go".into(),
        payload,
    });
    edges.push(ExtractedEdge {
        id: entity_id(&["contains", module_id, &type_id]),
        from_id: module_id.to_string(),
        to_id: type_id,
        edge_type: "contains".into(),
        payload: Default::default(),
    });
}

#[allow(clippy::too_many_arguments)]
fn extract_type_specs_from_block(
    source: &str,
    block_content_start: usize,
    block_close: usize,
    entities: &mut Vec<ExtractedEntity>,
    edges: &mut Vec<ExtractedEdge>,
    type_ids: &mut std::collections::HashMap<String, String>,
    module_id: &str,
    pkg_qname: &str,
    rel: &str,
) {
    let content = &source[block_content_start..block_close];
    let mut pos = 0usize;
    while pos < content.len() {
        if !content.is_char_boundary(pos) {
            pos = next_char_boundary(content, pos);
            continue;
        }
        let slice = &content[pos..];
        let Some(caps) = type_spec_start_re().captures(slice) else {
            pos = next_char_boundary(content, pos);
            continue;
        };
        let full = caps.get(0).unwrap();
        if full.start() != 0 {
            pos = next_char_boundary(content, pos);
            continue;
        }
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        let abs_start =
            block_content_start + pos + caps.name("name").map(|m| m.start()).unwrap_or(0);
        let after = pos + full.end();
        let rest = content[after..].trim_start();
        let leading_ws = content[after..].len() - rest.len();
        let mut go_kind = "defined";
        let mut check = rest;
        let mut body_abs = block_content_start + after + leading_ws;
        if let Some(stripped) = check.strip_prefix('=') {
            go_kind = "alias";
            check = stripped.trim_start();
            body_abs = block_content_start + after + (content[after..].len() - check.len());
        }

        if struct_or_interface_re().is_match(check) {
            let kind = if check.starts_with("struct") {
                "struct"
            } else {
                "interface"
            };
            let kind_word_len = kind.len();
            let brace = find_opening_brace(source, body_abs + kind_word_len);
            let (end_line, next_pos, underlying) = if let Some(brace) = brace {
                let end_idx = balanced_close(source, brace, '{', '}').unwrap_or(brace);
                let underlying = source[body_abs..=end_idx].trim().to_string();
                let next = end_idx.saturating_sub(block_content_start) + 1;
                (line_at(source, end_idx), next, underlying)
            } else {
                let next = after + leading_ws + kind_word_len;
                (line_at(source, abs_start), next, kind.to_string())
            };
            let reported_kind = if go_kind == "defined" { kind } else { "alias" };
            add_type_entity(
                entities,
                edges,
                type_ids,
                module_id,
                pkg_qname,
                rel,
                name,
                line_at(source, abs_start),
                end_line,
                reported_kind,
                if go_kind == "alias" {
                    Some(underlying.as_str())
                } else {
                    None
                },
            );
            pos = next_pos;
            continue;
        }

        let expr_end = consume_type_expr(content, after);
        let mut underlying = content[after..expr_end].trim().to_string();
        if let Some(stripped) = underlying.strip_prefix('=').map(str::trim) {
            underlying = stripped.to_string();
            go_kind = "alias";
        }
        if !underlying.is_empty() {
            let end_idx = block_content_start + after.max(expr_end.saturating_sub(1));
            add_type_entity(
                entities,
                edges,
                type_ids,
                module_id,
                pkg_qname,
                rel,
                name,
                line_at(source, abs_start),
                line_at(source, end_idx),
                go_kind,
                Some(&underlying),
            );
        }
        pos = if expr_end < content.len() {
            expr_end + 1
        } else {
            expr_end
        };
    }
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
        .or_else(|| module_dir.as_ref().and_then(|d| parse_go_mod(d).0));

    let rel_to_module = if let Some(dir) = &module_dir {
        path.canonicalize()
            .ok()
            .and_then(|p| {
                p.strip_prefix(dir)
                    .ok()
                    .map(|r| r.to_string_lossy().replace('\\', "/"))
            })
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
                let lineno = line_at(
                    &source,
                    open + 1 + line.get(0).map(|m| m.start()).unwrap_or(0),
                );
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
            extract_type_specs_from_block(
                &source,
                open + 1,
                close,
                &mut entities,
                &mut edges,
                &mut type_ids,
                &module_id,
                &pkg_qname,
                &rel,
            );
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
        add_type_entity(
            &mut entities,
            &mut edges,
            &mut type_ids,
            &module_id,
            &pkg_qname,
            &rel,
            name,
            lineno,
            end,
            kind,
            None,
        );
    }

    for caps in type_def_re().captures_iter(&source) {
        let start = caps.get(0).map(|m| m.start()).unwrap_or(0);
        if blocked.iter().any(|(a, b)| start >= *a && start < *b) {
            continue;
        }
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        if type_ids.contains_key(name) {
            continue;
        }
        let underlying = caps
            .name("underlying")
            .map(|m| m.as_str().trim())
            .unwrap_or("");
        let is_alias = caps.name("alias").is_some();
        if struct_or_interface_re().is_match(underlying) && !is_alias {
            continue;
        }
        let go_kind = if is_alias { "alias" } else { "defined" };
        let lineno = line_at(&source, start);
        let mut end_line = lineno;
        if struct_or_interface_re().is_match(underlying) {
            let kind_word = if underlying.starts_with("struct") {
                "struct"
            } else {
                "interface"
            };
            let under_start = caps.name("underlying").map(|m| m.start()).unwrap_or(start);
            if let Some(brace) = find_opening_brace(&source, under_start + kind_word.len()) {
                if let Some(close) = balanced_close(&source, brace, '{', '}') {
                    end_line = line_at(&source, close);
                }
            }
        }
        add_type_entity(
            &mut entities,
            &mut edges,
            &mut type_ids,
            &module_id,
            &pkg_qname,
            &rel,
            name,
            lineno,
            end_line,
            go_kind,
            Some(underlying),
        );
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
        let receiver = recv.split_whitespace().last().map(|t| {
            t.trim_start_matches('*')
                .split('[')
                .next()
                .unwrap_or(t)
                .to_string()
        });
        let kind = if receiver.is_some() {
            "method"
        } else {
            "function"
        };
        let qname = match &receiver {
            Some(r) => format!("{pkg_qname}.{r}.{name}"),
            None => format!("{pkg_qname}.{name}"),
        };
        let fn_id = entity_id(&[kind, &rel, &qname]);
        let body_start = find_body_brace(&source, close + 1);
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
