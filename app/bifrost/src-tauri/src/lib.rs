mod catalogue;
mod plugins;
mod system_discovery;
mod system_analysis;
mod package_managers;
mod installation_engine;
mod state;

use tauri::Manager;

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
            installation_engine::preview_installation
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
