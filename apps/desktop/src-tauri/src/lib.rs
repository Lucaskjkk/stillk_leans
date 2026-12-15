mod db;
mod engine;

use db::{AnalysisSummary, DbState, Profile, Project, Workspace};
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
    db::upsert_project(&db, &id, workspace_id.as_deref(), &name, &root_path, "{}")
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
fn analyze_project(
    db: tauri::State<DbState>,
    project_id: String,
    root_path: String,
    postgres_dsn: Option<String>,
    postgres_schema: Option<String>,
) -> Result<Value, String> {
    let result = engine::analyze_project(
        &root_path,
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
    let analysis = db::latest_result(&db, &project_id)?;
    let report = engine::impact_query(&root_path, &target_qualified_name, &change_kind, analysis)?;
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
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
            list_impact_reports
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
