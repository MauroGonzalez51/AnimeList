use crate::{domain::config::Config, state::AppState};
use tauri::State;

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> Result<Config, String> {
    state.get_config().get()
}

#[tauri::command]
pub fn save_config(state: State<'_, AppState>, config: Config) -> Result<Config, String> {
    state.get_config().save(config)
}
