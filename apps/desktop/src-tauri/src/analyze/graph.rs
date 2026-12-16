use super::models::{ExtractedEdge, ExtractedEntity};
use serde_json::{json, Map, Value};

fn layer_for(kind: &str) -> &'static str {
    match kind {
        "django_model" => "backend",
        "external_module" => "external",
        "db_table" => "database",
        _ => "code",
    }
}

pub fn build_graph(entities: &[ExtractedEntity], edges: &[ExtractedEdge]) -> Map<String, Value> {
    let viz = ["contains", "imports", "references_table", "fk"];
    let mut nodes = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for entity in entities {
        if entity.kind == "external_module" || !seen.insert(entity.id.clone()) {
            continue;
        }
        nodes.push(json!({
            "id": entity.id,
            "kind": entity.kind,
            "label": entity.name,
            "layer": layer_for(&entity.kind),
            "payload": {
                "qualified_name": entity.qualified_name,
                "file_path": entity.file_path,
                "line_start": entity.line_start,
                "line_end": entity.line_end,
            }
        }));
    }
    let node_ids: std::collections::HashSet<String> = nodes
        .iter()
        .filter_map(|n| n.get("id").and_then(|v| v.as_str()).map(|s| s.to_string()))
        .collect();
    let mut graph_edges = Vec::new();
    for edge in edges {
        if !viz.contains(&edge.edge_type.as_str()) {
            continue;
        }
        if !node_ids.contains(&edge.from_id) || !node_ids.contains(&edge.to_id) {
            continue;
        }
        graph_edges.push(json!({
            "id": edge.id,
            "from_id": edge.from_id,
            "to_id": edge.to_id,
            "edge_type": edge.edge_type,
            "payload": edge.payload,
        }));
    }
    let mut out = Map::new();
    out.insert("nodes".into(), Value::Array(nodes));
    out.insert("edges".into(), Value::Array(graph_edges));
    out
}
