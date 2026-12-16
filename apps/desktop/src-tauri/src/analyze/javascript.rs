//! JavaScript / TypeScript / JSX / TSX outline analyzer (static). Never executes code.

use super::models::{
    empty_payload, entity_id, payload_with, relative_path, ExtractedEdge, ExtractedEntity,
};
use regex::Regex;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::OnceLock;

fn import_from_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?m)^[ \t]*(?:import\s+(?:type\s+)?(?:[\w*{}\s,]+)\s+from\s+|export\s+(?:type\s+)?(?:\*\s+as\s+\w+\s+from\s+|\{[^}]*\}\s+from\s+)|import\s+|export\s+)['"]([^'"]+)['"]"#,
        )
        .unwrap()
    })
}

fn require_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"\brequire\(\s*['"]([^'"]+)['"]\s*\)"#).unwrap())
}

fn class_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?m)^(?P<indent>[ \t]*)(?:export\s+(?:default\s+)?)?class\s+(?P<name>[A-Za-z_$][\w$]*)")
            .unwrap()
    })
}

fn function_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?m)^(?P<indent>[ \t]*)(?:export\s+(?:default\s+)?)?(?:async\s+)?function\s*\*?\s*(?P<name>[A-Za-z_$][\w$]*)\s*\(",
        )
        .unwrap()
    })
}

fn arrow_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?m)^(?P<indent>[ \t]*)(?:export\s+(?:default\s+)?)?(?:const|let|var)\s+(?P<name>[A-Za-z_$][\w$]*)\s*(?::[^=]+)?=\s*(?:async\s*)?(?:\([^)]*\)|[A-Za-z_$][\w$]*)\s*(?::[^=]+)?=>",
        )
        .unwrap()
    })
}

fn var_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?m)^(?P<indent>[ \t]*)(?:export\s+)?(?P<kind>const|let|var)\s+(?P<name>[A-Za-z_$][\w$]*)\b",
        )
        .unwrap()
    })
}

fn ident_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b([A-Za-z_$][\w$]*)\b").unwrap())
}

fn jsx_tag_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"</?[A-Za-z]").unwrap())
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

fn module_qname(rel: &str) -> String {
    let mut q = rel.replace('\\', "/");
    for ext in [".tsx", ".ts", ".jsx", ".js", ".mjs", ".cjs"] {
        if let Some(stripped) = q.strip_suffix(ext) {
            q = stripped.to_string();
            break;
        }
    }
    if let Some(stripped) = q.strip_suffix("/index") {
        q = stripped.to_string();
    }
    q.replace('/', ".")
}

fn looks_like_react_component(name: &str, body: &str) -> bool {
    name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && (jsx_tag_re().is_match(body)
            || body.contains("React.createElement")
            || body.contains("jsx("))
}

fn next_route_hint(rel: &str) -> Option<&'static str> {
    let norm = rel.replace('\\', "/");
    if norm.contains("/app/")
        && (norm.ends_with("/page.tsx")
            || norm.ends_with("/page.ts")
            || norm.ends_with("/page.jsx")
            || norm.ends_with("/page.js"))
    {
        return Some("next_app_page");
    }
    if norm.contains("/app/")
        && (norm.ends_with("/route.ts")
            || norm.ends_with("/route.js")
            || norm.ends_with("/route.tsx"))
    {
        return Some("next_route_handler");
    }
    if norm.contains("/pages/") {
        return Some("next_pages_router");
    }
    None
}

fn body_after(source: &str, start: usize, indent_len: usize) -> &str {
    let rest = &source[start.min(source.len())..];
    // Prefer brace body when present.
    if let Some(brace) = rest.find('{') {
        let abs = start + brace;
        if let Some(close) = balanced_close(source, abs, '{', '}') {
            return &source[abs..=close];
        }
    }
    let mut offset = 0usize;
    let mut first = true;
    for line in rest.split_inclusive('\n') {
        if first {
            first = false;
            offset += line.len();
            continue;
        }
        let trimmed = line.trim_start_matches([' ', '\t']);
        let content = trimmed.trim_end_matches(['\r', '\n']);
        if content.is_empty() || content.starts_with("//") || content.starts_with("/*") {
            offset += line.len();
            continue;
        }
        let indent = line.len() - trimmed.len();
        if indent <= indent_len {
            return &rest[..offset];
        }
        offset += line.len();
    }
    rest
}

