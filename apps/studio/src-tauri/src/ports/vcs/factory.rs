use super::VersionControl;
use crate::domain::config::Config;
use std::sync::Arc;

/// Builds the provider selected by the config, or `None` when VCS is disabled.
pub trait VcsFactory: Send + Sync {
    fn build(&self, config: &Config) -> Option<Arc<dyn VersionControl>>;
}
