use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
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
    pub local_path: Option<String>,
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

pub fn user_data_root(home: &Path) -> PathBuf {
    home.join("Stillk Lens")
}

fn data_root(app: &AppHandle) -> Result<PathBuf, String> {
    let root = match app.path().home_dir() {
        Ok(home) => user_data_root(&home),
        Err(_) => app
            .path()
            .app_data_dir()
            .map_err(|e| format!("pasta do usuário: {e}"))?,
    };
    std::fs::create_dir_all(root.join("workspaces"))
        .map_err(|e| format!("criar pasta local: {e}"))?;
    Ok(root)
}

fn copy_if_present(from: &Path, to: &Path) {
    if from.is_file() && !to.exists() {
        let _ = std::fs::copy(from, to);
    }
}

fn import_legacy_database(app: &AppHandle, root: &Path) -> Result<(), String> {
    let dest = root.join("stillk_lens.sqlite3");
    if dest.exists() {
        return Ok(());
    }
    let Ok(app_dir) = app.path().app_data_dir() else {
        return Ok(());
    };
    let src = app_dir.join("stillk_lens.sqlite3");
    if !src.is_file() {
        return Ok(());
    }
    std::fs::copy(&src, &dest).map_err(|e| format!("copiar banco local: {e}"))?;
    copy_if_present(
        &PathBuf::from(format!("{}-wal", src.display())),
        &PathBuf::from(format!("{}-wal", dest.display())),
    );
    copy_if_present(
        &PathBuf::from(format!("{}-shm", src.display())),
        &PathBuf::from(format!("{}-shm", dest.display())),
    );
    Ok(())
}

pub fn init_db(app: &AppHandle) -> Result<Connection, String> {
    let root = data_root(app)?;
    import_legacy_database(app, &root)?;
    let conn = Connection::open(root.join("stillk_lens.sqlite3"))
        .map_err(|e| format!("open sqlite: {e}"))?;
    apply_schema(&conn)?;
    set_meta(&conn, "data_root", &root.to_string_lossy())?;
    ensure_workspace_folders(&conn, &root)?;
    Ok(conn)
}

pub(crate) fn apply_schema(conn: &Connection) -> Result<(), String> {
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
          workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
          name TEXT NOT NULL,
          root_path TEXT NOT NULL,
          created_at TEXT NOT NULL,
          last_analyzed_at TEXT,
          settings_json TEXT NOT NULL DEFAULT '{}',
          UNIQUE(workspace_id, root_path)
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
          workspace_id TEXT NOT NULL DEFAULT '',
          id TEXT NOT NULL,
          provider TEXT NOT NULL,
          url TEXT NOT NULL,
          owner TEXT NOT NULL,
          name TEXT NOT NULL,
          title TEXT,
          sort_order INTEGER NOT NULL DEFAULT 0,
          PRIMARY KEY (workspace_id, id)
        );
        CREATE TABLE IF NOT EXISTS chat_messages (
          id TEXT PRIMARY KEY,
          workspace_id TEXT NOT NULL,
          role TEXT NOT NULL,
          content TEXT NOT NULL,
          created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_chat_workspace
          ON chat_messages(workspace_id, created_at);
        CREATE TABLE IF NOT EXISTS app_meta (
          key TEXT PRIMARY KEY,
          value TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_entities_run_kind ON entities(run_id, kind);
        CREATE INDEX IF NOT EXISTS idx_entities_qname ON entities(qualified_name);
        CREATE INDEX IF NOT EXISTS idx_documents_title ON documents(title);
        CREATE TABLE IF NOT EXISTS ai_system_docs (
          project_id TEXT PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
          doc_json TEXT NOT NULL,
          created_at TEXT NOT NULL,
          updated_at TEXT NOT NULL
        );
        "#,
    )
    .map_err(|e| format!("migrate sqlite: {e}"))?;
    // Lightweight migration for older alpha DBs
    let _ = conn.execute("ALTER TABLE projects ADD COLUMN workspace_id TEXT", []);
    let _ = conn.execute("ALTER TABLE workspaces ADD COLUMN local_path TEXT", []);
    let _ = conn.execute("ALTER TABLE pending_repos ADD COLUMN title TEXT", []);
    let _ = conn.execute(
        "CREATE TABLE IF NOT EXISTS app_meta (
          key TEXT PRIMARY KEY,
          value TEXT NOT NULL
        )",
        [],
    );
    let _ = conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS ai_system_docs (
          project_id TEXT PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
          doc_json TEXT NOT NULL,
          created_at TEXT NOT NULL,
          updated_at TEXT NOT NULL
        );",
    );
    migrate_workspace_scope(conn)?;
    Ok(())
}

