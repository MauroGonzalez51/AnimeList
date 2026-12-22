use super::CallLog;
use crate::{
    domain::config::Config,
    ports::config::{ConfigObserver, ConfigStore},
};
use std::sync::Mutex;

pub struct InMemoryConfigStore {
    pub saved: Mutex<Option<Config>>,
    pub fail_save: bool,
    log: CallLog,
}

impl InMemoryConfigStore {
    pub fn new(log: CallLog) -> Self {
        Self {
            saved: Mutex::new(None),
            fail_save: false,
            log,
        }
    }
}

impl ConfigStore for InMemoryConfigStore {
    fn load(&self) -> anyhow::Result<Config> {
        Ok(self.saved.lock().unwrap().clone().unwrap_or_default())
    }

    fn save(&self, config: &Config) -> anyhow::Result<()> {
        self.log.lock().unwrap().push("store.save".to_string());
        if self.fail_save {
            anyhow::bail!("disk full");
        }

        *self.saved.lock().unwrap() = Some(config.clone());
        Ok(())
    }
}

pub struct RecordingObserver {
    pub fail: bool,
    log: CallLog,
}

impl RecordingObserver {
    pub fn new(log: CallLog) -> Self {
        Self { fail: false, log }
    }
}

impl ConfigObserver for RecordingObserver {
    fn on_config_changed(&self, _config: &Config) -> anyhow::Result<()> {
        self.log.lock().unwrap().push("observer".to_string());
        if self.fail {
            anyhow::bail!("observer failed");
        }

        Ok(())
    }
}
