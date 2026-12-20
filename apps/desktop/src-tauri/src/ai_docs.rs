//! System documentation generated with a session model key.
//!
//! Only structural catalog fields leave the machine (titles, kinds, short
//! summaries). Source code is never sent. The API key is never stored.

use crate::chat::{ChatConnection, ChatRequest, ChatTurn};
use crate::chat_model::{self, UreqHttp};
use crate::db::{rfc3339_now, DbState};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[cfg(test)]
use crate::chat_model::JsonHttp;

const MAX_CATALOG: usize = 140;
const MAX_FIELD: usize = 220;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiSystemDocSection {
    pub id: String,
    pub title: String,
    pub summary: String,
    #[serde(default)]
    pub bullets: Vec<String>,
    #[serde(default)]
    pub related: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiSystemDoc {
    pub title: String,
    pub overview: String,
    pub sections: Vec<AiSystemDocSection>,
    pub provider: String,
    pub model: String,
    pub generated_at: String,
    pub run_id: Option<String>,
    pub doc_count: usize,
}

pub fn get(db: &DbState, project_id: &str) -> Result<Option<AiSystemDoc>, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    ensure_project(&conn, project_id)?;
    load(&conn, project_id)
}

pub fn generate(
    db: &DbState,
    project_id: &str,
    connection: ChatConnection,
) -> Result<AiSystemDoc, String> {
    let (analysis, catalog) = {
        let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
        ensure_project(&conn, project_id)?;
        let analysis = latest_analysis(&conn, project_id)?
            .ok_or_else(|| "rode uma análise antes de gerar a documentação com IA".to_string())?;
        let catalog = build_catalog(&analysis);
        if catalog.is_empty() {
            return Err("a análise não tem documentos estruturais para a IA".into());
        }
        (analysis, catalog)
    };
    let run_id = analysis
        .get("run_id")
        .and_then(|value| value.as_str())
        .map(|value| value.to_string());
    let prompt = user_prompt(&catalog);
    let request = ChatRequest {
        messages: vec![ChatTurn {
            role: "user".into(),
            content: prompt,
        }],
    };
    let answer = chat_model::complete_json(&request, Some(&connection), &UreqHttp)
        .map_err(|error| format!("não foi possível gerar a documentação: {error}"))?;
    let mut doc = parse_answer(&answer)?;
    doc.provider = connection.provider.trim().to_string();
    doc.model = connection.model.trim().to_string();
    doc.generated_at = rfc3339_now();
    doc.run_id = run_id;
    doc.doc_count = catalog.len();
    if doc.title.trim().is_empty() {
        doc.title = "Documentação do sistema".into();
    }
    if doc.overview.trim().is_empty() {
        return Err("a IA não devolveu um resumo do sistema".into());
    }
    if doc.sections.is_empty() {
        return Err("a IA não devolveu seções de documentação".into());
    }
    {
        let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
        save(&conn, project_id, &doc)?;
    }
    Ok(doc)
}

#[cfg(test)]
fn generate_with_http(
    conn: &Connection,
    project_id: &str,
    analysis: &Value,
    connection: &ChatConnection,
    http: &dyn JsonHttp,
) -> Result<AiSystemDoc, String> {
    let catalog = build_catalog(analysis);
    let prompt = user_prompt(&catalog);
    let request = ChatRequest {
        messages: vec![ChatTurn {
            role: "user".into(),
            content: prompt,
        }],
    };
    let answer = chat_model::complete_json(&request, Some(connection), http)?;
    let mut doc = parse_answer(&answer)?;
    doc.provider = connection.provider.clone();
    doc.model = connection.model.clone();
    doc.generated_at = "now".into();
    doc.run_id = analysis
        .get("run_id")
        .and_then(|value| value.as_str())
        .map(|value| value.to_string());
    doc.doc_count = catalog.len();
    save(conn, project_id, &doc)?;
    Ok(doc)
}

