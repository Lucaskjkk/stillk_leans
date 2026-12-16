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
    RE.get_or_init(|| Regex::new(r"(?m)^(?P<indent>[ \t]*)class\s+(?P<name>[A-Za-z_]\w*)\s*(?:\((?P<bases>[^)]*)\))?\s*:").unwrap())
}

fn def_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?m)^(?P<indent>[ \t]*)(?:async\s+)?def\s+(?P<name>[A-Za-z_]\w*)\s*\((?P<params>[^)]*)\)\s*(?:->[^:]*)?:\s*$",
        )
        .unwrap()
    })
}

fn import_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?m)^(?:from\s+([A-Za-z0-9_.]+)\s+)?import\s+(.+)$").unwrap())
}

fn ident_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b([A-Za-z_]\w*)\b").unwrap())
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
        payload: empty_payload(),
    }];
    let mut edges = Vec::new();

    for caps in import_re().captures_iter(&source) {
        let lineno = line_at(&source, caps.get(0).map(|m| m.start()).unwrap_or(0));
        let from_mod = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let names = caps.get(2).map(|m| m.as_str()).unwrap_or("");
        for part in names.split(',') {
            let name = part.split_whitespace().next().unwrap_or("").trim();
            if name.is_empty() || name == "(" || name == ")" {
                continue;
            }
            let target = if from_mod.is_empty() {
                name.to_string()
            } else {
                format!("{from_mod}.{name}")
            };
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
    }

    let mut class_ranges: Vec<(usize, String, String, u32)> = Vec::new(); // indent_len, name, id, line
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
        let qname = format!("{module_qname}.{name}");
        let class_id = entity_id(&["class", &rel, &qname]);
        let is_django = bases
            .iter()
            .any(|b| b.ends_with("Model") || b == "models.Model");
        let kind = if is_django { "django_model" } else { "class" };
        entities.push(ExtractedEntity {
            id: class_id.clone(),
            kind: kind.into(),
            name: name.to_string(),
            qualified_name: qname,
            file_path: rel.clone(),
            line_start: lineno,
            line_end: lineno,
            language: "python".into(),
            payload: payload_with(&[
                ("bases", json!(bases)),
                ("is_django_model", json!(is_django)),
            ]),
        });
        edges.push(ExtractedEdge {
            id: entity_id(&["contains", &module_id, &class_id]),
            from_id: module_id.clone(),
            to_id: class_id.clone(),
            edge_type: "contains".into(),
            payload: Default::default(),
        });
        class_ranges.push((indent.chars().count(), name.to_string(), class_id, lineno));
    }

    for caps in def_re().captures_iter(&source) {
        let indent = caps.name("indent").map(|m| m.as_str()).unwrap_or("");
        let name = caps.name("name").map(|m| m.as_str()).unwrap_or("");
        let params = caps.name("params").map(|m| m.as_str()).unwrap_or("");
        let lineno = line_at(&source, caps.get(0).map(|m| m.start()).unwrap_or(0));
        let indent_len = indent.chars().count();
        let owner = class_ranges
            .iter()
            .rev()
            .find(|(ci, _, _, cl)| *ci < indent_len && *cl <= lineno)
            .map(|(_, n, _, _)| n.clone());
        let kind = if owner.is_some() { "method" } else { "function" };
        let qname = match &owner {
            Some(o) => format!("{module_qname}.{o}.{name}"),
            None => format!("{module_qname}.{name}"),
        };
        let fn_id = entity_id(&[kind, &rel, &qname]);
        let args: Vec<String> = params
            .split(',')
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
            .collect();
        entities.push(ExtractedEntity {
            id: fn_id.clone(),
            kind: kind.into(),
            name: name.to_string(),
            qualified_name: qname,
            file_path: rel.clone(),
            line_start: lineno,
            line_end: lineno,
            language: "python".into(),
            payload: payload_with(&[("args", json!(args))]),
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

        // Rough body: until next def/class at same or lower indent.
        let start = caps.get(0).map(|m| m.end()).unwrap_or(0);
        let body = body_slice(&source, start, indent_len);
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

fn line_at(source: &str, index: usize) -> u32 {
    (source[..index.min(source.len())].bytes().filter(|b| *b == b'\n').count() + 1) as u32
}

fn body_slice(source: &str, start: usize, parent_indent: usize) -> &str {
    let rest = &source[start.min(source.len())..];
    let mut offset = 0usize;
    for line in rest.split_inclusive('\n') {
        let trimmed = line.trim_start_matches([' ', '\t']);
        if !trimmed.is_empty() && trimmed != "\n" {
            let indent = line.len() - trimmed.len();
            if indent <= parent_indent
                && (trimmed.starts_with("def ")
                    || trimmed.starts_with("async def ")
                    || trimmed.starts_with("class "))
            {
                return &rest[..offset];
            }
        }
        offset += line.len();
    }
    rest
}
