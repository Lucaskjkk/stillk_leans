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
            r#"(?m)^[ \t]*(?:import\s+(?:type\s+)?(?:[\w*{}\s,]+)\s+from\s+|export\s+(?:type\s+)?(?:\*\s+as\s+\w+\s+from\s+|\*\s+from\s+|\{[^}]*\}\s+from\s+)|import\s+|export\s+)['"]([^'"]+)['"]"#,
        )
        .unwrap()
    })
}

fn require_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"\brequire\(\s*['"]([^'"]+)['"]\s*\)"#).unwrap())
}

fn dynamic_import_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"\bimport\(\s*['"]([^'"]+)['"]\s*\)"#).unwrap())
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
            r"(?m)^(?P<indent>[ \t]*)(?:export\s+(?:default\s+)?)?(?:const|let|var)\s+(?P<name>[A-Za-z_$][\w$]*)\s*(?::[^=]+)?=\s*(?:async\s*)?(?:<[^>=]+>\s*)?(?:\([^)]*\)|[A-Za-z_$][\w$]*)\s*(?::[^=]+)?=>",
        )
        .unwrap()
    })
}

fn class_method_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?m)^(?P<indent>[ \t]+)(?:(?:public|private|protected|static|async|get|set|readonly)\s+)*(?P<name>[A-Za-z_$][\w$]*)\s*\(",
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
    // Prefer real JSX tags over TypeScript generics like Array<Item>.
    RE.get_or_init(|| Regex::new(r"</?[A-Za-z][\w.-]*(\s|>|/)|<>|</>").unwrap())
}

fn line_at(source: &str, index: usize) -> u32 {
    (source[..index.min(source.len())]
        .bytes()
        .filter(|b| *b == b'\n')
        .count()
        + 1) as u32
}

fn skip_string(source: &str, mut i: usize) -> usize {
    let bytes = source.as_bytes();
    if i >= bytes.len() {
        return i;
    }
    let quote = bytes[i] as char;
    if !matches!(quote, '"' | '\'' | '`') {
        return i;
    }
    i += 1;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch == '\\' {
            i += 2;
            continue;
        }
        if quote == '`' && ch == '$' && i + 1 < bytes.len() && bytes[i + 1] as char == '{' {
            i += 2;
            if let Some(close) = balanced_close(source, i - 1, '{', '}') {
                i = close + 1;
                continue;
            }
        }
        if ch == quote {
            return i + 1;
        }
        i += 1;
    }
    i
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
        if matches!(ch, '"' | '\'' | '`') {
            i = skip_string(source, i);
            continue;
        }
        if ch == '/' && i + 1 < bytes.len() {
            let nxt = bytes[i + 1] as char;
            if nxt == '/' {
                while i < bytes.len() && bytes[i] as char != '\n' {
                    i += 1;
                }
                continue;
            }
            if nxt == '*' {
                i += 2;
                while i + 1 < bytes.len() {
                    if bytes[i] as char == '*' && bytes[i + 1] as char == '/' {
                        i += 2;
                        break;
                    }
                    i += 1;
                }
                continue;
            }
        }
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

fn skip_ws_and_comments(source: &str, mut pos: usize) -> usize {
    let bytes = source.as_bytes();
    let n = bytes.len();
    loop {
        while pos < n && matches!(bytes[pos] as char, ' ' | '\t' | '\r' | '\n') {
            pos += 1;
        }
        if pos + 1 < n && bytes[pos] as char == '/' {
            let nxt = bytes[pos + 1] as char;
            if nxt == '/' {
                pos += 2;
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
                    pos += 1;
                }
                continue;
            }
        }
        break;
    }
    pos
}

/// Consume a TypeScript type annotation starting at `pos` (the char after `:`).
fn skip_ts_type(source: &str, mut pos: usize) -> usize {
    let bytes = source.as_bytes();
    let n = bytes.len();
    let mut saw_atom = false;
    while pos < n {
        pos = skip_ws_and_comments(source, pos);
        if pos >= n {
            break;
        }
        let ch = bytes[pos] as char;
        if ch == ';' || ch == '{' || ch == ',' || ch == ')' || ch == '=' {
            // `{` after a complete type is the value body; stop before it.
            // `=` starts an initializer (interfaces/type aliases not handled here).
            break;
        }
        if matches!(ch, '"' | '\'' | '`') {
            pos = skip_string(source, pos);
            saw_atom = true;
            continue;
        }
        if matches!(ch, '(' | '[' | '{' | '<') {
            let closer = match ch {
                '(' => ')',
                '[' => ']',
                '{' => '}',
                _ => '>',
            };
            pos = balanced_close(source, pos, ch, closer)
                .map(|i| i + 1)
                .unwrap_or(n);
            saw_atom = true;
            continue;
        }
        if ch == '|' || ch == '&' {
            pos += 1;
            saw_atom = false;
            continue;
        }
        if ch == '=' && pos + 1 < n && bytes[pos + 1] as char == '>' {
            pos += 2;
            saw_atom = false;
            continue;
        }
        // Identifier / keyword / number / punctuation piece of the type.
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '$' {
            while pos < n {
                let c = bytes[pos] as char;
                if c.is_ascii_alphanumeric() || c == '_' || c == '$' {
                    pos += 1;
                } else {
                    break;
                }
            }
            saw_atom = true;
            continue;
        }
        if matches!(ch, '.' | '?' | '!' | ':') {
            pos += 1;
            continue;
        }
        // Unknown token — stop to avoid swallowing the body brace.
        if saw_atom {
            break;
        }
        pos += 1;
    }
    pos
}

