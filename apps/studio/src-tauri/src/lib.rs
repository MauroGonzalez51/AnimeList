mod adapters;
mod application;
mod commands;
mod domain;
mod ports;
mod state;

use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> anyhow::Result<()> {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::config::get_config,
            commands::config::save_config,
            commands::vcs::vcs_available,
            commands::vcs::vcs_status,
            commands::vcs::vcs_diff,
            commands::vcs::vcs_stage,
            commands::vcs::vcs_unstage,
            commands::vcs::vcs_discard,
            commands::vcs::vcs_commit,
            commands::vcs::vcs_push,
            commands::vcs::vcs_pull,
            commands::vcs::vcs_log,
            commands::vcs::vcs_commit_changes,
            commands::vcs::vcs_commit_diff,
        ])
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            let state = AppState::new(app.handle().clone())?;

            app.manage(state);

            Ok(())
        })
        .run(tauri::generate_context!())?;

    Ok(())
}
