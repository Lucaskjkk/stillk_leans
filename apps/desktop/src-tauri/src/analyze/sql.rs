//! SQL outline: tables, views, and cross-file references.

use super::models::{
    empty_payload, entity_id, payload_with, relative_path, ExtractedEdge, ExtractedEntity,
};
use regex::Regex;
use serde_json::json;
use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;

pub fn analyze_sql_file(
    root: &Path,
    path: &Path,
) -> Result<(Vec<ExtractedEntity>, Vec<ExtractedEdge>), String> {
    let rel = relative_path(root, path);
    let source = std::fs::read_to_string(path).unwrap_or_default();
    let cleaned = strip_sql_comments(&source);
    let module_id = entity_id(&["module", "sql", &rel]);
    let line_end = source.lines().count().max(1) as u32;
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("sql")
        .to_string();
    let mut entities = vec![ExtractedEntity {
        id: module_id.clone(),
        kind: "module".into(),
        name: stem,
        qualified_name: rel.trim_end_matches(".sql").replace('/', "."),
        file_path: rel.clone(),
        line_start: 1,
        line_end,
        language: "sql".into(),
        payload: empty_payload(),
    }];
    let mut edges = Vec::new();
    let mut defined = HashSet::new();

    for (name, lineno) in created_tables(&cleaned) {
        let key = name.to_ascii_lowercase();
        defined.insert(key.clone());
        let id = entity_id(&["sql-table", &rel, &key]);
        entities.push(ExtractedEntity {
            id: id.clone(),
            kind: "db_table".into(),
            name,
            qualified_name: key,
            file_path: rel.clone(),
            line_start: lineno,
            line_end: lineno,
            language: "sql".into(),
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

    let mut seen_refs = HashSet::new();
    for (name, lineno) in referenced_tables(&cleaned) {
        let key = name.to_ascii_lowercase();
        if !seen_refs.insert(key.clone()) {
            continue;
        }
        edges.push(ExtractedEdge {
            id: entity_id(&["sql-ref", &rel, &lineno.to_string(), &key]),
            from_id: module_id.clone(),
            to_id: entity_id(&["ext", "sql", &key]),
            edge_type: "imports".into(),
            payload: payload_with(&[
                ("name", json!(key)),
                ("sql_ref", json!("table")),
                ("relation", json!("table")),
                ("external", json!(true)),
            ]),
        });
    }

    Ok((entities, edges))
}

pub fn resolve_sql_links(edges: &mut Vec<ExtractedEdge>, entities: &[ExtractedEntity]) {
    let tables: Vec<&ExtractedEntity> = entities
        .iter()
        .filter(|entity| entity.kind == "db_table")
        .collect();
    let mut extra = Vec::new();
    for edge in edges.iter_mut() {
        if edge.payload.get("sql_ref").and_then(|value| value.as_str()) != Some("table") {
            continue;
        }
        let Some(name) = edge.payload.get("name").and_then(|value| value.as_str()) else {
            continue;
        };
        let Some(source) = entities.iter().find(|entity| entity.id == edge.from_id) else {
            continue;
        };
        let matches: Vec<_> = tables
            .iter()
            .copied()
            .filter(|table| {
                table.qualified_name.eq_ignore_ascii_case(name)
                    && table.file_path != source.file_path
            })
            .collect();
        let Some(first) = matches.first() else {
            continue;
        };
        edge.to_id = first.id.clone();
        edge.payload.insert("external".into(), json!(false));
        for table in matches.iter().skip(1) {
            let mut clone = edge.clone();
            clone.id = entity_id(&["sql-ref-extra", &edge.id, &table.id]);
            clone.to_id = table.id.clone();
            extra.push(clone);
        }
    }
    edges.extend(extra);
}

fn created_tables(source: &str) -> Vec<(String, u32)> {
    create_re()
        .captures_iter(source)
        .filter_map(|caps| {
            let name = table_name(caps.get(1)?.as_str())?;
            let lineno = line_at(source, caps.get(0)?.start());
            Some((name, lineno))
        })
        .collect()
}

fn referenced_tables(source: &str) -> Vec<(String, u32)> {
    reference_re()
        .captures_iter(source)
        .filter_map(|caps| {
            let name = table_name(caps.get(1)?.as_str())?;
            if is_sql_keyword(&name) {
                return None;
            }
            let lineno = line_at(source, caps.get(0)?.start());
            Some((name, lineno))
        })
        .collect()
}

fn table_name(raw: &str) -> Option<String> {
    let trimmed = raw
        .trim()
        .trim_matches('"')
        .trim_matches('`')
        .trim_matches('[');
    let trimmed = trimmed.trim_end_matches(']').trim();
    let name = trimmed.rsplit('.').next().unwrap_or(trimmed).trim();
    let name = name.trim_matches('"').trim_matches('`');
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

fn is_sql_keyword(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "select"
            | "where"
            | "set"
            | "values"
            | "dual"
            | "lateral"
            | "only"
            | "table"
            | "into"
            | "from"
            | "join"
    )
}

fn strip_sql_comments(source: &str) -> String {
    let mut out = String::new();
    let mut chars = source.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '-' && chars.peek() == Some(&'-') {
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

fn create_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?i)\bcreate\s+(?:or\s+replace\s+)?(?:temp|temporary\s+)?(?:table|view)\s+(?:if\s+not\s+exists\s+)?([A-Za-z_][\w.`"]*)"#,
        )
        .unwrap()
    })
}

fn reference_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?i)\b(?:from|join|update|into|references)\s+([A-Za-z_][\w.`"]*)"#).unwrap()
    })
}