/// Find the opening `{` of a function/class body after a signature, skipping
/// object/type braces that appear in return types or implements clauses.
fn find_body_brace(source: &str, mut pos: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let n = bytes.len();
    while pos < n {
        pos = skip_ws_and_comments(source, pos);
        if pos >= n {
            return None;
        }
        let ch = bytes[pos] as char;
        if ch == ';' {
            return None;
        }
        if matches!(ch, '"' | '\'' | '`') {
            pos = skip_string(source, pos);
            continue;
        }
        if ch == ':' {
            // TypeScript return / annotation type — may contain `{ ... }`.
            pos = skip_ts_type(source, pos + 1);
            continue;
        }
        if ch == '{' {
            return Some(pos);
        }
        if ch == '=' && pos + 1 < n && bytes[pos + 1] as char == '>' {
            // arrow body follows `=>`
            pos += 2;
            continue;
        }
        if matches!(ch, '(' | '[' | '<') {
            let closer = match ch {
                '(' => ')',
                '[' => ']',
                _ => '>',
            };
            pos = balanced_close(source, pos, ch, closer)
                .map(|i| i + 1)
                .unwrap_or(n);
            continue;
        }
        // Class heritage / modifiers keywords and identifiers.
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '$' {
            while pos < n {
                let c = bytes[pos] as char;
                if c.is_ascii_alphanumeric() || c == '_' || c == '$' {
                    pos += 1;
                } else {
                    break;
                }
            }
            continue;
        }
        if matches!(ch, ',' | '.') {
            pos += 1;
            continue;
        }
        pos += 1;
    }
    None
}

fn module_qname(rel: &str) -> String {
    let mut q = rel.replace('\\', "/");
    for ext in [
        ".d.mts", ".d.cts", ".d.ts", ".tsx", ".ts", ".jsx", ".js", ".mjs", ".cjs", ".mts", ".cts",
    ] {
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
            || body.contains("jsx(")
            || body.contains("jsxs("))
}

fn is_next_data_name(name: &str) -> bool {
    matches!(
        name,
        "getServerSideProps" | "getStaticProps" | "getStaticPaths" | "generateMetadata"
    )
}

fn next_route_hint(rel: &str) -> Option<&'static str> {
    let norm = rel.replace('\\', "/");
    let in_app = norm.starts_with("app/") || norm.contains("/app/");
    let in_pages = norm.starts_with("pages/") || norm.contains("/pages/");
    if in_app
        && (norm.ends_with("/page.tsx")
            || norm.ends_with("/page.ts")
            || norm.ends_with("/page.jsx")
            || norm.ends_with("/page.js")
            || norm == "app/page.tsx"
            || norm == "app/page.ts"
            || norm == "app/page.jsx"
            || norm == "app/page.js")
    {
        return Some("next_app_page");
    }
    if in_app
        && (norm.ends_with("/route.ts")
            || norm.ends_with("/route.js")
            || norm.ends_with("/route.tsx")
            || norm.ends_with("/route.jsx"))
    {
        return Some("next_route_handler");
    }
    if in_pages {
        return Some("next_pages_router");
    }
    None
}

/// Returns (body_slice, absolute_end_index inclusive).
fn body_after(source: &str, start: usize, indent_len: usize) -> (&str, usize) {
    let start = start.min(source.len());
    if let Some(brace) = find_body_brace(source, start) {
        if let Some(close) = balanced_close(source, brace, '{', '}') {
            return (&source[brace..=close], close);
        }
    }
    let rest = &source[start..];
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
            let end = start + offset.saturating_sub(1);
            return (&rest[..offset], end);
        }
        offset += line.len();
    }
    let end = source.len().saturating_sub(1).max(start);
    (rest, end)
}

fn collect_import_targets(source: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for re in [import_from_re(), require_re(), dynamic_import_re()] {
        for caps in re.captures_iter(source) {
            let target = caps.get(1).map(|m| m.as_str()).unwrap_or("").to_string();
            if target.is_empty() || !seen.insert(target.clone()) {
                continue;
            }
            let lineno = line_at(source, caps.get(0).map(|m| m.start()).unwrap_or(0));
            out.push((target, lineno));
        }
    }
    out
}

