//! Python outline analyzer (static). Never executes code.

use super::models::{
    empty_payload, entity_id, payload_with, relative_path, ExtractedEdge, ExtractedEntity,
};
use regex::Regex;
use serde_json::json;
use std::path::Path;
use std::sync::OnceLock;

fn class_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?m)^(?P<indent>[ \t]*)class\s+(?P<name>[A-Za-z_]\w*)\s*(?:\((?P<bases>[^)]*)\))?\s*:",
        )
        .unwrap()
    })
}

fn def_head_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?m)^(?P<indent>[ \t]*)(?:async\s+)?def\s+(?P<name>[A-Za-z_]\w*)\s*\(")
            .unwrap()
    })
}

fn import_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?m)^[ \t]*(?:from\s+([A-Za-z0-9_.]+)\s+)?import\s+(.+)$").unwrap()
    })
}

fn ident_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b([A-Za-z_]\w*)\b").unwrap())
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

fn line_at(source: &str, index: usize) -> u32 {
    (source[..index.min(source.len())]
        .bytes()
        .filter(|b| *b == b'\n')
        .count()
        + 1) as u32
}

fn find_signature_colon(source: &str, after_params: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut i = after_params;
    let mut depth_paren = 0usize;
    let mut depth_brack = 0usize;
    let mut depth_brace = 0usize;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        match ch {
            '(' => depth_paren += 1,
            ')' => depth_paren = depth_paren.saturating_sub(1),
            '[' => depth_brack += 1,
            ']' => depth_brack = depth_brack.saturating_sub(1),
            '{' => depth_brace += 1,
            '}' => depth_brace = depth_brace.saturating_sub(1),
            ':' if depth_paren == 0 && depth_brack == 0 && depth_brace == 0 => return Some(i),
            '#' => {
                while i < bytes.len() && bytes[i] as char != '\n' {
                    i += 1;
                }
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn extract_docstring(source: &str, after_colon: usize) -> Option<String> {
    let rest = &source[after_colon.min(source.len())..];
    let trimmed_start = rest.trim_start_matches([' ', '\t', '\r', '\n']);
    let quote = if trimmed_start.starts_with("\"\"\"") {
        "\"\"\""
    } else if trimmed_start.starts_with("'''") {
        "'''"
    } else {
        return None;
    };
    let after_open = &trimmed_start[quote.len()..];
    let end = after_open.find(quote)?;
    Some(after_open[..end].trim().to_string())
}

fn parse_import_names(names: &str) -> Vec<String> {
    names
        .split(',')
        .filter_map(|part| {
            let name = part
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_matches(|c: char| c == '(' || c == ')' || c == '\\');
            if name.is_empty() || name == "(" || name == ")" {
                None
            } else {
                Some(name.to_string())
            }
        })
        .collect()
}

fn collect_import_targets(source: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    for caps in import_re().captures_iter(source) {
        let lineno = line_at(source, caps.get(0).map(|m| m.start()).unwrap_or(0));
        let from_mod = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let names_raw = caps.get(2).map(|m| m.as_str()).unwrap_or("");
        let names = if names_raw.trim_start().starts_with('(') {
            let open_abs =
                caps.get(2).map(|m| m.start()).unwrap_or(0) + names_raw.find('(').unwrap_or(0);
            match balanced_close(source, open_abs, '(', ')') {
                Some(close) => parse_import_names(&source[open_abs + 1..close]),
                None => parse_import_names(names_raw),
            }
        } else {
            parse_import_names(names_raw)
        };
        for name in names {
            let target = if from_mod.is_empty() {
                name
            } else if from_mod.ends_with('.') || from_mod.chars().all(|ch| ch == '.') {
                format!("{from_mod}{name}")
            } else {
                format!("{from_mod}.{name}")
            };
            out.push((target, lineno));
        }
    }
    out
}

pub fn analyze_python_file(
    root: &Path,
    path: &Path,
) -> Result<(Vec<ExtractedEntity>, Vec<ExtractedEdge>), String> {
    let rel = relative_path(root, path);
    let source = std::fs::read_to_string(path).unwrap_or_default();
    let mut module_qname = rel.replace('/', ".").trim_end_matches(".py").to_string();
    if let Some(stripped) = module_qname.strip_suffix(".__init__") {
        module_qname = stripped.to_string();
    }
    if module_qname.is_empty() {
        module_qname = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("module")
            .to_string();
    }
    let module_id = entity_id(&["module", &rel]);
    let line_end = source.lines().count().max(1) as u32;
    let module_doc = extract_docstring(&source, 0).unwrap_or_default();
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
        language: "python".into(),
        payload: if module_doc.is_empty() {
            empty_payload()
        } else {
            payload_with(&[("docstring", json!(module_doc))])
        },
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
            name: target.split('.').next().unwrap_or(&target).to_string(),
            qualified_name: target,
            file_path: rel.clone(),
            line_start: lineno,
            line_end: lineno,
            language: "python".into(),
            payload: payload_with(&[("external", json!(true))]),
        });
    }

    // indent, full qname, id, start_line, end_line (inclusive)
    let mut class_ranges: Vec<(usize, String, String, u32, u32)> = Vec::new();
    // indent, name, end_line — pop when the enclosing class has ended
    let mut class_stack: Vec<(usize, String, u32)> = Vec::new();
    for caps in class_re().captures_iter(&source) {
        let indent = caps.name("indent").map(|m| m.as_str()).unwrap_or("");
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        let bases_raw = caps.name("bases").map(|m| m.as_str()).unwrap_or("");
        let bases: Vec<String> = bases_raw
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let lineno = line_at(&source, caps.get(0).map(|m| m.start()).unwrap_or(0));
        let indent_len = indent.chars().count();
        let colon = caps.get(0).map(|m| m.end()).unwrap_or(0);
        // Start the body range after the header's colon line so a multiline
        // `class Foo(\n  Bar,\n):` does not end at the closing `):`.
        let header_end_line = line_at(&source, colon.saturating_sub(1));
        let end_line = block_end_line(&source, header_end_line, indent_len);
        while class_stack.last().is_some_and(|(_, _, end)| lineno > *end) {
            class_stack.pop();
        }
        while class_stack
            .last()
            .is_some_and(|(ci, _, _)| *ci >= indent_len)
        {
            class_stack.pop();
        }
        let nested: Vec<&str> = class_stack
            .iter()
            .map(|(_, n, _)| n.as_str())
            .chain(std::iter::once(name))
            .collect();
        let qname = format!("{module_qname}.{}", nested.join("."));
        let class_id = entity_id(&["class", &rel, &qname]);
        let is_django = bases
            .iter()
            .any(|b| b.ends_with("Model") || b == "models.Model");
        let kind = if is_django { "django_model" } else { "class" };
        let docstring = extract_docstring(&source, colon).unwrap_or_default();
        let mut pairs = vec![
            ("bases", json!(bases)),
            ("is_django_model", json!(is_django)),
        ];
        if !docstring.is_empty() {
            pairs.push(("docstring", json!(docstring)));
        }
        entities.push(ExtractedEntity {
            id: class_id.clone(),
            kind: kind.into(),
            name: name.to_string(),
            qualified_name: qname.clone(),
            file_path: rel.clone(),
            line_start: lineno,
            line_end: end_line,
            language: "python".into(),
            payload: payload_with(&pairs),
        });
        edges.push(ExtractedEdge {
            id: entity_id(&["contains", &module_id, &class_id]),
            from_id: module_id.clone(),
            to_id: class_id.clone(),
            edge_type: "contains".into(),
            payload: Default::default(),
        });
        class_ranges.push((indent_len, qname, class_id, lineno, end_line));
        class_stack.push((indent_len, name.to_string(), end_line));
    }

    for caps in def_head_re().captures_iter(&source) {
        let indent = caps.name("indent").map(|m| m.as_str()).unwrap_or("");
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        let head_end = caps.get(0).map(|m| m.end()).unwrap_or(0);
        let open = head_end.saturating_sub(1);
        let Some(close) = balanced_close(&source, open, '(', ')') else {
            continue;
        };
        let Some(colon) = find_signature_colon(&source, close + 1) else {
            continue;
        };
        let params = &source[open + 1..close];
        let lineno = line_at(&source, caps.get(0).map(|m| m.start()).unwrap_or(0));
        let indent_len = indent.chars().count();
        let owner = class_ranges
            .iter()
            .rev()
            .find(|(ci, _, _, start, end)| *ci < indent_len && lineno >= *start && lineno <= *end);
        let kind = if owner.is_some() {
            "method"
        } else {
            "function"
        };
        let qname = match owner {
            Some((_, class_qname, _, _, _)) => format!("{class_qname}.{name}"),
            None => format!("{module_qname}.{name}"),
        };
        let fn_id = entity_id(&[kind, &rel, &qname]);
        let args = split_python_params(params);
        let docstring = extract_docstring(&source, colon + 1).unwrap_or_default();
        let mut pairs = vec![("args", json!(args))];
        if !docstring.is_empty() {
            pairs.push(("docstring", json!(docstring)));
        }
        entities.push(ExtractedEntity {
            id: fn_id.clone(),
            kind: kind.into(),
            name: name.to_string(),
            qualified_name: qname,
            file_path: rel.clone(),
            line_start: lineno,
            line_end: lineno,
            language: "python".into(),
            payload: payload_with(&pairs),
        });
        let parent_id = owner
            .map(|(_, _, id, _, _)| id.clone())
            .unwrap_or_else(|| module_id.clone());
        edges.push(ExtractedEdge {
            id: entity_id(&["contains", &parent_id, &fn_id]),
            from_id: parent_id,
            to_id: fn_id.clone(),
            edge_type: "contains".into(),
            payload: Default::default(),
        });

        let body = body_slice(&source, colon + 1, indent_len);
        for ident in ident_re().find_iter(body) {
            let id = ident.as_str();
            if matches!(
                id,
                "self"
                    | "cls"
                    | "True"
                    | "False"
                    | "None"
                    | "return"
                    | "if"
                    | "else"
                    | "for"
                    | "while"
                    | "def"
                    | "class"
                    | "import"
                    | "from"
                    | "as"
                    | "with"
                    | "try"
                    | "except"
                    | "pass"
                    | "and"
                    | "or"
                    | "not"
                    | "in"
                    | "is"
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

fn scan_python_line_depths(
    line: &str,
    triple: &mut Option<&'static str>,
    paren: &mut i32,
    brack: &mut i32,
    brace: &mut i32,
) {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if !line.is_char_boundary(i) {
            i += 1;
            continue;
        }
        if let Some(q) = *triple {
            if line[i..].starts_with(q) {
                *triple = None;
                i += q.len();
                continue;
            }
            i += 1;
            continue;
        }
        let ch = bytes[i] as char;
        if ch == '#' {
            break;
        }
        if line[i..].starts_with("\"\"\"") {
            *triple = Some("\"\"\"");
            i += 3;
            continue;
        }
        if line[i..].starts_with("'''") {
            *triple = Some("'''");
            i += 3;
            continue;
        }
        if ch == '"' || ch == '\'' {
            let quote = ch;
            i += 1;
            while i < bytes.len() {
                if !line.is_char_boundary(i) {
                    i += 1;
                    continue;
                }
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
            continue;
        }
        match ch {
            '(' => *paren += 1,
            ')' => *paren = (*paren - 1).max(0),
            '[' => *brack += 1,
            ']' => *brack = (*brack - 1).max(0),
            '{' => *brace += 1,
            '}' => *brace = (*brace - 1).max(0),
            _ => {}
        }
        i += 1;
    }
}

fn block_end_line(source: &str, start_line: u32, indent_len: usize) -> u32 {
    let mut line_no = 0u32;
    let mut end = start_line;
    let mut triple: Option<&'static str> = None;
    let mut paren = 0i32;
    let mut brack = 0i32;
    let mut brace = 0i32;
    for line in source.lines() {
        line_no += 1;
        if line_no < start_line {
            continue;
        }
        // Use prior-line state so a dedented closer (`)"""`, `)`, `]`) that ends
        // a multiline construct is still treated as inside the class.
        let in_continuation = triple.is_some() || paren > 0 || brack > 0 || brace > 0;
        scan_python_line_depths(line, &mut triple, &mut paren, &mut brack, &mut brace);
        if line_no == start_line {
            continue;
        }
        let trimmed = line.trim_start_matches([' ', '\t']);
        if trimmed.is_empty() || trimmed.starts_with('#') || in_continuation {
            end = line_no;
            continue;
        }
        let indent = line.len() - trimmed.len();
        if indent <= indent_len {
            break;
        }
        end = line_no;
    }
    end
}

fn split_python_params(params: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    let bytes = params.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        match b as char {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&params[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    if start <= params.len() {
        parts.push(&params[start..]);
    }
    parts
        .into_iter()
        .map(|p| {
            p.trim()
                .split(':')
                .next()
                .unwrap_or("")
                .split('=')
                .next()
                .unwrap_or("")
                .trim()
                .to_string()
        })
        .filter(|a| !a.is_empty() && a != "self" && a != "cls" && !a.starts_with('*'))
        .collect()
}

fn body_slice(source: &str, start: usize, parent_indent: usize) -> &str {
    let rest = &source[start.min(source.len())..];
    let mut offset = 0usize;
    let mut first = true;
    for line in rest.split_inclusive('\n') {
        if first {
            // Remainder of the def line after ':' — keep it, but do not treat
            // its leading spaces as a dedent of the function body.
            first = false;
            offset += line.len();
            continue;
        }
        let trimmed = line.trim_start_matches([' ', '\t']);
        let content = trimmed.trim_end_matches(['\r', '\n']);
        if content.is_empty() || content.starts_with('#') {
            offset += line.len();
            continue;
        }
        let indent = line.len() - trimmed.len();
        // End the body at any same-or-lower indent statement.
        if indent <= parent_indent {
            return &rest[..offset];
        }
        offset += line.len();
    }
    rest
}
