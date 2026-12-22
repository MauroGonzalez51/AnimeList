use crate::ports::fs_access::FsAccess;
use std::path::Path;
use tauri::{AppHandle, Runtime};
use tauri_plugin_fs::FsExt;

/// Allows files in the Tauri fs plugin scope.
pub struct TauriFsAccess<R: Runtime> {
    app: AppHandle<R>,
}

impl<R: Runtime> TauriFsAccess<R> {
    pub fn new(app: AppHandle<R>) -> Self {
        Self { app }
    }
}

impl<R: Runtime> FsAccess for TauriFsAccess<R> {
    fn allow_file(&self, path: &Path) -> anyhow::Result<()> {
        self.app.fs_scope().allow_file(path)?;

        Ok(())
    }
}