fn build_catalog(analysis: &Value) -> Vec<Value> {
    let Some(docs) = analysis.get("documents").and_then(|value| value.as_array()) else {
        return Vec::new();
    };
    docs.iter()
        .take(MAX_CATALOG)
        .filter_map(|doc| {
            let title = clip(
                doc.get("title")
                    .and_then(|value| value.as_str())
                    .unwrap_or("")
                    .trim(),
                160,
            );
            if title.is_empty() {
                return None;
            }
            let body = doc.get("body_json").cloned().unwrap_or(Value::Null);
            let kind = body
                .get("kind")
                .and_then(|value| value.as_str())
                .unwrap_or("doc");
            let language = body
                .get("language")
                .and_then(|value| value.as_str())
                .unwrap_or("");
            Some(json!({
                "title": title,
                "kind": kind,
                "language": language,
                "summary": clip(
                    doc.get("summary").and_then(|value| value.as_str()).unwrap_or(""),
                    MAX_FIELD,
                ),
                "responsibility": clip(
                    doc.get("responsibility")
                        .and_then(|value| value.as_str())
                        .unwrap_or(""),
                    MAX_FIELD,
                ),
            }))
        })
        .collect()
}

fn user_prompt(catalog: &[Value]) -> String {
    format!(
        "Com base neste catálogo estrutural do projeto, produza a documentação do sistema.\n\
Responda SOMENTE com JSON neste formato exato:\n\
{{\"title\":\"...\",\"overview\":\"...\",\"sections\":[{{\"id\":\"slug\",\"title\":\"...\",\"summary\":\"...\",\"bullets\":[\"...\"],\"related\":[\"titulo.do.doc\"]}}]}}\n\
Seja objetivo: overview com até 4 frases e no máximo 8 seções. Inclua linguagens, módulos principais, fluxos e pontos de atenção.\n\
Catálogo ({count} itens):\n{catalog}",
        count = catalog.len(),
        catalog = Value::Array(catalog.to_vec()),
    )
}