fn collect_import_targets(source: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for caps in import_from_re().captures_iter(source) {
        let target = caps.get(1).map(|m| m.as_str()).unwrap_or("").to_string();
        if target.is_empty() || !seen.insert(target.clone()) {
            continue;
        }
        let lineno = line_at(source, caps.get(0).map(|m| m.start()).unwrap_or(0));
        out.push((target, lineno));
    }
    for caps in require_re().captures_iter(source) {
        let target = caps.get(1).map(|m| m.as_str()).unwrap_or("").to_string();
        if target.is_empty() || !seen.insert(target.clone()) {
            continue;
        }
        let lineno = line_at(source, caps.get(0).map(|m| m.start()).unwrap_or(0));
        out.push((target, lineno));
    }
    out
}

pub fn analyze_js_ts_file(
    root: &Path,
    path: &Path,
) -> Result<(Vec<ExtractedEntity>, Vec<ExtractedEdge>), String> {
    let rel = relative_path(root, path);
    if rel.ends_with(".d.ts") || rel.ends_with(".min.js") || rel.ends_with(".min.mjs") {
        return Ok((Vec::new(), Vec::new()));
    }
    let source = std::fs::read_to_string(path).unwrap_or_default();
    let suffix = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let language = match suffix.as_str() {
        "ts" | "tsx" => "typescript",
        _ => "javascript",
    };
    let module_qname = module_qname(&rel);
    let module_id = entity_id(&["module", &rel]);
    let line_end = source.lines().count().max(1) as u32;
    let route_hint = next_route_hint(&rel);
    let mut module_payload = empty_payload();
    if let Some(hint) = route_hint {
        module_payload.insert("next_kind".into(), json!(hint));
    }
    if rel.contains("components/") || rel.contains("components\\") {
        module_payload.insert("ui_module".into(), json!(true));
    }

    let mut entities = vec![ExtractedEntity {
        id: module_id.clone(),
        kind: "module".into(),
        name: path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("module")
            .to_string(),
        qualified_name: module_qname.clone(),
        file_path: rel.clone(),
        line_start: 1,
        line_end,
        language: language.into(),
        payload: module_payload,
    }];
    let mut edges = Vec::new();

    for (target, lineno) in collect_import_targets(&source) {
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
            name: target
                .rsplit('/')
                .next()
                .unwrap_or(&target)
                .trim_start_matches('@')
                .to_string(),
            qualified_name: target,
            file_path: rel.clone(),
            line_start: lineno,
            line_end: lineno,
            language: language.into(),
            payload: payload_with(&[("external", json!(true))]),
        });
    }

    let mut class_ranges: Vec<(usize, String, String, u32)> = Vec::new();
    for caps in class_re().captures_iter(&source) {
        let indent = caps.name("indent").map(|m| m.as_str()).unwrap_or("");
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        let lineno = line_at(&source, caps.get(0).map(|m| m.start()).unwrap_or(0));
        let indent_len = indent.chars().count();
        let qname = format!("{module_qname}.{name}");
        let class_id = entity_id(&["class", &rel, &qname]);
        let start = caps.get(0).map(|m| m.end()).unwrap_or(0);
        let body = body_after(&source, start, indent_len);
        let end = line_at(&source, start + body.len().saturating_sub(1)).max(lineno);
        let is_react = looks_like_react_component(name, body)
            || body.contains("extends React.Component")
            || body.contains("extends Component");
        entities.push(ExtractedEntity {
            id: class_id.clone(),
            kind: "class".into(),
            name: name.to_string(),
            qualified_name: qname,
            file_path: rel.clone(),
            line_start: lineno,
            line_end: end,
            language: language.into(),
            payload: payload_with(&[("is_react_component", json!(is_react))]),
        });
        edges.push(ExtractedEdge {
            id: entity_id(&["contains", &module_id, &class_id]),
            from_id: module_id.clone(),
            to_id: class_id.clone(),
            edge_type: "contains".into(),
            payload: Default::default(),
        });
        class_ranges.push((indent_len, name.to_string(), class_id, lineno));
    }

    let mut fn_spans: Vec<(usize, usize)> = Vec::new(); // start..end byte ranges already claimed

    for caps in function_re().captures_iter(&source) {
        let indent = caps.name("indent").map(|m| m.as_str()).unwrap_or("");
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        let start = caps.get(0).map(|m| m.start()).unwrap_or(0);
        let head_end = caps.get(0).map(|m| m.end()).unwrap_or(0);
        let open = head_end.saturating_sub(1);
        let Some(close) = balanced_close(&source, open, '(', ')') else {
            continue;
        };
        let lineno = line_at(&source, start);
        let indent_len = indent.chars().count();
        let body = body_after(&source, close + 1, indent_len);
        let end_idx = close + 1 + body.len().saturating_sub(1);
        let end = line_at(&source, end_idx).max(lineno);
        fn_spans.push((start, end_idx.max(start)));

        let owner = class_ranges
            .iter()
            .rev()
            .find(|(ci, _, _, cl)| *ci < indent_len && *cl <= lineno)
            .map(|(_, n, _, _)| n.clone());
        let kind = if owner.is_some() {
            "method"
        } else {
            "function"
        };
        let qname = match &owner {
            Some(o) => format!("{module_qname}.{o}.{name}"),
            None => format!("{module_qname}.{name}"),
        };
        let fn_id = entity_id(&[kind, &rel, &qname]);
        let is_react = owner.is_none() && looks_like_react_component(name, body);
        let is_next_data = matches!(
            name,
            "getServerSideProps" | "getStaticProps" | "getStaticPaths" | "generateMetadata"
        );
        entities.push(ExtractedEntity {
            id: fn_id.clone(),
            kind: kind.into(),
            name: name.to_string(),
            qualified_name: qname,
            file_path: rel.clone(),
            line_start: lineno,
            line_end: end,
            language: language.into(),
            payload: payload_with(&[
                ("is_react_component", json!(is_react)),
                ("is_next_data", json!(is_next_data)),
            ]),
        });
        let parent_id = owner
            .as_ref()
            .and_then(|o| {
                class_ranges
                    .iter()
                    .find(|(_, n, _, _)| n == o)
                    .map(|(_, _, id, _)| id.clone())
            })
            .unwrap_or_else(|| module_id.clone());
        edges.push(ExtractedEdge {
            id: entity_id(&["contains", &parent_id, &fn_id]),
            from_id: parent_id,
            to_id: fn_id.clone(),
            edge_type: "contains".into(),
            payload: Default::default(),
        });
        push_uses(&mut edges, &fn_id, body, lineno);
    }

    for caps in arrow_re().captures_iter(&source) {
        let indent = caps.name("indent").map(|m| m.as_str()).unwrap_or("");
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        let start = caps.get(0).map(|m| m.start()).unwrap_or(0);
        if fn_spans.iter().any(|(a, b)| start >= *a && start < *b) {
            continue;
        }
        let lineno = line_at(&source, start);
        let indent_len = indent.chars().count();
        let body = body_after(
            &source,
            caps.get(0).map(|m| m.end()).unwrap_or(start),
            indent_len,
        );
        let end_idx = caps.get(0).map(|m| m.end()).unwrap_or(start) + body.len().saturating_sub(1);
        let end = line_at(&source, end_idx).max(lineno);
        let qname = format!("{module_qname}.{name}");
        let fn_id = entity_id(&["function", &rel, &qname]);
        let is_react = looks_like_react_component(name, body);
        entities.push(ExtractedEntity {
            id: fn_id.clone(),
            kind: "function".into(),
            name: name.to_string(),
            qualified_name: qname,
            file_path: rel.clone(),
            line_start: lineno,
            line_end: end,
            language: language.into(),
            payload: payload_with(&[
                ("is_react_component", json!(is_react)),
                ("arrow", json!(true)),
            ]),
        });
        edges.push(ExtractedEdge {
            id: entity_id(&["contains", &module_id, &fn_id]),
            from_id: module_id.clone(),
            to_id: fn_id.clone(),
            edge_type: "contains".into(),
            payload: Default::default(),
        });
        push_uses(&mut edges, &fn_id, body, lineno);
    }

    // Top-level variables (skip ones already captured as arrow functions).
    let fn_names: std::collections::HashSet<_> = entities
        .iter()
        .filter(|e| e.kind == "function" || e.kind == "method")
        .map(|e| e.name.clone())
        .collect();
    for caps in var_re().captures_iter(&source) {
        let indent = caps.name("indent").map(|m| m.as_str()).unwrap_or("");
        if !indent.is_empty() {
            continue; // only module-level
        }
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        if fn_names.contains(name) {
            continue;
        }
        let kind_kw = caps.name("kind").map(|m| m.as_str()).unwrap_or("const");
        let lineno = line_at(&source, caps.get(0).map(|m| m.start()).unwrap_or(0));
        let qname = format!("{module_qname}.{name}");
        let var_id = entity_id(&["variable", &rel, &qname]);
        entities.push(ExtractedEntity {
            id: var_id.clone(),
            kind: "variable".into(),
            name: name.to_string(),
            qualified_name: qname,
            file_path: rel.clone(),
            line_start: lineno,
            line_end: lineno,
            language: language.into(),
            payload: payload_with(&[("binding", json!(kind_kw))]),
        });
        edges.push(ExtractedEdge {
            id: entity_id(&["contains", &module_id, &var_id]),
            from_id: module_id.clone(),
            to_id: var_id,
            edge_type: "contains".into(),
            payload: Default::default(),
        });
    }

    Ok((entities, edges))
}

