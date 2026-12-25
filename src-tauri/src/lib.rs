mod commands;
mod windows_api;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|_app| {
            // Automatically capture original Windows settings on first run
            if let Err(err) = commands::backup::init_first_run_backup() {
                eprintln!("[Lookmi] Failed to initialize first-run backup: {err}");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::backup::get_backup_status,
            commands::backup::restore_default_windows,
            commands::theme::apply_basic_theme,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Lookmi application");
}
