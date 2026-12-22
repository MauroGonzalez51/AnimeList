use crate::{
    domain::{
        config::Config,
        vcs::{VcsError, VcsResult},
    },
    ports::{
        config::ConfigObserver,
        vcs::{VcsFactory, VersionControl},
    },
};
use std::sync::{Arc, Mutex};

/// Holds the provider selected by the config and rebuilds it when the config changes.
pub struct VcsService {
    factory: Arc<dyn VcsFactory>,
    provider: Mutex<Option<Arc<dyn VersionControl>>>,
}

impl VcsService {
    pub fn new(factory: Arc<dyn VcsFactory>, config: &Config) -> Self {
        let provider = factory.build(config);

        Self {
            factory,
            provider: Mutex::new(provider),
        }
    }

    /// The current provider, or `VcsError::Disabled` when VCS is turned off.
    pub fn provider(&self) -> VcsResult<Arc<dyn VersionControl>> {
        let provider = self
            .provider
            .lock()
            .map_err(|error| VcsError::failed(format!("could not lock vcs: {error}")))?;

        provider.clone().ok_or(VcsError::Disabled)
    }

    /// False when VCS is disabled or the store is not inside a repository.
    pub fn is_available(&self) -> bool {
        match self.provider() {
            Ok(provider) => provider.is_available(),
            Err(_) => false,
        }
    }
}

impl ConfigObserver for VcsService {
    fn on_config_changed(&self, config: &Config) -> anyhow::Result<()> {
        let mut provider = self
            .provider
            .lock()
            .map_err(|error| anyhow::anyhow!("could not lock vcs: {error}"))?;
        *provider = self.factory.build(config);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{domain::config::VcsConfig, ports::fakes::FakeVcsFactory};
    use std::path::PathBuf;

    fn config(enabled: bool) -> Config {
        Config::new(
            Some(PathBuf::from("/a/list.yaml")),
            None,
            VcsConfig {
                enabled,
                ..VcsConfig::default()
            },
        )
    }

    #[test]
    fn disabled_config_yields_disabled_error() {
        let service = VcsService::new(Arc::new(FakeVcsFactory::new(true)), &config(false));

        assert!(matches!(service.provider(), Err(VcsError::Disabled)));
        assert!(!service.is_available());
    }

    #[test]
    fn enabled_config_exposes_the_provider() {
        let service = VcsService::new(Arc::new(FakeVcsFactory::new(true)), &config(true));

        assert!(service.provider().is_ok());
        assert!(service.is_available());
    }

    #[test]
    fn unavailable_provider_reports_false() {
        let service = VcsService::new(Arc::new(FakeVcsFactory::new(false)), &config(true));

        assert!(service.provider().is_ok());
        assert!(!service.is_available());
    }

    #[test]
    fn config_change_rebuilds_the_provider() {
        let factory = Arc::new(FakeVcsFactory::new(true));
        let service = VcsService::new(factory.clone(), &config(false));
        assert!(!service.is_available());

        service.on_config_changed(&config(true)).unwrap();
        assert!(service.is_available());

        service.on_config_changed(&config(false)).unwrap();
        assert!(matches!(service.provider(), Err(VcsError::Disabled)));
        assert_eq!(*factory.builds.lock().unwrap(), 3);
    }
}
