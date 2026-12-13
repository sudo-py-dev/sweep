#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use sweep_core::providers;

/// Read-only inventory of installed apps across all detected sources.
/// Milestone 1 exposes no removal or cleanup commands.
#[tauri::command]
async fn inventory() -> Result<sweep_core::Inventory, String> {
    tauri::async_runtime::spawn_blocking(providers::inventory)
        .await
        .map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![inventory])
        .run(tauri::generate_context!())
        .expect("error while running sweep");
}
