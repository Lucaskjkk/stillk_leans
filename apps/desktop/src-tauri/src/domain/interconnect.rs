use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct KindCount {
    pub kind: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LinkPreview {
    pub id: String,
    pub from: String,
    pub to: String,
    pub edge_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HubNode {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub degree: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InterconnectSummary {
    pub kind_counts: Vec<KindCount>,
    pub links: Vec<LinkPreview>,
    pub hubs: Vec<HubNode>,
    pub import_count: u32,
    pub contains_count: u32,
    pub other_edge_count: u32,
}

fn entity_label(entity: Option<&Value>, fallback: &str) -> String {
    let Some(entity) = entity else {
        return fallback.to_string();
    };
    if let Some(name) = entity.get("name").and_then(|v| v.as_str()) {
        if !name.is_empty() {
            return name.to_string();
        }
    }
    if let Some(qn) = entity.get("qualified_name").and_then(|v| v.as_str()) {
        if !qn.is_empty() {
            return qn.to_string();
        }
    }
    fallback.to_string()
}

pub fn summarize_interconnect(analysis: &Value) -> Option<InterconnectSummary> {
    if analysis.is_null() {
        return None;
    }
    let entities = analysis.get("entities")?.as_array()?;
    let edges = analysis.get("edges")?.as_array()?;
    let graph_nodes = analysis
        .get("graph")
        .and_then(|g| g.get("nodes"))
        .and_then(|n| n.as_array())
        .cloned()
        .unwrap_or_default();

    let mut by_id: HashMap<&str, &Value> = HashMap::new();
    for entity in entities {
        if let Some(id) = entity.get("id").and_then(|v| v.as_str()) {
            by_id.insert(id, entity);
        }
    }

    let mut kind_map: HashMap<String, u32> = HashMap::new();
    for entity in entities {
        let kind = entity
            .get("kind")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();
        *kind_map.entry(kind).or_insert(0) += 1;
    }
    let mut kind_counts: Vec<KindCount> = kind_map
        .into_iter()
        .map(|(kind, count)| KindCount { kind, count })
        .collect();
    kind_counts.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.kind.cmp(&b.kind)));

    let mut import_count = 0u32;
    let mut contains_count = 0u32;
    let mut other_edge_count = 0u32;
    let mut degree: HashMap<String, u32> = HashMap::new();

    for edge in edges {
        let edge_type = edge.get("edge_type").and_then(|v| v.as_str()).unwrap_or("");
        match edge_type {
            "imports" => import_count += 1,
            "contains" => contains_count += 1,
            _ => other_edge_count += 1,
        }
        if let Some(from_id) = edge.get("from_id").and_then(|v| v.as_str()) {
            *degree.entry(from_id.to_string()).or_insert(0) += 1;
        }
        if let Some(to_id) = edge.get("to_id").and_then(|v| v.as_str()) {
            *degree.entry(to_id.to_string()).or_insert(0) += 1;
        }
    }

    let links: Vec<LinkPreview> = edges
        .iter()
        .filter(|e| e.get("edge_type").and_then(|v| v.as_str()) != Some("contains"))
        .take(12)
        .filter_map(|e| {
            let id = e.get("id")?.as_str()?.to_string();
            let from_id = e.get("from_id")?.as_str()?;
            let to_id = e.get("to_id")?.as_str()?;
            let edge_type = e.get("edge_type")?.as_str()?.to_string();
            Some(LinkPreview {
                id,
                from: entity_label(by_id.get(from_id).copied(), from_id),
                to: entity_label(by_id.get(to_id).copied(), to_id),
                edge_type,
            })
        })
        .collect();

    let mut hubs: Vec<(String, u32)> = degree.into_iter().collect();
    hubs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let hubs: Vec<HubNode> = hubs
        .into_iter()
        .take(8)
        .map(|(id, deg)| {
            let entity = by_id.get(id.as_str()).copied();
            let graph_node = graph_nodes
                .iter()
                .find(|n| n.get("id").and_then(|v| v.as_str()) == Some(id.as_str()));
            let graph_label = graph_node
                .and_then(|n| n.get("label"))
                .and_then(|v| v.as_str())
                .unwrap_or(id.as_str());
            let kind = entity
                .and_then(|e| e.get("kind"))
                .and_then(|v| v.as_str())
                .or_else(|| {
                    graph_node
                        .and_then(|n| n.get("kind"))
                        .and_then(|v| v.as_str())
                })
                .unwrap_or("node")
                .to_string();
            HubNode {
                id: id.clone(),
                label: entity_label(entity, graph_label),
                kind,
                degree: deg,
            }
        })
        .collect();

    Some(InterconnectSummary {
        kind_counts,
        links,
        hubs,
        import_count,
        contains_count,
        other_edge_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn returns_none_for_null() {
        assert!(summarize_interconnect(&Value::Null).is_none());
    }

    #[test]
    fn summarizes_kinds_hubs_and_links() {
        let sample = json!({
            "entities": [
                {"id":"m1","kind":"module","name":"services","qualified_name":"sample_app.services"},
                {"id":"m2","kind":"module","name":"models","qualified_name":"sample_app.models"},
                {"id":"c1","kind":"django_model","name":"Product","qualified_name":"sample_app.models.Product"}
            ],
            "edges": [
                {"id":"e1","from_id":"m1","to_id":"m2","edge_type":"imports"},
                {"id":"e2","from_id":"m2","to_id":"c1","edge_type":"contains"}
            ],
            "graph": {
                "nodes": [
                    {"id":"m1","kind":"module","label":"services"},
                    {"id":"m2","kind":"module","label":"models"},
                    {"id":"c1","kind":"django_model","label":"Product"}
                ]
            }
        });
        let summary = summarize_interconnect(&sample).unwrap();
        assert_eq!(
            summary.kind_counts[0],
            KindCount {
                kind: "module".into(),
                count: 2
            }
        );
        assert_eq!(summary.import_count, 1);
        assert_eq!(summary.contains_count, 1);
        assert_eq!(summary.links[0].from, "services");
        assert_eq!(summary.links[0].to, "models");
        assert_eq!(summary.links[0].edge_type, "imports");
        assert!(summary.hubs[0].degree > 0);
    }
}
