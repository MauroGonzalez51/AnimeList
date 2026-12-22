use crate::domain::config::Config;

/// Notified after a config was persisted.
pub trait ConfigObserver: Send + Sync {
    fn on_config_changed(&self, config: &Config) -> anyhow::Result<()>;
}
