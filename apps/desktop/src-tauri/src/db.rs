use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};

pub struct DbState(pub Mutex<Connection>);

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Profile {
    pub id: String,
    pub display_name: String,
    pub email: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub members: Vec<WorkspaceMember>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WorkspaceMember {
    pub email: String,
    pub role: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Project {
    pub id: String,
    pub workspace_id: Option<String>,
    pub name: String,
    pub root_path: String,
    pub created_at: String,
    pub last_analyzed_at: Option<String>,
    pub settings_json: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AnalysisSummary {
    pub id: String,
    pub project_id: String,
    pub status: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub stats_json: String,
    pub error: Option<String>,
}

fn db_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("app data dir: {e}"))?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("create app data dir: {e}"))?;
    Ok(dir.join("stillk_lens.sqlite3"))
}

pub fn init_db(app: &AppHandle) -> Result<Connection, String> {
    let path = db_path(app)?;
    let conn = Connection::open(path).map_err(|e| format!("open sqlite: {e}"))?;
    conn.execute_batch(
        r#"
        PRAGMA foreign_keys = ON;
        CREATE TABLE IF NOT EXISTS profile (
          id TEXT PRIMARY KEY,
          display_name TEXT NOT NULL,
          email TEXT
        );
        CREATE TABLE IF NOT EXISTS workspaces (
          id TEXT PRIMARY KEY,
          name TEXT NOT NULL,
          created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS workspace_members (
          id TEXT PRIMARY KEY,
          workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
          email TEXT NOT NULL,
          role TEXT NOT NULL DEFAULT 'member',
          UNIQUE(workspace_id, email)
        );
        CREATE TABLE IF NOT EXISTS projects (
          id TEXT PRIMARY KEY,
          workspace_id TEXT REFERENCES workspaces(id) ON DELETE SET NULL,
          name TEXT NOT NULL,
          root_path TEXT NOT NULL UNIQUE,
          created_at TEXT NOT NULL,
          last_analyzed_at TEXT,
          settings_json TEXT NOT NULL DEFAULT '{}'
        );
        CREATE TABLE IF NOT EXISTS analysis_runs (
          id TEXT PRIMARY KEY,
          project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
          status TEXT NOT NULL,
          started_at TEXT NOT NULL,
          finished_at TEXT,
          engine_version TEXT,
          stats_json TEXT NOT NULL DEFAULT '{}',
          error TEXT,
          result_json TEXT
        );
        CREATE TABLE IF NOT EXISTS entities (
          id TEXT NOT NULL,
          run_id TEXT NOT NULL REFERENCES analysis_runs(id) ON DELETE CASCADE,
          kind TEXT NOT NULL,
          qualified_name TEXT NOT NULL,
          name TEXT,
          file_path TEXT,
          line_start INTEGER,
          line_end INTEGER,
          payload_json TEXT NOT NULL DEFAULT '{}',
          PRIMARY KEY (run_id, id)
        );
        CREATE TABLE IF NOT EXISTS edges (
          id TEXT NOT NULL,
          run_id TEXT NOT NULL REFERENCES analysis_runs(id) ON DELETE CASCADE,
          from_id TEXT NOT NULL,
          to_id TEXT NOT NULL,
          edge_type TEXT NOT NULL,
          payload_json TEXT NOT NULL DEFAULT '{}',
          PRIMARY KEY (run_id, id)
        );
        CREATE TABLE IF NOT EXISTS documents (
          id TEXT PRIMARY KEY,
          run_id TEXT NOT NULL REFERENCES analysis_runs(id) ON DELETE CASCADE,
          entity_id TEXT NOT NULL,
          title TEXT NOT NULL,
          doc_json TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS impact_reports (
          id TEXT PRIMARY KEY,
          project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
          run_id TEXT,
          query_json TEXT NOT NULL,
          report_json TEXT NOT NULL,
          created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_entities_run_kind ON entities(run_id, kind);
        CREATE INDEX IF NOT EXISTS idx_entities_qname ON entities(qualified_name);
        CREATE INDEX IF NOT EXISTS idx_documents_title ON documents(title);
        "#,
    )
    .map_err(|e| format!("migrate sqlite: {e}"))?;
    // Lightweight migration for older alpha DBs
    let _ = conn.execute("ALTER TABLE projects ADD COLUMN workspace_id TEXT", []);
    Ok(conn)
}

pub fn get_profile(db: &State<DbState>) -> Result<Option<Profile>, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    match conn.query_row(
        "SELECT id, display_name, email FROM profile LIMIT 1",
        [],
        |row| {
            Ok(Profile {
                id: row.get(0)?,
                display_name: row.get(1)?,
                email: row.get(2)?,
            })
        },
    ) {
        Ok(profile) => Ok(Some(profile)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

pub fn upsert_profile(
    db: &State<DbState>,
    display_name: &str,
    email: Option<&str>,
) -> Result<Profile, String> {
    let name = display_name.trim();
    if name.is_empty() {
        return Err("nome do perfil é obrigatório".into());
    }
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let existing = conn.query_row("SELECT id FROM profile LIMIT 1", [], |row| {
        row.get::<_, String>(0)
    });
    let email_clean = email.map(str::trim).filter(|e| !e.is_empty());
    match existing {
        Ok(id) => {
            conn.execute(
                "UPDATE profile SET display_name = ?1, email = ?2 WHERE id = ?3",
                params![name, email_clean, id],
            )
            .map_err(|e| e.to_string())?;
            Ok(Profile {
                id,
                display_name: name.to_string(),
                email: email_clean.map(str::to_string),
            })
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            let id = uuid_v4();
            conn.execute(
                "INSERT INTO profile (id, display_name, email) VALUES (?1, ?2, ?3)",
                params![id, name, email_clean],
            )
            .map_err(|e| e.to_string())?;
            Ok(Profile {
                id,
                display_name: name.to_string(),
                email: email_clean.map(str::to_string),
            })
        }
        Err(e) => Err(e.to_string()),
    }
}

pub fn update_workspace_name(
    db: &State<DbState>,
    workspace_id: &str,
    name: &str,
) -> Result<Workspace, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("nome do workspace é obrigatório".into());
    }
    {
        let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
        let updated = conn
            .execute(
                "UPDATE workspaces SET name = ?1 WHERE id = ?2",
                params![trimmed, workspace_id],
            )
            .map_err(|e| e.to_string())?;
        if updated == 0 {
            return Err("workspace não encontrado".into());
        }
    }
    get_workspace(db)?.ok_or_else(|| "workspace não encontrado".into())
}

pub fn add_workspace_member(
    db: &State<DbState>,
    workspace_id: &str,
    email: &str,
) -> Result<Workspace, String> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Err("e-mail inválido".into());
    }
    {
        let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM workspace_members WHERE workspace_id = ?1",
                params![workspace_id],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        if count >= 2 {
            return Err("workspace aceita no máximo 2 convidados".into());
        }
        let exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM workspace_members
                 WHERE workspace_id = ?1 AND lower(email) = lower(?2)",
                params![workspace_id, trimmed],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        if exists > 0 {
            return Err("este e-mail já foi convidado".into());
        }
        let member_id = uuid_v4();
        conn.execute(
            "INSERT INTO workspace_members (id, workspace_id, email, role)
             VALUES (?1, ?2, ?3, 'member')",
            params![member_id, workspace_id, trimmed],
        )
        .map_err(|e| e.to_string())?;
    }
    get_workspace(db)?.ok_or_else(|| "workspace não encontrado".into())
}

pub fn remove_workspace_member(
    db: &State<DbState>,
    workspace_id: &str,
    email: &str,
) -> Result<Workspace, String> {
    {
        let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
        let deleted = conn
            .execute(
                "DELETE FROM workspace_members
                 WHERE workspace_id = ?1 AND lower(email) = lower(?2)",
                params![workspace_id, email.trim()],
            )
            .map_err(|e| e.to_string())?;
        if deleted == 0 {
            return Err("convidado não encontrado".into());
        }
    }
    get_workspace(db)?.ok_or_else(|| "workspace não encontrado".into())
}

pub fn get_workspace(db: &State<DbState>) -> Result<Option<Workspace>, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let workspace = conn.query_row(
        "SELECT id, name, created_at FROM workspaces ORDER BY created_at ASC LIMIT 1",
        [],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        },
    );
    match workspace {
        Ok((id, name, created_at)) => {
            let mut stmt = conn
                .prepare(
                    "SELECT email, role FROM workspace_members
                     WHERE workspace_id = ?1 ORDER BY email ASC",
                )
                .map_err(|e| e.to_string())?;
            let members = stmt
                .query_map(params![id], |row| {
                    Ok(WorkspaceMember {
                        email: row.get(0)?,
                        role: row.get(1)?,
                    })
                })
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            Ok(Some(Workspace {
                id,
                name,
                created_at,
                members,
            }))
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

pub fn create_workspace(
    db: &State<DbState>,
    id: &str,
    name: &str,
    member_emails: &[String],
) -> Result<Workspace, String> {
    if member_emails.len() > 2 {
        return Err("workspace accepts at most 2 invited people".into());
    }
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let existing: i64 = conn
        .query_row("SELECT COUNT(*) FROM workspaces", [], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    if existing > 0 {
        return Err("a local workspace already exists".into());
    }

    let now = chrono_now();
    conn.execute(
        "INSERT INTO workspaces (id, name, created_at) VALUES (?1, ?2, ?3)",
        params![id, name, now],
    )
    .map_err(|e| e.to_string())?;

    let mut members = Vec::new();
    for email in member_emails {
        let trimmed = email.trim();
        if trimmed.is_empty() {
            continue;
        }
        let member_id = uuid_v4();
        conn.execute(
            "INSERT INTO workspace_members (id, workspace_id, email, role)
             VALUES (?1, ?2, ?3, 'member')",
            params![member_id, id, trimmed],
        )
        .map_err(|e| e.to_string())?;
        members.push(WorkspaceMember {
            email: trimmed.to_string(),
            role: "member".into(),
        });
    }

    Ok(Workspace {
        id: id.to_string(),
        name: name.to_string(),
        created_at: now,
        members,
    })
}

pub fn list_projects(db: &State<DbState>) -> Result<Vec<Project>, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, workspace_id, name, root_path, created_at, last_analyzed_at, settings_json
             FROM projects ORDER BY created_at DESC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(Project {
                id: row.get(0)?,
                workspace_id: row.get(1)?,
                name: row.get(2)?,
                root_path: row.get(3)?,
                created_at: row.get(4)?,
                last_analyzed_at: row.get(5)?,
                settings_json: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

pub fn upsert_project(
    db: &State<DbState>,
    id: &str,
    workspace_id: Option<&str>,
    name: &str,
    root_path: &str,
    settings_json: &str,
) -> Result<Project, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let now = chrono_now();
    conn.execute(
        "INSERT INTO projects (id, workspace_id, name, root_path, created_at, settings_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(root_path) DO UPDATE SET
           name=excluded.name,
           workspace_id=COALESCE(excluded.workspace_id, projects.workspace_id),
           settings_json=excluded.settings_json",
        params![id, workspace_id, name, root_path, now, settings_json],
    )
    .map_err(|e| e.to_string())?;

    conn.query_row(
        "SELECT id, workspace_id, name, root_path, created_at, last_analyzed_at, settings_json
         FROM projects WHERE root_path = ?1",
        params![root_path],
        |row| {
            Ok(Project {
                id: row.get(0)?,
                workspace_id: row.get(1)?,
                name: row.get(2)?,
                root_path: row.get(3)?,
                created_at: row.get(4)?,
                last_analyzed_at: row.get(5)?,
                settings_json: row.get(6)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

pub fn delete_project(db: &State<DbState>, project_id: &str) -> Result<(), String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    conn.execute("DELETE FROM projects WHERE id = ?1", params![project_id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn update_project_settings(
    db: &State<DbState>,
    project_id: &str,
    settings_json: &str,
) -> Result<(), String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    conn.execute(
        "UPDATE projects SET settings_json = ?1 WHERE id = ?2",
        params![settings_json, project_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn save_analysis(
    db: &State<DbState>,
    project_id: &str,
    result: &Value,
) -> Result<AnalysisSummary, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let run_id = result
        .get("run_id")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();
    let now = chrono_now();
    let stats = result
        .get("stats")
        .cloned()
        .unwrap_or(Value::Object(Default::default()));
    let stats_json = stats.to_string();
    let result_json = result.to_string();

    conn.execute(
        "INSERT INTO analysis_runs (id, project_id, status, started_at, finished_at, stats_json, result_json)
         VALUES (?1, ?2, 'completed', ?3, ?3, ?4, ?5)",
        params![run_id, project_id, now, stats_json, result_json],
    )
    .map_err(|e| e.to_string())?;

    conn.execute(
        "UPDATE projects SET last_analyzed_at = ?1 WHERE id = ?2",
        params![now, project_id],
    )
    .map_err(|e| e.to_string())?;

    // Clear previous entity rows for older runs of this project to keep DB lean (alpha)
    conn.execute(
        "DELETE FROM entities WHERE run_id IN (SELECT id FROM analysis_runs WHERE project_id = ?1 AND id != ?2)",
        params![project_id, run_id],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM edges WHERE run_id IN (SELECT id FROM analysis_runs WHERE project_id = ?1 AND id != ?2)",
        params![project_id, run_id],
    )
    .map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM documents WHERE run_id IN (SELECT id FROM analysis_runs WHERE project_id = ?1 AND id != ?2)",
        params![project_id, run_id],
    )
    .map_err(|e| e.to_string())?;

    if let Some(entities) = result.get("entities").and_then(|v| v.as_array()) {
        for entity in entities {
            let id = entity.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let kind = entity.get("kind").and_then(|v| v.as_str()).unwrap_or("");
            let qn = entity
                .get("qualified_name")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let name = entity.get("name").and_then(|v| v.as_str());
            let file_path = entity.get("file_path").and_then(|v| v.as_str());
            let line_start = entity.get("line_start").and_then(|v| v.as_i64());
            let line_end = entity.get("line_end").and_then(|v| v.as_i64());
            let payload = entity
                .get("payload")
                .cloned()
                .unwrap_or(Value::Object(Default::default()))
                .to_string();
            conn.execute(
                "INSERT OR REPLACE INTO entities
                 (id, run_id, kind, qualified_name, name, file_path, line_start, line_end, payload_json)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![
                    id,
                    run_id,
                    kind,
                    qn,
                    name,
                    file_path,
                    line_start,
                    line_end,
                    payload
                ],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    if let Some(edges) = result.get("edges").and_then(|v| v.as_array()) {
        for edge in edges {
            let id = edge.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let from_id = edge.get("from_id").and_then(|v| v.as_str()).unwrap_or("");
            let to_id = edge.get("to_id").and_then(|v| v.as_str()).unwrap_or("");
            let edge_type = edge.get("edge_type").and_then(|v| v.as_str()).unwrap_or("");
            let payload = edge
                .get("payload")
                .cloned()
                .unwrap_or(Value::Object(Default::default()))
                .to_string();
            conn.execute(
                "INSERT OR REPLACE INTO edges (id, run_id, from_id, to_id, edge_type, payload_json)
                 VALUES (?1,?2,?3,?4,?5,?6)",
                params![id, run_id, from_id, to_id, edge_type, payload],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    if let Some(docs) = result.get("documents").and_then(|v| v.as_array()) {
        for (i, doc) in docs.iter().enumerate() {
            let entity_id = doc.get("entity_id").and_then(|v| v.as_str()).unwrap_or("");
            let title = doc.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let id = format!("{run_id}:{i}:{entity_id}");
            conn.execute(
                "INSERT OR REPLACE INTO documents (id, run_id, entity_id, title, doc_json)
                 VALUES (?1,?2,?3,?4,?5)",
                params![id, run_id, entity_id, title, doc.to_string()],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    Ok(AnalysisSummary {
        id: run_id,
        project_id: project_id.to_string(),
        status: "completed".into(),
        started_at: now.clone(),
        finished_at: Some(now),
        stats_json,
        error: None,
    })
}

pub fn latest_result(db: &State<DbState>, project_id: &str) -> Result<Option<Value>, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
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

pub fn save_impact(db: &State<DbState>, project_id: &str, report: &Value) -> Result<(), String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let id = uuid_v4();
    let now = chrono_now();
    let query = report
        .get("query")
        .cloned()
        .unwrap_or(Value::Object(Default::default()));
    conn.execute(
        "INSERT INTO impact_reports (id, project_id, query_json, report_json, created_at)
         VALUES (?1,?2,?3,?4,?5)",
        params![id, project_id, query.to_string(), report.to_string(), now],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_impact_reports(db: &State<DbState>, project_id: &str) -> Result<Vec<Value>, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT report_json FROM impact_reports WHERE project_id = ?1 ORDER BY created_at DESC LIMIT 20",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![project_id], |row| row.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for row in rows {
        let json = row.map_err(|e| e.to_string())?;
        out.push(serde_json::from_str(&json).map_err(|e| e.to_string())?);
    }
    Ok(out)
}

fn chrono_now() -> String {
    // Avoid chrono crate for alpha: RFC3339-ish via system time
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

fn uuid_v4() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}")
}