fn push_uses(edges: &mut Vec<ExtractedEdge>, fn_id: &str, body: &str, lineno: u32) {
    for ident in ident_re().find_iter(body) {
        let id = ident.as_str();
        if matches!(
            id,
            "const"
                | "let"
                | "var"
                | "function"
                | "class"
                | "return"
                | "if"
                | "else"
                | "for"
                | "while"
                | "switch"
                | "case"
                | "break"
                | "continue"
                | "try"
                | "catch"
                | "finally"
                | "throw"
                | "new"
                | "typeof"
                | "instanceof"
                | "await"
                | "async"
                | "import"
                | "export"
                | "from"
                | "default"
                | "true"
                | "false"
                | "null"
                | "undefined"
                | "this"
                | "super"
                | "extends"
                | "static"
                | "get"
                | "set"
                | "of"
                | "in"
                | "as"
                | "type"
                | "interface"
                | "enum"
                | "public"
                | "private"
                | "protected"
                | "readonly"
                | "React"
                | "useState"
                | "useEffect"
                | "useMemo"
                | "useCallback"
                | "useRef"
        ) {
            continue;
        }
        edges.push(ExtractedEdge {
            id: entity_id(&["uses", fn_id, id, &lineno.to_string()]),
            from_id: fn_id.to_string(),
            to_id: entity_id(&["name", id]),
            edge_type: "uses_name".into(),
            payload: payload_with(&[("name", json!(id))]),
        });
    }
}

