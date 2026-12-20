mod ai_docs;
mod analyze;
mod chat;
mod chat_model;
mod db;
mod domain;
mod engine;

use db::{
    AnalysisSummary, AuthSession, BootstrapState, DbState, PendingRepo, Profile, Project, Workspace,
};
use domain::checkout::ensure_remote_checkout;
use domain::interconnect::{summarize_interconnect, InterconnectSummary};
use domain::paths::{normalize_project_root, resolve_project_root};
use domain::repo::{detect_repo_provider, parse_remote_repo, remote_project_record, RemoteRepo};
use engine::EnginePingResult;
use serde_json::Value;
use tauri::Manager;
use uuid::Uuid;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {name}! You've been greeted from Rust!")
}

#[tauri::command]
fn engine_ping(message: String) -> Result<EnginePingResult, String> {
    engine::ping(&message)
}

#[tauri::command]
fn get_profile(db: tauri::State<DbState>) -> Result<Option<Profile>, String> {
    db::get_profile(&db)
}

#[tauri::command]
fn update_profile(
    db: tauri::State<DbState>,
    display_name: String,
    email: Option<String>,
) -> Result<Profile, String> {
    db::upsert_profile(&db, &display_name, email.as_deref())
}

#[tauri::command]
fn get_workspace(db: tauri::State<DbState>) -> Result<Option<Workspace>, String> {
    db::get_workspace(&db)
}

#[tauri::command]
fn list_workspaces(db: tauri::State<DbState>) -> Result<Vec<Workspace>, String> {
    db::list_workspaces(&db)
}

#[tauri::command]
fn set_active_workspace(
    db: tauri::State<DbState>,
    workspace_id: String,
) -> Result<Workspace, String> {
    db::set_active_workspace(&db, &workspace_id)
}

#[tauri::command]
fn update_workspace(
    db: tauri::State<DbState>,
    workspace_id: String,
    name: String,
) -> Result<Workspace, String> {
    db::update_workspace_name(&db, &workspace_id, &name)
}

#[tauri::command]
fn create_workspace(
    db: tauri::State<DbState>,
    name: String,
    member_emails: Vec<String>,
    profile_name: Option<String>,
    profile_email: Option<String>,
) -> Result<Workspace, String> {
    let cleaned: Vec<String> = member_emails
        .into_iter()
        .map(|e| e.trim().to_string())
        .filter(|e| !e.is_empty())
        .collect();
    if cleaned.len() > 2 {
        return Err("você pode chamar no máximo 2 pessoas".into());
    }
    let id = Uuid::new_v4().to_string();
    let workspace = db::create_workspace(&db, &id, name.trim(), &cleaned)?;
    if let Some(pname) = profile_name {
        let trimmed = pname.trim();
        if !trimmed.is_empty() {
            let _ = db::upsert_profile(&db, trimmed, profile_email.as_deref())?;
        }
    }
    Ok(workspace)
}

#[tauri::command]
fn add_workspace_member(
    db: tauri::State<DbState>,
    workspace_id: String,
    email: String,
) -> Result<Workspace, String> {
    db::add_workspace_member(&db, &workspace_id, &email)
}

#[tauri::command]
fn remove_workspace_member(
    db: tauri::State<DbState>,
    workspace_id: String,
    email: String,
) -> Result<Workspace, String> {
    db::remove_workspace_member(&db, &workspace_id, &email)
}

#[tauri::command]
fn list_projects(db: tauri::State<DbState>) -> Result<Vec<Project>, String> {
    db::list_projects(&db)
}

#[tauri::command]
fn create_project(
    db: tauri::State<DbState>,
    name: String,
    root_path: String,
    workspace_id: Option<String>,
) -> Result<Project, String> {
    let id = Uuid::new_v4().to_string();
    if let Some((url, settings)) = remote_project_record(&root_path) {
        return db::upsert_project(&db, &id, workspace_id.as_deref(), &name, &url, &settings);
    }
    let normalized = normalize_project_root(&root_path)?;
    db::upsert_project(&db, &id, workspace_id.as_deref(), &name, &normalized, "{}")
}

