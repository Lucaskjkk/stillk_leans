use super::project::analyze_project;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};

pub fn impact_query(
    root_path: Option<&str>,
    target_qualified_name: &str,
    change_kind: &str,
    analysis: Option<Map<String, Value>>,
) -> Result<Map<String, Value>, String> {
    let data = match analysis {
        Some(a) => a,
        None => {
            let root =
                root_path.ok_or_else(|| "root_path required when analysis missing".to_string())?;
            analyze_project(root, &[])?
        }
    };

    let entities = data
        .get("entities")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let name_uses = data
        .get("name_uses")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let edges = data
        .get("edges")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let target_name = target_qualified_name
        .rsplit('.')
        .next()
        .unwrap_or(target_qualified_name);
    let targets: Vec<&Value> = entities
        .iter()
        .filter(|e| {
            e.get("qualified_name").and_then(|v| v.as_str()) == Some(target_qualified_name)
                || e.get("name").and_then(|v| v.as_str()) == Some(target_qualified_name)
                || e.get("name").and_then(|v| v.as_str()) == Some(target_name)
                || e.get("qualified_name")
                    .and_then(|v| v.as_str())
                    .map(|q| q.ends_with(&format!(".{target_qualified_name}")))
                    .unwrap_or(false)
        })
        .collect();

    let target_ids: HashSet<String> = targets
        .iter()
        .filter_map(|t| t.get("id").and_then(|v| v.as_str()).map(|s| s.to_string()))
        .collect();

    let mut impacted: HashMap<String, Value> = HashMap::new();
    for t in &targets {
        if let Some(id) = t.get("id").and_then(|v| v.as_str()) {
            impacted.insert(id.to_string(), (*t).clone());
        }
    }
    let mut impact_edges = Vec::new();
    let mut files: HashSet<String> = HashSet::new();

    let by_id: HashMap<String, &Value> = entities
        .iter()
        .filter_map(|e| {
            e.get("id")
                .and_then(|v| v.as_str())
                .map(|id| (id.to_string(), e))
        })
        .collect();

    for edge in &name_uses {
        let name = edge
            .get("payload")
            .and_then(|p| p.get("name"))
            .and_then(|v| v.as_str());
        if name != Some(target_name) {
            continue;
        }
        let Some(from_id) = edge.get("from_id").and_then(|v| v.as_str()) else {
            continue;
        };
        if impacted.contains_key(from_id) {
            continue;
        }
        if let Some(src) = by_id.get(from_id) {
            impacted.insert(from_id.to_string(), (*src).clone());
            impact_edges.push(json!({
                "from_id": from_id,
                "to_id": target_ids.iter().next().cloned().unwrap_or_else(|| target_name.to_string()),
                "reason": format!("references name `{target_name}`"),
                "evidence": {
                    "path": src.get("file_path"),
                    "line_start": src.get("line_start"),
                    "line_end": src.get("line_end"),
                }
            }));
            if let Some(fp) = src.get("file_path").and_then(|v| v.as_str()) {
                files.insert(fp.to_string());
            }
        }
    }

    for edge in &edges {
        let edge_type = edge.get("edge_type").and_then(|v| v.as_str()).unwrap_or("");
        if edge_type != "imports" && edge_type != "contains" {
            continue;
        }
        let Some(to_id) = edge.get("to_id").and_then(|v| v.as_str()) else {
            continue;
        };
        if !target_ids.contains(to_id) {
            continue;
        }
        let Some(from_id) = edge.get("from_id").and_then(|v| v.as_str()) else {
            continue;
        };
        if impacted.contains_key(from_id) {
            continue;
        }
        if let Some(src) = by_id.get(from_id) {
            impacted.insert(from_id.to_string(), (*src).clone());
            impact_edges.push(json!({
                "from_id": from_id,
                "to_id": to_id,
                "reason": format!("{edge_type} dependency"),
                "evidence": {
                    "path": src.get("file_path"),
                    "line_start": src.get("line_start"),
                    "line_end": src.get("line_end"),
                }
            }));
            if let Some(fp) = src.get("file_path").and_then(|v| v.as_str()) {
                files.insert(fp.to_string());
            }
        }
    }

    for t in &targets {
        if let Some(fp) = t.get("file_path").and_then(|v| v.as_str()) {
            files.insert(fp.to_string());
        }
    }

    let mut files_sorted: Vec<_> = files.into_iter().collect();
    files_sorted.sort();
    let impacted_entities: Vec<Value> = impacted.into_values().collect();
    let summary = format!(
        "Found {} related entities and {} files for `{target_qualified_name}` ({change_kind}).",
        impacted_entities.len(),
        files_sorted.len()
    );

    let mut out = Map::new();
    out.insert(
        "query".into(),
        json!({
            "target_qualified_name": target_qualified_name,
            "change_kind": change_kind,
        }),
    );
    out.insert(
        "impacted_entities".into(),
        Value::Array(impacted_entities.clone()),
    );
    out.insert("edges".into(), Value::Array(impact_edges));
    out.insert("files".into(), json!(files_sorted));
    out.insert("summary".into(), json!(summary));
    out.insert("engine".into(), json!("rust"));
    Ok(out)
}