pub fn analyze_package_json(root: &Path) -> (Vec<ExtractedEntity>, Vec<ExtractedEdge>) {
    let path = root.join("package.json");
    if !path.is_file() || path.is_symlink() {
        return (Vec::new(), Vec::new());
    }
    let Ok(text) = std::fs::read_to_string(&path) else {
        return (Vec::new(), Vec::new());
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return (Vec::new(), Vec::new());
    };
    let mut entities = Vec::new();
    let mut edges = Vec::new();
    let pkg_name = value
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("package");
    let pkg_id = entity_id(&["module", "package.json", pkg_name]);
    entities.push(ExtractedEntity {
        id: pkg_id.clone(),
        kind: "module".into(),
        name: pkg_name.to_string(),
        qualified_name: pkg_name.to_string(),
        file_path: "package.json".into(),
        line_start: 1,
        line_end: 1,
        language: "javascript".into(),
        payload: payload_with(&[("manifest", json!(true))]),
    });
    for section in ["dependencies", "devDependencies", "peerDependencies"] {
        let Some(obj) = value.get(section).and_then(|v| v.as_object()) else {
            continue;
        };
        for (dep, _) in obj {
            let ext_id = entity_id(&["ext", dep]);
            entities.push(ExtractedEntity {
                id: ext_id.clone(),
                kind: "external_module".into(),
                name: dep.clone(),
                qualified_name: dep.clone(),
                file_path: "package.json".into(),
                line_start: 1,
                line_end: 1,
                language: "javascript".into(),
                payload: payload_with(&[
                    ("external", json!(true)),
                    ("from_package_json", json!(true)),
                    ("section", json!(section)),
                ]),
            });
            edges.push(ExtractedEdge {
                id: entity_id(&["import", "package.json", dep]),
                from_id: pkg_id.clone(),
                to_id: ext_id,
                edge_type: "imports".into(),
                payload: payload_with(&[
                    ("name", json!(dep)),
                    ("external", json!(true)),
                    ("from_package_json", json!(true)),
                ]),
            });
        }
    }
    (entities, edges)
}