fn parse_answer(raw: &str) -> Result<AiSystemDoc, String> {
    let json_text = extract_json(raw)?;
    let value: Value =
        serde_json::from_str(&json_text).map_err(|_| "a IA devolveu JSON inválido".to_string())?;
    let title = value
        .get("title")
        .and_then(|item| item.as_str())
        .unwrap_or("Documentação do sistema")
        .trim()
        .to_string();
    let overview = value
        .get("overview")
        .and_then(|item| item.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let sections = value
        .get("sections")
        .and_then(|item| item.as_array())
        .map(|items| {
            items
                .iter()
                .enumerate()
                .filter_map(|(index, item)| {
                    let title = item
                        .get("title")
                        .and_then(|value| value.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    if title.is_empty() {
                        return None;
                    }
                    let id = item
                        .get("id")
                        .and_then(|value| value.as_str())
                        .map(|value| value.trim().to_string())
                        .filter(|value| !value.is_empty())
                        .unwrap_or_else(|| format!("secao-{}", index + 1));
                    let summary = item
                        .get("summary")
                        .and_then(|value| value.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    let bullets = string_list(item.get("bullets"));
                    let related = string_list(item.get("related"));
                    Some(AiSystemDocSection {
                        id,
                        title,
                        summary,
                        bullets,
                        related,
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    Ok(AiSystemDoc {
        title,
        overview,
        sections,
        provider: String::new(),
        model: String::new(),
        generated_at: String::new(),
        run_id: None,
        doc_count: 0,
    })
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(|item| item.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str())
                .map(|item| item.trim().to_string())
                .filter(|item| !item.is_empty())
                .take(24)
                .collect()
        })
        .unwrap_or_default()
}

fn extract_json(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.starts_with('{') {
        return Ok(trimmed.to_string());
    }
    if let Some(start) = trimmed.find("```") {
        let after = &trimmed[start + 3..];
        let after = after
            .strip_prefix("json")
            .or_else(|| after.strip_prefix("JSON"))
            .unwrap_or(after)
            .trim_start();
        if let Some(end) = after.find("```") {
            return Ok(after[..end].trim().to_string());
        }
    }
    if let (Some(start), Some(end)) = (trimmed.find('{'), trimmed.rfind('}')) {
        if end > start {
            return Ok(trimmed[start..=end].to_string());
        }
    }
    Err("a IA não devolveu um JSON utilizável".into())
}

fn clip(value: &str, max: usize) -> String {
    let trimmed = value.trim();
    if trimmed.chars().count() <= max {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

fn latest_analysis(conn: &Connection, project_id: &str) -> Result<Option<Value>, String> {
    let result: Result<String, rusqlite::Error> = conn.query_row(
        "SELECT result_json FROM analysis_runs
         WHERE project_id = ?1 AND status = 'completed'
         ORDER BY finished_at DESC LIMIT 1",
        params![project_id],
        |row| row.get(0),
    );
    match result {
        Ok(json) => serde_json::from_str(&json)
            .map(Some)
            .map_err(|e| e.to_string()),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn ensure_project(conn: &Connection, project_id: &str) -> Result<(), String> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM projects WHERE id = ?1",
            params![project_id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    if count == 0 {
        Err("projeto não encontrado".into())
    } else {
        Ok(())
    }
}

fn load(conn: &Connection, project_id: &str) -> Result<Option<AiSystemDoc>, String> {
    let result: Result<String, rusqlite::Error> = conn.query_row(
        "SELECT doc_json FROM ai_system_docs WHERE project_id = ?1",
        params![project_id],
        |row| row.get(0),
    );
    match result {
        Ok(json) => serde_json::from_str(&json)
            .map(Some)
            .map_err(|e| e.to_string()),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn save(conn: &Connection, project_id: &str, doc: &AiSystemDoc) -> Result<(), String> {
    let now = rfc3339_now();
    let json = serde_json::to_string(doc).map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO ai_system_docs (project_id, doc_json, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?3)
         ON CONFLICT(project_id) DO UPDATE SET
           doc_json = excluded.doc_json,
           updated_at = excluded.updated_at",
        params![project_id, json, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat_model::{HttpRequest, HttpResponse};
    use crate::db;
    use std::sync::Mutex;

    struct Scripted {
        body: String,
        seen: Mutex<Vec<HttpRequest>>,
    }

    impl JsonHttp for Scripted {
        fn exchange(&self, request: &HttpRequest) -> Result<HttpResponse, String> {
            self.seen.lock().unwrap().push(request.clone());
            Ok(HttpResponse {
                status: 200,
                body: self.body.clone(),
            })
        }
    }

    fn ready_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        db::apply_schema(&conn).unwrap();
        conn.execute(
            "INSERT INTO workspaces (id, name, created_at) VALUES ('ws', 'Lens', '1')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO projects (id, workspace_id, name, root_path, settings_json, created_at)
             VALUES ('proj', 'ws', 'App', '/tmp/app', '{}', '1')",
            [],
        )
        .unwrap();
        conn
    }

    #[test]
    fn builds_catalog_without_source_payload() {
        let analysis = json!({
            "run_id": "run-1",
            "documents": [{
                "title": "app.page.Home",
                "summary": "página inicial",
                "responsibility": "renderiza home",
                "body_json": {
                    "kind": "function",
                    "language": "typescript",
                    "payload": { "source": "export function Home(){}" }
                }
            }]
        });
        let catalog = build_catalog(&analysis);
        assert_eq!(catalog.len(), 1);
        assert_eq!(catalog[0]["title"], "app.page.Home");
        assert!(catalog[0].get("payload").is_none());
        assert!(!catalog[0].to_string().contains("export function"));
    }

    #[test]
    fn parses_fenced_json_and_persists() {
        let conn = ready_db();
        let http = Scripted {
            body: r#"{"candidates":[{"content":{"parts":[{"text":"```json\n{\"title\":\"Sistema\",\"overview\":\"App local-first\",\"sections\":[{\"id\":\"arquitetura\",\"title\":\"Arquitetura\",\"summary\":\"Desktop + engine\",\"bullets\":[\"Tauri\"],\"related\":[\"app.page\"]}]}\n```"}]}}]}"#.into(),
            seen: Mutex::new(vec![]),
        };
        let connection = ChatConnection {
            provider: "gemini".into(),
            api_key: "sk-test-secret-value".into(),
            model: "gemini-3.8-flash".into(),
            base_url: String::new(),
        };
        let analysis = json!({
            "run_id": "run-1",
            "documents": [{
                "title": "app.page",
                "summary": "página",
                "responsibility": "entrada",
                "body_json": { "kind": "module", "language": "typescript" }
            }]
        });
        let doc = generate_with_http(&conn, "proj", &analysis, &connection, &http).unwrap();
        assert_eq!(doc.title, "Sistema");
        assert_eq!(doc.sections.len(), 1);
        assert_eq!(doc.sections[0].title, "Arquitetura");
        let stored = load(&conn, "proj").unwrap().unwrap();
        assert_eq!(stored.overview, "App local-first");
        let body = http.seen.lock().unwrap()[0]
            .body
            .as_ref()
            .unwrap()
            .to_string();
        assert!(!body.contains("sk-test-secret-value"));
    }
}
