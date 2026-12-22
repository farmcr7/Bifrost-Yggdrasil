mod catalogue;
mod installer;
mod plugins;
mod system_discovery;
mod system_analysis;
mod package_managers;
mod installation_engine;
mod installation_jobs;
mod installed_software;
mod state;
mod workspace_state;

use tauri::Manager;


fn installation_jobs_store(app: &tauri::AppHandle) -> Result<installation_jobs::JobStore, String> {
    let directory = app.path().app_data_dir().map_err(|error| error.to_string())?;
    Ok(installation_jobs::JobStore::new(directory.join("installation-jobs.json")))
}

#[tauri::command]
fn list_installation_jobs(
    app: tauri::AppHandle,
) -> Result<Vec<installation_jobs::InstallationJobSummary>, String> {
    let mut jobs = installation_jobs_store(&app)?.list()?;
    jobs.sort_by(|left, right| {
        right.created_at_unix_ms.cmp(&left.created_at_unix_ms)
            .then_with(|| right.id.cmp(&left.id))
    });
    Ok(jobs.iter()
        .map(installation_jobs::InstallationJobSummary::from)
        .collect())
}

#[tauri::command]
async fn create_installation_job(
    app: tauri::AppHandle,
    selected_ids: Vec<String>,
    target_platform: String,
    target_architecture: String,
    expected_preview: installation_engine::InstallationPreview,
) -> Result<installation_jobs::InstallationJob, String> {
    let preview = installation_engine::preview_installation(
        app.clone(),
        selected_ids.clone(),
        target_platform.clone(),
        target_architecture.clone(),
    ).await?;
    if serde_json::to_vec(&expected_preview).map_err(|error| error.to_string())?
        != serde_json::to_vec(&preview).map_err(|error| error.to_string())?
    {
        return Err("The host preview changed since it was displayed. Generate and review a fresh preview before saving.".into());
    }
    let snapshot = serde_json::to_string(&preview).map_err(|error| error.to_string())?;
    let store = installation_jobs_store(&app)?;
    let job = store.create_draft(
        &target_platform,
        &target_architecture,
        &selected_ids,
        &snapshot,
    )?;
    if !preview.blocked_packages.is_empty() {
        return store.transition(
            &job.id,
            installation_jobs::JobStatus::Blocked,
            None,
            "Saved preview contains blocked packages; resolve the blockers and create a new plan.",
        );
    }
    Ok(job)
}

fn workspace_state_file(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    let directory = app.path().app_data_dir().map_err(|error| error.to_string())?;
    Ok(directory.join("workspace-state.json"))
}

fn preferences_file(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    let directory = app.path().app_data_dir().map_err(|error| error.to_string())?;
    Ok(directory.join("preferences.json"))
}

#[tauri::command]
fn load_user_preferences(app: tauri::AppHandle) -> Result<workspace_state::UserPreferences, String> {
    workspace_state::load_preferences(&preferences_file(&app)?)
}

#[tauri::command]
fn save_user_preferences(
    app: tauri::AppHandle,
    preferences: workspace_state::UserPreferences,
) -> Result<(), String> {
    workspace_state::save_preferences(&preferences_file(&app)?, &preferences)
}

#[tauri::command]
fn load_selected_packages(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    workspace_state::load_selected_packages(&workspace_state_file(&app)?)
}

#[tauri::command]
fn save_selected_packages(app: tauri::AppHandle, selected_ids: Vec<String>) -> Result<(), String> {
    workspace_state::save_selected_packages(&workspace_state_file(&app)?, &selected_ids)
}

#[tauri::command]
fn create_workspace_backup(app: tauri::AppHandle, selected_ids: Vec<String>) -> Result<workspace_state::WorkspaceBackupSummary, String> {
    let directory = app.path().app_data_dir().map_err(|error| error.to_string())?;
    workspace_state::create_backup(&directory, &selected_ids)
}

#[tauri::command]
fn list_workspace_backups(app: tauri::AppHandle) -> Result<Vec<workspace_state::WorkspaceBackupSummary>, String> {
    let directory = app.path().app_data_dir().map_err(|error| error.to_string())?;
    workspace_state::list_backups(&directory)
}

#[tauri::command]
fn restore_workspace_backup(app: tauri::AppHandle, id: String) -> Result<Vec<String>, String> {
    let directory = app.path().app_data_dir().map_err(|error| error.to_string())?;
    let selected = workspace_state::restore_backup(&directory, &id)?;
    Ok(selected)
}

fn state_file(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    let directory = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(directory.join("plugin-state.json"))
}

#[tauri::command]
fn set_plugin_enabled(app: tauri::AppHandle, id: String, enabled: bool) -> Result<(), String> {
    state::set_enabled(&state_file(&app)?, &id, enabled)
}

#[tauri::command]
fn list_plugins(app: tauri::AppHandle) -> Result<plugins::PluginList, String> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("plugins");
    plugins::seed_builtin_example_plugin(&directory)?;
    let disabled = state::load(&state_file(&app)?)?;
    plugins::discover_plugins(&directory, env!("CARGO_PKG_VERSION"), &disabled)
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}



#[tauri::command]
fn resolve_package_plan(
    app: tauri::AppHandle,
    selected_ids: Vec<String>,
    target_platform: String,
    target_architecture: String,
) -> Result<catalogue::PackagePlan, String> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?
        .join("plugins");
    plugins::seed_builtin_example_plugin(&directory)?;
    let disabled = state::load(&state_file(&app)?)?;
    let discovered = plugins::discover_plugins(
        &directory,
        env!("CARGO_PKG_VERSION"),
        &disabled,
    )?;
    catalogue::resolve_package_plan(
        &discovered.catalogue,
        &selected_ids,
        &target_platform,
        &target_architecture,
    )
}

#[tauri::command]
async fn manage_app(app: tauri::AppHandle, id: String, action: String) -> Result<String, String> {
    let list = list_plugins(app)?;
    let package_id = list.catalogue.iter().find_map(|entry| entry.winget_id(&id))
        .ok_or("This app has no WinGet source in the catalogue.")?.to_string();
    tauri::async_runtime::spawn_blocking(move || installer::winget_run(&action, &package_id))
        .await.map_err(|error| error.to_string())?
}

#[tauri::command]
async fn installed_app_ids() -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(installer::winget_installed)
        .await.map_err(|error| error.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            list_plugins,
            set_plugin_enabled,
            system_discovery::discover_system,
            system_analysis::analyze_system,
            package_managers::detect_package_managers,
            resolve_package_plan,
            manage_app,
            installed_app_ids,
            installation_engine::preview_installation,
            list_installation_jobs,
            create_installation_job,
            installed_software::list_installed_software,
            load_user_preferences,
            save_user_preferences,
            load_selected_packages,
            save_selected_packages,
            create_workspace_backup,
            list_workspace_backups,
            restore_workspace_backup
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
