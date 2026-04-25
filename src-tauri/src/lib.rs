pub mod commands;
pub mod inference;
pub mod state;
pub mod error;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .manage(state::AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::list_provider_state,
            commands::get_active_provider,
            commands::set_active_provider,
            commands::get_job,
            commands::start_separation,
            commands::cancel_separation,
            commands::export_stems
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
