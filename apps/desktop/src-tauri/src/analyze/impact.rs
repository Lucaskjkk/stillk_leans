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

    if matches!(change_kind, "delete" | "rename") {
        let target_files: HashSet<String> = targets
            .iter()
            .filter_map(|t| {
                t.get("file_path")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            })
            .collect();
        let module_ids: HashSet<String> = entities
            .iter()
            .filter(|e| e.get("kind").and_then(|v| v.as_str()) == Some("module"))
            .filter(|e| {
                e.get("file_path")
                    .and_then(|v| v.as_str())
                    .is_some_and(|path| target_files.contains(path))
            })
            .filter_map(|e| e.get("id").and_then(|v| v.as_str()).map(|s| s.to_string()))
            .collect();
        for edge in &edges {
            if edge.get("edge_type").and_then(|v| v.as_str()) != Some("imports") {
                continue;
            }
            let Some(to_id) = edge.get("to_id").and_then(|v| v.as_str()) else {
                continue;
            };
            if !module_ids.contains(to_id) {
                continue;
            }
            let Some(from_id) = edge.get("from_id").and_then(|v| v.as_str()) else {
                continue;
            };
            if impacted.contains_key(from_id) || target_ids.contains(from_id) {
                continue;
            }
            if let Some(src) = by_id.get(from_id) {
                impacted.insert(from_id.to_string(), (*src).clone());
                impact_edges.push(json!({
                    "from_id": from_id,
                    "to_id": to_id,
                    "reason": "importa o arquivo deste símbolo",
                    "role": "importa",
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
    }

    for edge in &mut impact_edges {
        if edge.get("role").is_none() {
            let reason = edge.get("reason").and_then(|v| v.as_str()).unwrap_or("");
            let role = if reason.contains("references") {
                "usa"
            } else if reason.starts_with("contains") {
                "declara"
            } else if reason.starts_with("imports") {
                "importa"
            } else {
                "relaciona"
            };
            let reason_pt = match role {
                "usa" => format!("usa o nome `{target_name}`"),
                "declara" => "declara este símbolo".to_string(),
                "importa" => "importa este símbolo".to_string(),
                _ => "está ligado a este símbolo".to_string(),
            };
            edge["role"] = json!(role);
            edge["reason"] = json!(reason_pt);
        }
    }

    for t in &targets {
        if let Some(fp) = t.get("file_path").and_then(|v| v.as_str()) {
            files.insert(fp.to_string());
        }
    }

    let mut files_sorted: Vec<_> = files.into_iter().collect();
    files_sorted.sort();
    let mut impacted_entities: Vec<Value> = impacted
        .iter()
        .filter(|(id, _)| !target_ids.contains(*id))
        .map(|(_, entity)| (*entity).clone())
        .collect();
    impacted_entities.sort_by(|a, b| {
        let fa = a.get("file_path").and_then(|v| v.as_str()).unwrap_or("");
        let fb = b.get("file_path").and_then(|v| v.as_str()).unwrap_or("");
        let la = a.get("line_start").and_then(|v| v.as_u64()).unwrap_or(0);
        let lb = b.get("line_start").and_then(|v| v.as_u64()).unwrap_or(0);
        fa.cmp(fb).then(la.cmp(&lb))
    });

    let uses = impact_edges
        .iter()
        .filter(|e| e.get("role").and_then(|v| v.as_str()) == Some("usa"))
        .count();
    let imports = impact_edges
        .iter()
        .filter(|e| e.get("role").and_then(|v| v.as_str()) == Some("importa"))
        .count();
    let found = !targets.is_empty();
    let (headline, explanation) = explain_change(
        change_kind,
        target_qualified_name,
        found,
        uses,
        imports,
        files_sorted.len(),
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
        "targets".into(),
        json!(targets.iter().map(|t| (*t).clone()).collect::<Vec<_>>()),
    );
    out.insert("impacted_entities".into(), Value::Array(impacted_entities));
    out.insert("edges".into(), Value::Array(impact_edges));
    out.insert("files".into(), json!(files_sorted));
    out.insert("summary".into(), json!(headline));
    out.insert("headline".into(), json!(headline));
    out.insert("explanation".into(), json!(explanation));
    out.insert("found".into(), json!(found));
    out.insert("engine".into(), json!("rust"));
    Ok(out)
}

fn explain_change(
    change_kind: &str,
    target: &str,
    found: bool,
    uses: usize,
    imports: usize,
    files: usize,
) -> (String, String) {
    if !found {
        return (
            format!("Não encontrei `{target}` neste projeto."),
            "Escolha um símbolo da lista. O nome precisa existir na última análise.".into(),
        );
    }
    let use_word = if uses == 1 { "uso" } else { "usos" };
    let import_word = if imports == 1 {
        "importação"
    } else {
        "importações"
    };
    let headline = match change_kind {
        "rename" => format!("Renomear `{target}` pede atualização em {uses} {use_word}."),
        "delete" => {
            format!("Remover `{target}` afeta {uses} {use_word} e {imports} {import_word}.")
        }
        _ => format!("Mudar `{target}` alcança {uses} trechos que leem esse nome."),
    };
    let explanation = if uses == 0 && imports == 0 {
        "Nenhum outro símbolo depende desse nome. A mudança fica no próprio arquivo.".into()
    } else {
        format!(
            "Revise {files} arquivo(s). Cada item abaixo diz se usa o nome, declara o símbolo ou importa o arquivo."
        )
    };
    (headline, explanation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample() -> Map<String, Value> {
        json!({
            "entities": [
                {"id":"fn","kind":"function","name":"applyDiscount","qualified_name":"lib.prices.applyDiscount","file_path":"lib/prices.ts","line_start":3,"line_end":5},
                {"id":"card","kind":"function","name":"ProductCard","qualified_name":"components.ProductCard","file_path":"components/ProductCard.tsx","line_start":9,"line_end":17},
                {"id":"mod","kind":"module","name":"prices","qualified_name":"lib.prices","file_path":"lib/prices.ts","line_start":1,"line_end":9},
                {"id":"page","kind":"module","name":"page","qualified_name":"app.page","file_path":"app/page.tsx","line_start":1,"line_end":8}
            ],
            "name_uses": [
                {"from_id":"card","to_id":"name:applyDiscount","edge_type":"uses_name","payload":{"name":"applyDiscount"}}
            ],
            "edges": [
                {"from_id":"page","to_id":"mod","edge_type":"imports"}
            ]
        })
        .as_object()
        .unwrap()
        .clone()
    }

    #[test]
    fn explains_a_rename_with_the_caller_and_importer() {
        let report = impact_query(None, "applyDiscount", "rename", Some(sample())).unwrap();
        let summary = report.get("summary").and_then(|v| v.as_str()).unwrap();
        assert!(summary.contains("Renomear"));
        assert!(summary.contains("1 uso"));
        let roles: Vec<_> = report
            .get("edges")
            .and_then(|v| v.as_array())
            .unwrap()
            .iter()
            .filter_map(|e| e.get("role").and_then(|v| v.as_str()))
            .collect();
        assert!(roles.contains(&"usa"));
        assert!(roles.contains(&"importa"));
        assert!(report.get("found").and_then(|v| v.as_bool()) == Some(true));
    }

    #[test]
    fn says_when_the_symbol_is_missing() {
        let report = impact_query(None, "naoexiste", "field_change", Some(sample())).unwrap();
        assert!(report.get("found").and_then(|v| v.as_bool()) == Some(false));
        let summary = report.get("summary").and_then(|v| v.as_str()).unwrap();
        assert!(summary.contains("Não encontrei"));
    }
}