#[tauri::command]
fn delete_project(db: tauri::State<DbState>, project_id: String) -> Result<(), String> {
    db::delete_project(&db, &project_id)
}

#[tauri::command]
fn update_project_settings(
    db: tauri::State<DbState>,
    project_id: String,
    settings_json: String,
) -> Result<(), String> {
    db::update_project_settings(&db, &project_id, &settings_json)
}

#[tauri::command]
fn analysis_root(
    db: &tauri::State<DbState>,
    project_id: &str,
    root_path: &str,
) -> Result<std::path::PathBuf, String> {
    if remote_project_record(root_path).is_some() {
        let base = db::checkout_base_for_project(db, project_id)?;
        return ensure_remote_checkout(&base, root_path);
    }
    resolve_project_root(root_path)
}

#[tauri::command]
fn analyze_project(
    db: tauri::State<DbState>,
    project_id: String,
    root_path: String,
    postgres_dsn: Option<String>,
    postgres_schema: Option<String>,
) -> Result<Value, String> {
    let resolved = analysis_root(&db, &project_id, &root_path)?;
    let result = engine::analyze_project(
        &resolved.to_string_lossy(),
        postgres_dsn.filter(|s| !s.trim().is_empty()),
        postgres_schema,
    )?;
    let _summary: AnalysisSummary = db::save_analysis(&db, &project_id, &result)?;
    Ok(result)
}

#[tauri::command]
fn get_latest_analysis(
    db: tauri::State<DbState>,
    project_id: String,
) -> Result<Option<Value>, String> {
    db::latest_result(&db, &project_id)
}

#[tauri::command]
fn run_impact(
    db: tauri::State<DbState>,
    project_id: String,
    root_path: String,
    target_qualified_name: String,
    change_kind: String,
) -> Result<Value, String> {
    let resolved = analysis_root(&db, &project_id, &root_path)?;
    let analysis = db::latest_result(&db, &project_id)?;
    let report = engine::impact_query(
        &resolved.to_string_lossy(),
        &target_qualified_name,
        &change_kind,
        analysis,
    )?;
    db::save_impact(&db, &project_id, &report)?;
    Ok(report)
}

#[tauri::command]
fn list_impact_reports(
    db: tauri::State<DbState>,
    project_id: String,
) -> Result<Vec<Value>, String> {
    db::list_impact_reports(&db, &project_id)
}

#[tauri::command]
fn detect_provider(url: String) -> Option<String> {
    detect_repo_provider(&url).map(|p| p.as_str().to_string())
}

#[tauri::command]
fn parse_remote_repo_cmd(url: String) -> Option<RemoteRepo> {
    parse_remote_repo(&url)
}

#[tauri::command]
fn get_auth_session(db: tauri::State<DbState>) -> Result<Option<AuthSession>, String> {
    db::get_auth_session(&db)
}

#[tauri::command]
fn create_local_auth_session(
    db: tauri::State<DbState>,
    provider: String,
) -> Result<AuthSession, String> {
    let provider = provider.trim().to_lowercase();
    let allowed = ["google", "github", "bitbucket", "atlassian", "gitlab"];
    if !allowed.contains(&provider.as_str()) {
        return Err("provedor de autenticação inválido".into());
    }
    let label = match provider.as_str() {
        "google" => "Google",
        "github" => "GitHub",
        "bitbucket" => "Bitbucket",
        "atlassian" => "Atlassian / Jira",
        "gitlab" => "GitLab",
        _ => "Stillk",
    };
    let host = if provider == "atlassian" {
        "atlassian"
    } else {
        provider.as_str()
    };
    let session = AuthSession {
        provider: provider.clone(),
        display_name: format!("Dev {label}"),
        email: Some(format!("dev@{host}.local")),
        avatar_url: None,
        signed_in_at: db::rfc3339_now(),
    };
    db::save_auth_session(&db, &session)?;
    Ok(session)
}

