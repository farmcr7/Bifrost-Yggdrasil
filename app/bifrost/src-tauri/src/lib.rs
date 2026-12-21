mod catalogue;
mod plugins;

use tauri::Manager;

#[tauri::command]
fn list_plugins(app: tauri::AppHandle) -> Result<plugins::PluginList, String> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("plugins");
    plugins::discover_plugins(&directory, env!("CARGO_PKG_VERSION"))
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, list_plugins])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
