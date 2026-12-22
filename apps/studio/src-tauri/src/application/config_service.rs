use crate::{
    domain::config::Config,
    ports::{
        config::{ConfigObserver, ConfigStore},
        fs_access::FsAccess,
    },
};
use std::sync::{Arc, Mutex};

/// Owns the current config and the use cases that read and change it.
pub struct ConfigService {
    store: Arc<dyn ConfigStore>,
    fs: Arc<dyn FsAccess>,
    observers: Vec<Arc<dyn ConfigObserver>>,
    current: Mutex<Config>,
}

impl ConfigService {
    pub fn new(
        store: Arc<dyn ConfigStore>,
        fs: Arc<dyn FsAccess>,
        initial: Config,
        observers: Vec<Arc<dyn ConfigObserver>>,
    ) -> Self {
        Self {
            store,
            fs,
            observers,
            current: Mutex::new(initial),
        }
    }

    pub fn get(&self) -> Result<Config, String> {
        let current = self
            .current
            .lock()
            .map_err(|error| format!("could not lock config: {error}"))?;

        Ok(current.clone())
    }

    /// Allows the frontend to read the paths of the current config.
    pub fn grant_access(&self) -> anyhow::Result<()> {
        let config = self.get().map_err(|error| anyhow::anyhow!(error))?;

        self.allow_paths(&config)
    }

    /// Allows the config paths, persists the config, notifies observers, then makes it current.
    pub fn save(&self, config: Config) -> Result<Config, String> {
        self.allow_paths(&config)
            .map_err(|error| format!("could not allow config paths: {error}"))?;

        self.store
            .save(&config)
            .map_err(|error| format!("could not save config: {error}"))?;

        for observer in &self.observers {
            observer
                .on_config_changed(&config)
                .map_err(|error| error.to_string())?;
        }

        let mut current = self
            .current
            .lock()
            .map_err(|error| format!("could not lock config: {error}"))?;
        *current = config;

        Ok(current.clone())
    }

    fn allow_paths(&self, config: &Config) -> anyhow::Result<()> {
        for path in [config.store_path(), config.store_schema_path()]
            .into_iter()
            .flatten()
        {
            self.fs.allow_file(path)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        domain::config::VcsConfig,
        ports::fakes::{
            CallLog, FakeFsAccess, InMemoryConfigStore, RecordingObserver, call_log, calls,
        },
    };
    use std::path::PathBuf;

    fn config(store: &str, schema: Option<&str>) -> Config {
        Config::new(
            Some(PathBuf::from(store)),
            schema.map(PathBuf::from),
            VcsConfig::default(),
        )
    }

    struct Harness {
        service: ConfigService,
        store: Arc<InMemoryConfigStore>,
        log: CallLog,
    }

    fn harness(fail_store: bool, fail_fs: bool, fail_observer: bool) -> Harness {
        let log = call_log();
        let mut store = InMemoryConfigStore::new(log.clone());
        store.fail_save = fail_store;
        let store = Arc::new(store);
        let mut fs = FakeFsAccess::new(log.clone());
        fs.fail = fail_fs;
        let mut observer = RecordingObserver::new(log.clone());
        observer.fail = fail_observer;

        let service = ConfigService::new(
            store.clone(),
            Arc::new(fs),
            Config::default(),
            vec![Arc::new(observer)],
        );

        Harness {
            service,
            store,
            log,
        }
    }

    #[test]
    fn save_allows_paths_then_persists_then_notifies() {
        let harness = harness(false, false, false);

        let saved = harness
            .service
            .save(config("/a/list.yaml", Some("/a/schema.json")))
            .unwrap();

        assert_eq!(
            calls(&harness.log),
            vec![
                "fs.allow /a/list.yaml",
                "fs.allow /a/schema.json",
                "store.save",
                "observer"
            ]
        );
        assert_eq!(harness.service.get().unwrap(), saved);
        assert_eq!(harness.store.saved.lock().unwrap().clone(), Some(saved));
    }

    #[test]
    fn persist_failure_leaves_state_unchanged_and_skips_observers() {
        let harness = harness(true, false, false);

        let error = harness
            .service
            .save(config("/a/list.yaml", None))
            .unwrap_err();

        assert_eq!(error, "could not save config: disk full");
        assert_eq!(harness.service.get().unwrap(), Config::default());
        assert!(!calls(&harness.log).contains(&"observer".to_string()));
    }

    #[test]
    fn fs_failure_does_not_persist() {
        let harness = harness(false, true, false);

        let error = harness
            .service
            .save(config("/a/list.yaml", None))
            .unwrap_err();

        assert_eq!(error, "could not allow config paths: denied");
        assert!(!calls(&harness.log).contains(&"store.save".to_string()));
        assert_eq!(harness.service.get().unwrap(), Config::default());
    }

    #[test]
    fn observer_failure_leaves_state_unchanged() {
        let harness = harness(false, false, true);

        let error = harness
            .service
            .save(config("/a/list.yaml", None))
            .unwrap_err();

        assert_eq!(error, "observer failed");
        assert_eq!(harness.service.get().unwrap(), Config::default());
    }

    #[test]
    fn grant_access_allows_current_paths() {
        let log = call_log();
        let service = ConfigService::new(
            Arc::new(InMemoryConfigStore::new(log.clone())),
            Arc::new(FakeFsAccess::new(log.clone())),
            config("/a/list.yaml", None),
            vec![],
        );

        service.grant_access().unwrap();

        assert_eq!(calls(&log), vec!["fs.allow /a/list.yaml"]);
    }
}
