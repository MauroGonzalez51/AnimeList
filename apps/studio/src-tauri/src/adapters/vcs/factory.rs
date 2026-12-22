use super::git::GitCli;
use crate::{
    domain::config::{Config, Provider},
    ports::vcs::{VcsFactory, VersionControl},
};
use std::sync::Arc;

/// Maps the configured provider to its adapter. Add one match arm per provider.
pub struct ProviderFactory;

impl VcsFactory for ProviderFactory {
    fn build(&self, config: &Config) -> Option<Arc<dyn VersionControl>> {
        let settings = config.get_vcs();
        if !settings.enabled {
            return None;
        }

        match settings.provider {
            Provider::Git => Some(Arc::new(GitCli::new(config.store_directory()))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_config_yields_no_adapter() {
        let config: Config = toml::from_str("[vcs]\nenabled = false").unwrap();

        assert!(ProviderFactory.build(&config).is_none());
    }

    #[test]
    fn default_config_yields_git_adapter() {
        let config: Config = toml::from_str("").unwrap();

        assert!(ProviderFactory.build(&config).is_some());
    }

    #[test]
    fn adapter_is_unavailable_without_a_store() {
        let config: Config = toml::from_str("").unwrap();

        assert!(!ProviderFactory.build(&config).unwrap().is_available());
    }
}
