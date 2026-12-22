use crate::{
    application::vcs_service::VcsService,
    domain::vcs::{Change, Commit, DiffScope, Status, VcsError},
    ports::vcs::VersionControl,
    state::AppState,
};
use tauri::State;

async fn with_vcs<T, F>(state: State<'_, AppState>, operation: F) -> Result<T, VcsError>
where
    T: Send + 'static,
    F: FnOnce(&dyn VersionControl) -> Result<T, VcsError> + Send + 'static,
{
    let service = state.get_vcs().clone();

    run_blocking(move || operation(service.provider()?.as_ref())).await
}

async fn run_blocking<T, F>(operation: F) -> Result<T, VcsError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, VcsError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(operation)
        .await
        .map_err(|error| VcsError::failed(format!("vcs task failed: {error}")))?
}

#[tauri::command]
pub async fn vcs_status(state: State<'_, AppState>) -> Result<Status, VcsError> {
    with_vcs(state, |vcs| vcs.status()).await
}

#[tauri::command]
pub async fn vcs_diff(
    state: State<'_, AppState>,
    path: String,
    scope: DiffScope,
) -> Result<String, VcsError> {
    with_vcs(state, move |vcs| vcs.diff(&path, scope)).await
}

#[tauri::command]
pub async fn vcs_stage(state: State<'_, AppState>, paths: Vec<String>) -> Result<(), VcsError> {
    with_vcs(state, move |vcs| vcs.stage(&paths)).await
}

#[tauri::command]
pub async fn vcs_unstage(state: State<'_, AppState>, paths: Vec<String>) -> Result<(), VcsError> {
    with_vcs(state, move |vcs| vcs.unstage(&paths)).await
}

#[tauri::command]
pub async fn vcs_discard(state: State<'_, AppState>, change: Change) -> Result<(), VcsError> {
    with_vcs(state, move |vcs| vcs.discard(&change)).await
}

#[tauri::command]
pub async fn vcs_commit(state: State<'_, AppState>, message: String) -> Result<(), VcsError> {
    with_vcs(state, move |vcs| vcs.commit(&message)).await
}

#[tauri::command]
pub async fn vcs_push(state: State<'_, AppState>) -> Result<(), VcsError> {
    with_vcs(state, |vcs| vcs.push()).await
}

#[tauri::command]
pub async fn vcs_pull(state: State<'_, AppState>) -> Result<(), VcsError> {
    with_vcs(state, |vcs| vcs.pull()).await
}

#[tauri::command]
pub async fn vcs_log(
    state: State<'_, AppState>,
    skip: u32,
    limit: u32,
) -> Result<Vec<Commit>, VcsError> {
    with_vcs(state, move |vcs| vcs.log(skip, limit)).await
}

#[tauri::command]
pub async fn vcs_commit_changes(
    state: State<'_, AppState>,
    hash: String,
) -> Result<Vec<Change>, VcsError> {
    with_vcs(state, move |vcs| vcs.commit_changes(&hash)).await
}

#[tauri::command]
pub async fn vcs_commit_diff(
    state: State<'_, AppState>,
    hash: String,
    path: String,
) -> Result<String, VcsError> {
    with_vcs(state, move |vcs| vcs.commit_diff(&hash, &path)).await
}

/// False when VCS is disabled or the store is not inside a repository.
#[tauri::command]
pub async fn vcs_available(state: State<'_, AppState>) -> Result<bool, VcsError> {
    let service: std::sync::Arc<VcsService> = state.get_vcs().clone();

    run_blocking(move || Ok(service.is_available())).await
}