/// Older databases kept one project per path and one remote list for the whole
/// app. Rebuild those tables so a project and its remotes belong to one workspace.
fn migrate_workspace_scope(conn: &Connection) -> Result<(), String> {
    let projects_sql = table_sql(conn, "projects")?;
    let projects_compact = projects_sql.replace(' ', "");
    if !projects_compact.contains("UNIQUE(workspace_id,root_path)") {
        conn.execute_batch("PRAGMA foreign_keys = OFF")
            .map_err(|e| format!("migrate projects: {e}"))?;
        conn.execute(
            "UPDATE projects SET workspace_id = (
                SELECT id FROM workspaces ORDER BY created_at ASC LIMIT 1
             )
             WHERE workspace_id IS NULL
               AND EXISTS (SELECT 1 FROM workspaces)",
            [],
        )
        .map_err(|e| format!("migrate projects: {e}"))?;
        conn.execute_batch(
            r#"
            CREATE TABLE projects_scoped (
              id TEXT PRIMARY KEY,
              workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
              name TEXT NOT NULL,
              root_path TEXT NOT NULL,
              created_at TEXT NOT NULL,
              last_analyzed_at TEXT,
              settings_json TEXT NOT NULL DEFAULT '{}',
              UNIQUE(workspace_id, root_path)
            );
            INSERT INTO projects_scoped (
              id, workspace_id, name, root_path, created_at, last_analyzed_at, settings_json
            )
            SELECT id, workspace_id, name, root_path, created_at, last_analyzed_at, settings_json
            FROM projects
            WHERE workspace_id IS NOT NULL;
            DROP TABLE projects;
            ALTER TABLE projects_scoped RENAME TO projects;
            PRAGMA foreign_keys = ON;
            "#,
        )
        .map_err(|e| format!("migrate projects: {e}"))?;
    }

    let pending_sql = table_sql(conn, "pending_repos")?;
    if !pending_sql.contains("workspace_id") {
        conn.execute_batch("PRAGMA foreign_keys = OFF")
            .map_err(|e| format!("migrate remotes: {e}"))?;
        conn.execute_batch(
            r#"
            CREATE TABLE pending_repos_scoped (
              workspace_id TEXT NOT NULL DEFAULT '',
              id TEXT NOT NULL,
              provider TEXT NOT NULL,
              url TEXT NOT NULL,
              owner TEXT NOT NULL,
              name TEXT NOT NULL,
              title TEXT,
              sort_order INTEGER NOT NULL DEFAULT 0,
              PRIMARY KEY (workspace_id, id)
            );
            INSERT INTO pending_repos_scoped (
              workspace_id, id, provider, url, owner, name, title, sort_order
            )
            SELECT
              COALESCE(
                (
                  SELECT w.id FROM workspaces w
                  WHERE w.id = (SELECT value FROM app_meta WHERE key = 'active_workspace_id')
                ),
                (SELECT id FROM workspaces ORDER BY created_at ASC LIMIT 1),
                ''
              ),
              id, provider, url, owner, name, title, sort_order
            FROM pending_repos;
            DROP TABLE pending_repos;
            ALTER TABLE pending_repos_scoped RENAME TO pending_repos;
            PRAGMA foreign_keys = ON;
            "#,
        )
        .map_err(|e| format!("migrate remotes: {e}"))?;
    }
    Ok(())
}

