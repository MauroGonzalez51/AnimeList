use crate::{
    config::{Config, app_directories},
    vcs::{self, VcsError, VersionControl},
};
use std::sync::Arc;

type SharedVcs = Option<Arc<dyn VersionControl>>;

#[derive(lombok_macros::Getter)]
pub struct AppState {
    config: std::sync::Mutex<Config>,
    vcs: std::sync::Mutex<SharedVcs>,
}

impl AppState {
    pub fn new() -> anyhow::Result<Self> {
        let config = Config::new(app_directories())?;
        let vcs = vcs::build(&config);

        Ok(Self {
            config: std::sync::Mutex::new(config),
            vcs: std::sync::Mutex::new(vcs),
        })
    }

    /// Rebuilds the VCS adapter from `config`. Call after the config changes.
    pub fn rebuild_vcs(&self, config: &Config) -> Result<(), String> {
        let mut current = self
            .vcs
            .lock()
            .map_err(|error| format!("could not lock vcs: {error}"))?;
        *current = vcs::build(config);

        Ok(())
    }

    pub fn current_vcs(&self) -> Result<Arc<dyn VersionControl>, VcsError> {
        let current = self
            .vcs
            .lock()
            .map_err(|error| VcsError::failed(format!("could not lock vcs: {error}")))?;

        current.clone().ok_or(VcsError::Disabled)
    }
}
