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

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AuthSession {
    pub provider: String,
    pub display_name: String,
    pub email: Option<String>,
    pub avatar_url: Option<String>,
    pub signed_in_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PendingRepo {
    pub id: String,
    pub provider: String,
    pub url: String,
    pub owner: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapState {
    pub auth: Option<AuthSession>,
    pub pending_repos: Vec<PendingRepo>,
    pub profile: Option<Profile>,
    pub workspace: Option<Workspace>,
    pub workspaces: Vec<Workspace>,
    pub projects: Vec<Project>,
    pub onboarding: String,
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
        CREATE TABLE IF NOT EXISTS auth_session (
          id INTEGER PRIMARY KEY CHECK (id = 1),
          provider TEXT NOT NULL,
          display_name TEXT NOT NULL,
          email TEXT,
          avatar_url TEXT,
          signed_in_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS pending_repos (
          id TEXT PRIMARY KEY,
          provider TEXT NOT NULL,
          url TEXT NOT NULL,
          owner TEXT NOT NULL,
          name TEXT NOT NULL,
          title TEXT,
          sort_order INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS app_meta (
          key TEXT PRIMARY KEY,
          value TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_entities_run_kind ON entities(run_id, kind);
        CREATE INDEX IF NOT EXISTS idx_entities_qname ON entities(qualified_name);
        CREATE INDEX IF NOT EXISTS idx_documents_title ON documents(title);
        "#,
    )
    .map_err(|e| format!("migrate sqlite: {e}"))?;
    // Lightweight migration for older alpha DBs
    let _ = conn.execute("ALTER TABLE projects ADD COLUMN workspace_id TEXT", []);
    let _ = conn.execute("ALTER TABLE pending_repos ADD COLUMN title TEXT", []);
    let _ = conn.execute(
        "CREATE TABLE IF NOT EXISTS app_meta (
          key TEXT PRIMARY KEY,
          value TEXT NOT NULL
        )",
        [],
    );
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
    get_workspace_by_id(db, workspace_id)?.ok_or_else(|| "workspace não encontrado".into())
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
    get_workspace_by_id(db, workspace_id)?.ok_or_else(|| "workspace não encontrado".into())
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
    get_workspace_by_id(db, workspace_id)?.ok_or_else(|| "workspace não encontrado".into())
}

const ACTIVE_WORKSPACE_KEY: &str = "active_workspace_id";

fn workspace_members_for(
    conn: &Connection,
    workspace_id: &str,
) -> Result<Vec<WorkspaceMember>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT email, role FROM workspace_members
             WHERE workspace_id = ?1 ORDER BY email ASC",
        )
        .map_err(|e| e.to_string())?;
    let members = stmt
        .query_map(params![workspace_id], |row| {
            Ok(WorkspaceMember {
                email: row.get(0)?,
                role: row.get(1)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(members)
}

fn read_workspace_row(
    conn: &Connection,
    id: &str,
    name: String,
    created_at: String,
) -> Result<Workspace, String> {
    let members = workspace_members_for(conn, id)?;
    Ok(Workspace {
        id: id.to_string(),
        name,
        created_at,
        members,
    })
}

fn first_workspace_id(conn: &Connection) -> Result<Option<String>, String> {
    match conn.query_row(
        "SELECT id FROM workspaces ORDER BY created_at ASC LIMIT 1",
        [],
        |row| row.get::<_, String>(0),
    ) {
        Ok(id) => Ok(Some(id)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn get_meta(conn: &Connection, key: &str) -> Result<Option<String>, String> {
    match conn.query_row(
        "SELECT value FROM app_meta WHERE key = ?1",
        params![key],
        |row| row.get::<_, String>(0),
    ) {
        Ok(value) => Ok(Some(value)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn set_meta(conn: &Connection, key: &str, value: &str) -> Result<(), String> {
    conn.execute(
        "INSERT INTO app_meta (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn get_workspace_by_id(
    db: &State<DbState>,
    workspace_id: &str,
) -> Result<Option<Workspace>, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    match conn.query_row(
        "SELECT id, name, created_at FROM workspaces WHERE id = ?1",
        params![workspace_id],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        },
    ) {
        Ok((id, name, created_at)) => Ok(Some(read_workspace_row(&conn, &id, name, created_at)?)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

pub fn list_workspaces(db: &State<DbState>) -> Result<Vec<Workspace>, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, name, created_at FROM workspaces ORDER BY created_at ASC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    let mut workspaces = Vec::new();
    for row in rows {
        let (id, name, created_at) = row.map_err(|e| e.to_string())?;
        workspaces.push(read_workspace_row(&conn, &id, name, created_at)?);
    }
    Ok(workspaces)
}

pub fn get_workspace(db: &State<DbState>) -> Result<Option<Workspace>, String> {
    let active_id = {
        let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
        let stored = get_meta(&conn, ACTIVE_WORKSPACE_KEY)?;
        match stored {
            Some(id) => {
                let exists: i64 = conn
                    .query_row(
                        "SELECT COUNT(*) FROM workspaces WHERE id = ?1",
                        params![id],
                        |row| row.get(0),
                    )
                    .map_err(|e| e.to_string())?;
                if exists > 0 {
                    Some(id)
                } else {
                    first_workspace_id(&conn)?
                }
            }
            None => first_workspace_id(&conn)?,
        }
    };
    match active_id {
        Some(id) => get_workspace_by_id(db, &id),
        None => Ok(None),
    }
}

pub fn set_active_workspace(db: &State<DbState>, workspace_id: &str) -> Result<Workspace, String> {
    {
        let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
        let exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM workspaces WHERE id = ?1",
                params![workspace_id],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        if exists == 0 {
            return Err("workspace não encontrado".into());
        }
        set_meta(&conn, ACTIVE_WORKSPACE_KEY, workspace_id)?;
    }
    get_workspace_by_id(db, workspace_id)?.ok_or_else(|| "workspace não encontrado".into())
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
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Err("nome do workspace é obrigatório".into());
    }
    let now = chrono_now();
    {
        let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
        conn.execute(
            "INSERT INTO workspaces (id, name, created_at) VALUES (?1, ?2, ?3)",
            params![id, trimmed_name, now],
        )
        .map_err(|e| e.to_string())?;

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
        }
        set_meta(&conn, ACTIVE_WORKSPACE_KEY, id)?;
    }
    get_workspace_by_id(db, id)?.ok_or_else(|| "workspace não encontrado".into())
}

pub fn list_projects(db: &State<DbState>) -> Result<Vec<Project>, String> {
    let active = get_workspace(db)?;
    let Some(workspace) = active else {
        return Ok(Vec::new());
    };
    let first_id = {
        let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
        first_workspace_id(&conn)?
    };
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let include_orphans = first_id.as_deref() == Some(workspace.id.as_str());
    let mut stmt = if include_orphans {
        conn.prepare(
            "SELECT id, workspace_id, name, root_path, created_at, last_analyzed_at, settings_json
             FROM projects
             WHERE workspace_id = ?1 OR workspace_id IS NULL
             ORDER BY created_at DESC",
        )
        .map_err(|e| e.to_string())?
    } else {
        conn.prepare(
            "SELECT id, workspace_id, name, root_path, created_at, last_analyzed_at, settings_json
             FROM projects
             WHERE workspace_id = ?1
             ORDER BY created_at DESC",
        )
        .map_err(|e| e.to_string())?
    };
    let rows = stmt
        .query_map(params![workspace.id], |row| {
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

pub fn get_auth_session(db: &State<DbState>) -> Result<Option<AuthSession>, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    match conn.query_row(
        "SELECT provider, display_name, email, avatar_url, signed_in_at
         FROM auth_session WHERE id = 1",
        [],
        |row| {
            Ok(AuthSession {
                provider: row.get(0)?,
                display_name: row.get(1)?,
                email: row.get(2)?,
                avatar_url: row.get(3)?,
                signed_in_at: row.get(4)?,
            })
        },
    ) {
        Ok(session) => Ok(Some(session)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

pub fn save_auth_session(db: &State<DbState>, session: &AuthSession) -> Result<(), String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    conn.execute(
        "INSERT INTO auth_session (id, provider, display_name, email, avatar_url, signed_in_at)
         VALUES (1, ?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET
           provider = excluded.provider,
           display_name = excluded.display_name,
           email = excluded.email,
           avatar_url = excluded.avatar_url,
           signed_in_at = excluded.signed_in_at",
        params![
            session.provider,
            session.display_name,
            session.email,
            session.avatar_url,
            session.signed_in_at
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn clear_auth_session(db: &State<DbState>) -> Result<(), String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    conn.execute("DELETE FROM auth_session", [])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_pending_repos(db: &State<DbState>) -> Result<Vec<PendingRepo>, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, provider, url, owner, name, title FROM pending_repos
             ORDER BY sort_order ASC, name ASC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(PendingRepo {
                id: row.get(0)?,
                provider: row.get(1)?,
                url: row.get(2)?,
                owner: row.get(3)?,
                name: row.get(4)?,
                title: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

pub fn save_pending_repos(db: &State<DbState>, repos: &[PendingRepo]) -> Result<(), String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM pending_repos", [])
        .map_err(|e| e.to_string())?;
    for (index, repo) in repos.iter().enumerate() {
        tx.execute(
            "INSERT INTO pending_repos (id, provider, url, owner, name, title, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                repo.id,
                repo.provider,
                repo.url,
                repo.owner,
                repo.name,
                repo.title,
                index as i64
            ],
        )
        .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn clear_pending_repos(db: &State<DbState>) -> Result<(), String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    conn.execute("DELETE FROM pending_repos", [])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn get_bootstrap_state(db: &State<DbState>) -> Result<BootstrapState, String> {
    let auth = get_auth_session(db)?;
    let pending_repos = list_pending_repos(db)?;
    let profile = get_profile(db)?;
    let workspaces = list_workspaces(db)?;
    let workspace = get_workspace(db)?;
    let projects = if workspace.is_some() {
        list_projects(db)?
    } else {
        Vec::new()
    };
    let onboarding = if workspace.is_some() {
        "ready".to_string()
    } else if auth.is_some() {
        if pending_repos.is_empty() {
            "repo".to_string()
        } else {
            "workspace".to_string()
        }
    } else {
        "welcome".to_string()
    };
    Ok(BootstrapState {
        auth,
        pending_repos,
        profile,
        workspace,
        workspaces,
        projects,
        onboarding,
    })
}

pub fn rfc3339_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Epoch seconds are fine for local-first alpha timestamps.
    format!("{secs}")
}

fn chrono_now() -> String {
    rfc3339_now()
}

fn uuid_v4() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}")
}
