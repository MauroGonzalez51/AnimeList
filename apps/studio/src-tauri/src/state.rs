use crate::{
    adapters::{
        tauri_fs_access::TauriFsAccess, toml_config_store::TomlConfigStore,
        vcs::factory::ProviderFactory,
    },
    application::{config_service::ConfigService, vcs_service::VcsService},
    ports::config::{ConfigObserver, ConfigStore},
};
use lombok_macros::Getter;
use std::sync::Arc;
use tauri::AppHandle;

/// Composition root: wires adapters into services.
#[derive(Getter)]
pub struct AppState {
    config: Arc<ConfigService>,
    vcs: Arc<VcsService>,
}

impl AppState {
    pub fn new(app: AppHandle) -> anyhow::Result<Self> {
        let store = Arc::new(TomlConfigStore::new());
        let initial = store.load()?;

        let vcs = Arc::new(VcsService::new(Arc::new(ProviderFactory), &initial));
        let observers: Vec<Arc<dyn ConfigObserver>> = vec![vcs.clone()];
        let config = Arc::new(ConfigService::new(
            store,
            Arc::new(TauriFsAccess::new(app)),
            initial,
            observers,
        ));
        config.grant_access()?;

        Ok(Self { config, vcs })
    }
}