fn table_sql(conn: &Connection, name: &str) -> Result<String, String> {
    match conn.query_row(
        "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1",
        params![name],
        |row| row.get::<_, String>(0),
    ) {
        Ok(sql) => Ok(sql),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(String::new()),
        Err(e) => Err(e.to_string()),
    }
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
    local_path: Option<String>,
) -> Result<Workspace, String> {
    let members = workspace_members_for(conn, id)?;
    Ok(Workspace {
        id: id.to_string(),
        name,
        created_at,
        local_path: local_path.filter(|path| !path.trim().is_empty()),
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
        "SELECT id, name, created_at, local_path FROM workspaces WHERE id = ?1",
        params![workspace_id],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
            ))
        },
    ) {
        Ok((id, name, created_at, local_path)) => Ok(Some(read_workspace_row(
            &conn, &id, name, created_at, local_path,
        )?)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

pub fn list_workspaces(db: &State<DbState>) -> Result<Vec<Workspace>, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, name, created_at, local_path FROM workspaces ORDER BY created_at ASC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    let mut workspaces = Vec::new();
    for row in rows {
        let (id, name, created_at, local_path) = row.map_err(|e| e.to_string())?;
        workspaces.push(read_workspace_row(
            &conn, &id, name, created_at, local_path,
        )?);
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

pub fn workspace_folder_name(name: &str, id: &str) -> String {
    let mut slug = String::new();
    for ch in name.chars() {
        if slug.len() >= 40 {
            break;
        }
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if (ch == '-' || ch == '_' || ch.is_whitespace()) && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_matches('-');
    let short: String = id
        .chars()
        .filter(|ch| ch.is_ascii_hexdigit())
        .take(8)
        .collect();
    let short = if short.is_empty() {
        "workspace".to_string()
    } else {
        short
    };
    if slug.is_empty() {
        format!("workspace-{short}")
    } else {
        format!("{slug}-{short}")
    }
}

fn write_workspace_marker(dir: &Path, id: &str, name: &str) -> Result<(), String> {
    let file = dir.join("stillk-workspace.json");
    if file.exists() {
        return Ok(());
    }
    let body = serde_json::to_string_pretty(&serde_json::json!({
        "id": id,
        "name": name,
    }))
    .map_err(|e| e.to_string())?;
    std::fs::write(file, body).map_err(|e| format!("gravar workspace: {e}"))
}

fn ensure_workspace_folders(conn: &Connection, root: &Path) -> Result<(), String> {
    let mut stmt = conn
        .prepare("SELECT id, name, local_path FROM workspaces")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    drop(stmt);
    for (id, name, path) in rows {
        let folder = match path
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            Some(existing) => PathBuf::from(existing),
            None => {
                let folder = root
                    .join("workspaces")
                    .join(workspace_folder_name(&name, &id));
                conn.execute(
                    "UPDATE workspaces SET local_path = ?1 WHERE id = ?2",
                    params![folder.to_string_lossy().to_string(), id],
                )
                .map_err(|e| e.to_string())?;
                folder
            }
        };
        std::fs::create_dir_all(&folder).map_err(|e| format!("criar pasta do workspace: {e}"))?;
        write_workspace_marker(&folder, &id, &name)?;
    }
    Ok(())
}

pub fn checkout_dir(local_path: Option<&str>, data_root: &Path) -> PathBuf {
    match local_path.map(str::trim).filter(|value| !value.is_empty()) {
        Some(path) => PathBuf::from(path).join("checkouts"),
        None => data_root.join("checkouts"),
    }
}

pub fn checkout_base_for_project(db: &State<DbState>, project_id: &str) -> Result<PathBuf, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let workspace_id: Option<String> = match conn.query_row(
        "SELECT workspace_id FROM projects WHERE id = ?1",
        params![project_id],
        |row| row.get(0),
    ) {
        Ok(id) => id,
        Err(rusqlite::Error::QueryReturnedNoRows) => None,
        Err(e) => return Err(e.to_string()),
    };
    let local_path = workspace_id.as_deref().and_then(|id| {
        conn.query_row(
            "SELECT local_path FROM workspaces WHERE id = ?1",
            params![id],
            |row| row.get::<_, Option<String>>(0),
        )
        .ok()
        .flatten()
    });
    let root = get_meta(&conn, "data_root")?.unwrap_or_else(|| ".".to_string());
    let base = checkout_dir(local_path.as_deref(), Path::new(&root));
    std::fs::create_dir_all(&base).map_err(|e| format!("criar pasta de checkout: {e}"))?;
    Ok(base)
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
        conn.execute(
            "UPDATE pending_repos SET workspace_id = ?1 WHERE workspace_id = ''",
            params![id],
        )
        .map_err(|e| e.to_string())?;
        if let Some(root) = get_meta(&conn, "data_root")? {
            let folder = Path::new(&root)
                .join("workspaces")
                .join(workspace_folder_name(trimmed_name, id));
            std::fs::create_dir_all(&folder)
                .map_err(|e| format!("criar pasta do workspace: {e}"))?;
            write_workspace_marker(&folder, id, trimmed_name)?;
            conn.execute(
                "UPDATE workspaces SET local_path = ?1 WHERE id = ?2",
                params![folder.to_string_lossy().to_string(), id],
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
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    list_projects_in(&conn, &workspace.id)
}

fn list_projects_in(conn: &Connection, workspace_id: &str) -> Result<Vec<Project>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, workspace_id, name, root_path, created_at, last_analyzed_at, settings_json
             FROM projects
             WHERE workspace_id = ?1
             ORDER BY created_at DESC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![workspace_id], |row| {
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
    let Some(workspace_id) = workspace_id.map(str::trim).filter(|id| !id.is_empty()) else {
        return Err("projeto precisa de um workspace".into());
    };
    upsert_project_in(&conn, id, workspace_id, name, root_path, settings_json)
}

fn upsert_project_in(
    conn: &Connection,
    id: &str,
    workspace_id: &str,
    name: &str,
    root_path: &str,
    settings_json: &str,
) -> Result<Project, String> {
    let now = chrono_now();
    conn.execute(
        "INSERT INTO projects (id, workspace_id, name, root_path, created_at, settings_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(workspace_id, root_path) DO UPDATE SET
           name=excluded.name,
           settings_json=excluded.settings_json",
        params![id, workspace_id, name, root_path, now, settings_json],
    )
    .map_err(|e| e.to_string())?;

    conn.query_row(
        "SELECT id, workspace_id, name, root_path, created_at, last_analyzed_at, settings_json
         FROM projects WHERE workspace_id = ?1 AND root_path = ?2",
        params![workspace_id, root_path],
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

fn pending_repo_bucket(conn: &Connection) -> Result<String, String> {
    let active = get_meta(conn, ACTIVE_WORKSPACE_KEY)?;
    if let Some(id) = active {
        let exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM workspaces WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        if exists > 0 {
            return Ok(id);
        }
    }
    match first_workspace_id(conn)? {
        Some(id) => Ok(id),
        None => Ok(String::new()),
    }
}

pub fn list_pending_repos(db: &State<DbState>) -> Result<Vec<PendingRepo>, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    let bucket = pending_repo_bucket(&conn)?;
    list_pending_repos_in(&conn, &bucket)
}

fn list_pending_repos_in(
    conn: &Connection,
    workspace_id: &str,
) -> Result<Vec<PendingRepo>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, provider, url, owner, name, title FROM pending_repos
             WHERE workspace_id = ?1
             ORDER BY sort_order ASC, name ASC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![workspace_id], |row| {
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
    let bucket = pending_repo_bucket(&conn)?;
    save_pending_repos_in(&conn, &bucket, repos)
}

fn save_pending_repos_in(
    conn: &Connection,
    workspace_id: &str,
    repos: &[PendingRepo],
) -> Result<(), String> {
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "DELETE FROM pending_repos WHERE workspace_id = ?1",
        params![workspace_id],
    )
    .map_err(|e| e.to_string())?;
    for (index, repo) in repos.iter().enumerate() {
        tx.execute(
            "INSERT INTO pending_repos (workspace_id, id, provider, url, owner, name, title, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                workspace_id,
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
    let bucket = pending_repo_bucket(&conn)?;
    conn.execute(
        "DELETE FROM pending_repos WHERE workspace_id = ?1",
        params![bucket],
    )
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

#[cfg(test)]
mod tests {
    use super::*;

    fn memory_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        apply_schema(&conn).unwrap();
        conn
    }

    fn insert_workspace(conn: &Connection, id: &str, name: &str) {
        conn.execute(
            "INSERT INTO workspaces (id, name, created_at) VALUES (?1, ?2, ?3)",
            params![id, name, id],
        )
        .unwrap();
    }

    #[test]
    fn same_path_is_a_different_project_in_each_workspace() {
        let conn = memory_db();
        insert_workspace(&conn, "ws-a", "A");
        insert_workspace(&conn, "ws-b", "B");
        let left = upsert_project_in(&conn, "p1", "ws-a", "Preço", "/repo", "{}").unwrap();
        let right = upsert_project_in(&conn, "p2", "ws-b", "Preço", "/repo", "{}").unwrap();
        assert_ne!(left.id, right.id);
        let in_a = list_projects_in(&conn, "ws-a").unwrap();
        let in_b = list_projects_in(&conn, "ws-b").unwrap();
        assert_eq!(in_a.len(), 1);
        assert_eq!(in_a[0].id, "p1");
        assert_eq!(in_b.len(), 1);
        assert_eq!(in_b[0].id, "p2");
    }

    #[test]
    fn remotes_do_not_follow_a_workspace_switch() {
        let conn = memory_db();
        let repo = PendingRepo {
            id: "github:acme/app".into(),
            provider: "github".into(),
            url: "https://github.com/acme/app".into(),
            owner: "acme".into(),
            name: "app".into(),
            title: None,
        };
        save_pending_repos_in(&conn, "ws-a", &[repo]).unwrap();
        assert_eq!(list_pending_repos_in(&conn, "ws-a").unwrap().len(), 1);
        assert!(list_pending_repos_in(&conn, "ws-b").unwrap().is_empty());
    }

    #[test]
    fn legacy_rows_attach_to_one_workspace_only() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            r#"
            CREATE TABLE workspaces (
              id TEXT PRIMARY KEY,
              name TEXT NOT NULL,
              created_at TEXT NOT NULL
            );
            CREATE TABLE projects (
              id TEXT PRIMARY KEY,
              name TEXT NOT NULL,
              root_path TEXT NOT NULL UNIQUE,
              created_at TEXT NOT NULL,
              last_analyzed_at TEXT,
              settings_json TEXT NOT NULL DEFAULT '{}'
            );
            CREATE TABLE pending_repos (
              id TEXT PRIMARY KEY,
              provider TEXT NOT NULL,
              url TEXT NOT NULL,
              owner TEXT NOT NULL,
              name TEXT NOT NULL,
              sort_order INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE app_meta (
              key TEXT PRIMARY KEY,
              value TEXT NOT NULL
            );
            INSERT INTO workspaces (id, name, created_at) VALUES ('ws-a', 'A', '1'), ('ws-b', 'B', '2');
            INSERT INTO projects (id, name, root_path, created_at, settings_json)
              VALUES ('legacy', 'Legado', '/old', '1', '{}');
            INSERT INTO pending_repos (id, provider, url, owner, name, sort_order)
              VALUES ('github:acme/app', 'github', 'https://github.com/acme/app', 'acme', 'app', 0);
            INSERT INTO app_meta (key, value) VALUES ('active_workspace_id', 'ws-a');
            "#,
        )
        .unwrap();
        apply_schema(&conn).unwrap();
        let in_a = list_projects_in(&conn, "ws-a").unwrap();
        let in_b = list_projects_in(&conn, "ws-b").unwrap();
        assert_eq!(in_a.len(), 1);
        assert_eq!(in_a[0].id, "legacy");
        assert!(in_b.is_empty());
        assert_eq!(list_pending_repos_in(&conn, "ws-a").unwrap().len(), 1);
        assert!(list_pending_repos_in(&conn, "ws-b").unwrap().is_empty());
    }

    #[test]
    fn workspace_gets_a_folder_on_the_user_machine() {
        let root = std::env::temp_dir().join(format!("stillk-home-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("workspaces")).unwrap();
        let conn = Connection::open(root.join("stillk_lens.sqlite3")).unwrap();
        apply_schema(&conn).unwrap();
        set_meta(&conn, "data_root", &root.to_string_lossy()).unwrap();
        insert_workspace(&conn, "abc12345", "Core Platform");
        ensure_workspace_folders(&conn, &root).unwrap();
        let path: String = conn
            .query_row(
                "SELECT local_path FROM workspaces WHERE id = 'abc12345'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let folder = PathBuf::from(&path);
        assert!(folder.starts_with(root.join("workspaces")));
        assert!(folder.join("stillk-workspace.json").is_file());
        let checkout = checkout_dir(Some(&path), &root);
        assert_eq!(checkout, folder.join("checkouts"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
