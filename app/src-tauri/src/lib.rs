//! Linux Factory desktop app: the Svelte editor in a native window, talking
//! to the engine in-process (no server, no network).

use serde_json::Value;

/// Single entry point for the editor: `invoke('api', { cmd, args })`.
/// Runs on a worker thread so long operations never block the UI.
#[tauri::command]
async fn api(cmd: String, args: Value) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || lf_core::api::dispatch(&cmd, args)).await.map_err(|e| e.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![api])
        .run(tauri::generate_context!())
        .expect("error while running Linux Factory");
}