#[tauri::command]
fn save_auth_session(db: tauri::State<DbState>, session: AuthSession) -> Result<(), String> {
    if session.provider.trim().is_empty() || session.display_name.trim().is_empty() {
        return Err("sessão inválida".into());
    }
    db::save_auth_session(&db, &session)
}

#[tauri::command]
fn clear_auth_session(db: tauri::State<DbState>) -> Result<(), String> {
    db::clear_auth_session(&db)
}

#[tauri::command]
fn list_pending_repos(db: tauri::State<DbState>) -> Result<Vec<PendingRepo>, String> {
    db::list_pending_repos(&db)
}

#[tauri::command]
fn save_pending_repos(db: tauri::State<DbState>, repos: Vec<PendingRepo>) -> Result<(), String> {
    for repo in &repos {
        if parse_remote_repo(&repo.url).is_none() {
            return Err(format!("repositório inválido: {}", repo.url));
        }
    }
    db::save_pending_repos(&db, &repos)
}

#[tauri::command]
fn clear_pending_repos(db: tauri::State<DbState>) -> Result<(), String> {
    db::clear_pending_repos(&db)
}

#[tauri::command]
fn get_bootstrap_state(db: tauri::State<DbState>) -> Result<BootstrapState, String> {
    db::get_bootstrap_state(&db)
}

#[tauri::command]
fn summarize_interconnect_cmd(analysis: Option<Value>) -> Option<InterconnectSummary> {
    analysis.as_ref().and_then(summarize_interconnect)
}

#[tauri::command]
fn list_chat_messages(
    db: tauri::State<DbState>,
    workspace_id: String,
) -> Result<Vec<chat::ChatMessage>, String> {
    chat::list_messages(&db, &workspace_id)
}

#[tauri::command]
fn send_chat_message(
    db: tauri::State<DbState>,
    workspace_id: String,
    content: String,
    connection: Option<chat::ChatConnection>,
) -> Result<chat::ChatReply, String> {
    chat::send_message(&db, &workspace_id, &content, connection)
}

#[tauri::command]
fn get_ai_system_docs(
    db: tauri::State<DbState>,
    project_id: String,
) -> Result<Option<ai_docs::AiSystemDoc>, String> {
    ai_docs::get(&db, &project_id)
}

#[tauri::command]
fn generate_ai_system_docs(
    db: tauri::State<DbState>,
    project_id: String,
    connection: chat::ChatConnection,
) -> Result<ai_docs::AiSystemDoc, String> {
    ai_docs::generate(&db, &project_id, connection)
}

#[tauri::command]
fn summarize_project_interconnect(
    db: tauri::State<DbState>,
    project_id: String,
) -> Result<Option<InterconnectSummary>, String> {
    let analysis = db::latest_result(&db, &project_id)?;
    Ok(analysis.as_ref().and_then(summarize_interconnect))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            #[cfg(desktop)]
            {
                app.handle()
                    .plugin(tauri_plugin_updater::Builder::new().build())?;
                app.handle().plugin(tauri_plugin_process::init())?;
            }
            let conn = db::init_db(app.handle())?;
            app.manage(DbState(std::sync::Mutex::new(conn)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            engine_ping,
            get_profile,
            update_profile,
            get_workspace,
            list_workspaces,
            set_active_workspace,
            update_workspace,
            create_workspace,
            add_workspace_member,
            remove_workspace_member,
            list_projects,
            create_project,
            delete_project,
            update_project_settings,
            analyze_project,
            get_latest_analysis,
            run_impact,
            list_impact_reports,
            detect_provider,
            parse_remote_repo_cmd,
            get_auth_session,
            create_local_auth_session,
            save_auth_session,
            clear_auth_session,
            list_pending_repos,
            save_pending_repos,
            clear_pending_repos,
            get_bootstrap_state,
            summarize_interconnect_cmd,
            summarize_project_interconnect,
            list_chat_messages,
            send_chat_message,
            get_ai_system_docs,
            generate_ai_system_docs
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