pub fn analyze_js_ts_file(
    root: &Path,
    path: &Path,
) -> Result<(Vec<ExtractedEntity>, Vec<ExtractedEdge>), String> {
    let rel = relative_path(root, path);
    let lower = rel.to_ascii_lowercase();
    if lower.ends_with(".d.ts")
        || lower.ends_with(".d.mts")
        || lower.ends_with(".d.cts")
        || lower.ends_with(".min.js")
        || lower.ends_with(".min.mjs")
        || lower.ends_with(".min.cjs")
    {
        return Ok((Vec::new(), Vec::new()));
    }
    let source = std::fs::read_to_string(path).unwrap_or_default();
    let suffix = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let language = match suffix.as_str() {
        "ts" | "tsx" | "mts" | "cts" => "typescript",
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

    // indent, name, id, line_start, line_end
    let mut class_ranges: Vec<(usize, String, String, u32, u32)> = Vec::new();
    for caps in class_re().captures_iter(&source) {
        let indent = caps.name("indent").map(|m| m.as_str()).unwrap_or("");
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        let match_start = caps.get(0).map(|m| m.start()).unwrap_or(0);
        let match_end = caps.get(0).map(|m| m.end()).unwrap_or(0);
        let lineno = line_at(&source, match_start);
        let indent_len = indent.chars().count();
        let qname = format!("{module_qname}.{name}");
        let class_id = entity_id(&["class", &rel, &qname]);
        let heritage = &source[match_end..find_body_brace(&source, match_end).unwrap_or(match_end)];
        let (body, body_end) = body_after(&source, match_end, indent_len);
        let end = line_at(&source, body_end).max(lineno);
        let is_react = looks_like_react_component(name, body)
            || heritage.contains("extends React.Component")
            || heritage.contains("extends Component")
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
        class_ranges.push((indent_len, name.to_string(), class_id, lineno, end));
    }

    let mut fn_spans: Vec<(usize, usize)> = Vec::new(); // inclusive byte ranges already claimed
    let mut module_fn_names: std::collections::HashSet<String> = std::collections::HashSet::new();

    let push_fn = |entities: &mut Vec<ExtractedEntity>,
                   edges: &mut Vec<ExtractedEdge>,
                   module_fn_names: &mut std::collections::HashSet<String>,
                   kind: &str,
                   name: &str,
                   qname: String,
                   lineno: u32,
                   end: u32,
                   parent_id: String,
                   body: &str,
                   extra: &[(&str, Value)]| {
        let line_key = lineno.to_string();
        let fn_id = entity_id(&[kind, &rel, &qname, &line_key]);
        let mut fields: Vec<(&str, Value)> = extra.to_vec();
        if !fields.iter().any(|(k, _)| *k == "is_react_component") {
            fields.push((
                "is_react_component",
                json!(kind == "function" && looks_like_react_component(name, body)),
            ));
        }
        if !fields.iter().any(|(k, _)| *k == "is_next_data") {
            fields.push(("is_next_data", json!(is_next_data_name(name))));
        }
        entities.push(ExtractedEntity {
            id: fn_id.clone(),
            kind: kind.into(),
            name: name.to_string(),
            qualified_name: qname,
            file_path: rel.clone(),
            line_start: lineno,
            line_end: end,
            language: language.into(),
            payload: payload_with(&fields),
        });
        edges.push(ExtractedEdge {
            id: entity_id(&["contains", &parent_id, &fn_id]),
            from_id: parent_id,
            to_id: fn_id.clone(),
            edge_type: "contains".into(),
            payload: Default::default(),
        });
        if kind == "function" {
            module_fn_names.insert(name.to_string());
        }
        push_uses(edges, &fn_id, body, lineno);
    };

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
        let (body, body_end) = body_after(&source, close + 1, indent_len);
        let end = line_at(&source, body_end).max(lineno);
        fn_spans.push((start, body_end.max(start)));

        let owner = class_ranges
            .iter()
            .rev()
            .find(|(ci, _, _, cl, ce)| *ci < indent_len && *cl <= lineno && lineno <= *ce);
        let kind = if owner.is_some() {
            "method"
        } else {
            "function"
        };
        let qname = match owner {
            Some((_, o, _, _, _)) => format!("{module_qname}.{o}.{name}"),
            None => format!("{module_qname}.{name}"),
        };
        let parent_id = owner
            .map(|(_, _, id, _, _)| id.clone())
            .unwrap_or_else(|| module_id.clone());
        let is_react = owner.is_none() && looks_like_react_component(name, body);
        push_fn(
            &mut entities,
            &mut edges,
            &mut module_fn_names,
            kind,
            name,
            qname,
            lineno,
            end,
            parent_id,
            body,
            &[
                ("is_react_component", json!(is_react)),
                ("is_next_data", json!(is_next_data_name(name))),
            ],
        );
    }

    // Ordinary class methods (no `function` keyword).
    for caps in class_method_re().captures_iter(&source) {
        let indent = caps.name("indent").map(|m| m.as_str()).unwrap_or("");
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        if matches!(
            name,
            "if" | "for"
                | "while"
                | "switch"
                | "catch"
                | "function"
                | "class"
                | "return"
                | "constructor"
                | "get"
                | "set"
                | "static"
                | "async"
                | "public"
                | "private"
                | "protected"
                | "readonly"
        ) {
            // constructor is allowed below; filter keywords that aren't methods.
            if name != "constructor" {
                continue;
            }
        }
        let start = caps.get(0).map(|m| m.start()).unwrap_or(0);
        if fn_spans.iter().any(|(a, b)| start >= *a && start <= *b) {
            continue;
        }
        let head_end = caps.get(0).map(|m| m.end()).unwrap_or(0);
        let open = head_end.saturating_sub(1);
        let Some(close) = balanced_close(&source, open, '(', ')') else {
            continue;
        };
        let lineno = line_at(&source, start);
        let indent_len = indent.chars().count();
        let Some((_, owner_name, parent_id, cl, ce)) = class_ranges
            .iter()
            .rev()
            .find(|(ci, _, _, cl, ce)| *ci < indent_len && *cl <= lineno && lineno <= *ce)
        else {
            continue;
        };
        let _ = (cl, ce);
        // Skip field/call shapes without a method body brace (e.g. `foo = (`).
        let Some(_) = find_body_brace(&source, close + 1) else {
            continue;
        };
        let (body, body_end) = body_after(&source, close + 1, indent_len);
        let end = line_at(&source, body_end).max(lineno);
        fn_spans.push((start, body_end.max(start)));
        let qname = format!("{module_qname}.{owner_name}.{name}");
        push_fn(
            &mut entities,
            &mut edges,
            &mut module_fn_names,
            "method",
            name,
            qname,
            lineno,
            end,
            parent_id.clone(),
            body,
            &[("is_react_component", json!(false))],
        );
    }

    for caps in arrow_re().captures_iter(&source) {
        let indent = caps.name("indent").map(|m| m.as_str()).unwrap_or("");
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        let start = caps.get(0).map(|m| m.start()).unwrap_or(0);
        if fn_spans.iter().any(|(a, b)| start >= *a && start <= *b) {
            continue;
        }
        // Nested arrows under another declaration indent — only emit module-level
        // or class-level arrows (indent 0, or owned by a live class).
        let lineno = line_at(&source, start);
        let indent_len = indent.chars().count();
        let head_end = caps.get(0).map(|m| m.end()).unwrap_or(start);
        let (body, body_end) = body_after(&source, head_end, indent_len);
        let end = line_at(&source, body_end).max(lineno);
        fn_spans.push((start, body_end.max(start)));

        let owner = class_ranges
            .iter()
            .rev()
            .find(|(ci, _, _, cl, ce)| *ci < indent_len && *cl <= lineno && lineno <= *ce);
        if indent_len > 0 && owner.is_none() {
            // Nested inside a function/block — skip as module-level symbol.
            continue;
        }
        let kind = if owner.is_some() {
            "method"
        } else {
            "function"
        };
        let qname = match owner {
            Some((_, o, _, _, _)) => format!("{module_qname}.{o}.{name}"),
            None => format!("{module_qname}.{name}"),
        };
        let parent_id = owner
            .map(|(_, _, id, _, _)| id.clone())
            .unwrap_or_else(|| module_id.clone());
        let is_react = owner.is_none() && looks_like_react_component(name, body);
        push_fn(
            &mut entities,
            &mut edges,
            &mut module_fn_names,
            kind,
            name,
            qname,
            lineno,
            end,
            parent_id,
            body,
            &[
                ("is_react_component", json!(is_react)),
                ("is_next_data", json!(is_next_data_name(name))),
                ("arrow", json!(true)),
            ],
        );
    }

    // Top-level variables (skip ones already captured as module-level functions).
    for caps in var_re().captures_iter(&source) {
        let indent = caps.name("indent").map(|m| m.as_str()).unwrap_or("");
        if !indent.is_empty() {
            continue; // only module-level
        }
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        if module_fn_names.contains(name) {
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
    let mut seen_deps = std::collections::HashSet::new();
    for section in ["dependencies", "devDependencies", "peerDependencies"] {
        let Some(obj) = value.get(section).and_then(|v| v.as_object()) else {
            continue;
        };
        for (dep, _) in obj {
            if !seen_deps.insert(dep.clone()) {
                continue;
            }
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
