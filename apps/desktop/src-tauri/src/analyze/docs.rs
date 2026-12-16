use super::models::ExtractedEntity;
use serde_json::{json, Map, Value};

const DOCUMENT_KINDS: &[&str] = &[
    "function",
    "method",
    "class",
    "django_model",
    "module",
    "variable",
];

pub fn should_document(kind: &str) -> bool {
    DOCUMENT_KINDS.contains(&kind)
}

pub fn document_entity(entity: &ExtractedEntity) -> Map<String, Value> {
    let docstring = entity
        .payload
        .get("docstring")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let summary = docstring.lines().next().filter(|s| !s.is_empty());
    let responsibility = summary.map(|s| s.to_string()).unwrap_or_else(|| {
        format!(
            "{} `{}` in `{}`",
            entity.kind, entity.name, entity.file_path
        )
    });
    let inputs = entity
        .payload
        .get("args")
        .cloned()
        .unwrap_or(Value::Array(vec![]));
    let bases = entity
        .payload
        .get("bases")
        .cloned()
        .unwrap_or(Value::Array(vec![]));

    let mut out = Map::new();
    out.insert("entity_id".into(), json!(entity.id));
    out.insert("title".into(), json!(entity.qualified_name));
    out.insert(
        "summary".into(),
        summary.map(|s| json!(s)).unwrap_or(Value::Null),
    );
    out.insert("responsibility".into(), json!(responsibility));
    out.insert("inputs".into(), inputs);
    out.insert("outputs".into(), Value::Array(vec![]));
    out.insert("validations".into(), Value::Array(vec![]));
    out.insert("dependencies".into(), bases);
    out.insert("consumers".into(), Value::Array(vec![]));
    out.insert(
        "evidence".into(),
        json!([{
            "path": entity.file_path,
            "line_start": entity.line_start,
            "line_end": entity.line_end,
            "snippet_hash": Value::Null,
        }]),
    );
    out.insert("provenance".into(), json!("fact"));
    out.insert(
        "body_json".into(),
        json!({
            "kind": entity.kind,
            "language": entity.language,
            "payload": entity.payload,
        }),
    );
    out
}
