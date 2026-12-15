mod db;
mod engine;

use db::{AnalysisSummary, DbState, Project};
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
fn list_projects(db: tauri::State<DbState>) -> Result<Vec<Project>, String> {
    db::list_projects(&db)
}

#[tauri::command]
fn create_project(
    db: tauri::State<DbState>,
    name: String,
    root_path: String,
) -> Result<Project, String> {
    let id = Uuid::new_v4().to_string();
    db::upsert_project(&db, &id, &name, &root_path, "{}")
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
