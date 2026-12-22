use crate::{
    domain::{
        config::Config,
        vcs::{Change, Commit, DiffScope, Status, VcsResult},
    },
    ports::vcs::{VcsFactory, VersionControl},
};
use std::sync::{Arc, Mutex};

pub struct FakeVersionControl {
    pub available: bool,
}

impl VersionControl for FakeVersionControl {
    fn is_available(&self) -> bool {
        self.available
    }

    fn status(&self) -> VcsResult<Status> {
        Ok(Status::default())
    }

    fn diff(&self, _path: &str, _scope: DiffScope) -> VcsResult<String> {
        Ok(String::new())
    }

    fn stage(&self, _paths: &[String]) -> VcsResult<()> {
        Ok(())
    }

    fn unstage(&self, _paths: &[String]) -> VcsResult<()> {
        Ok(())
    }

    fn discard(&self, _change: &Change) -> VcsResult<()> {
        Ok(())
    }

    fn commit(&self, _message: &str) -> VcsResult<()> {
        Ok(())
    }

    fn push(&self) -> VcsResult<()> {
        Ok(())
    }

    fn pull(&self) -> VcsResult<()> {
        Ok(())
    }

    fn log(&self, _skip: u32, _limit: u32) -> VcsResult<Vec<Commit>> {
        Ok(Vec::new())
    }

    fn commit_changes(&self, _hash: &str) -> VcsResult<Vec<Change>> {
        Ok(Vec::new())
    }

    fn commit_diff(&self, _hash: &str, _path: &str) -> VcsResult<String> {
        Ok(String::new())
    }
}

/// Builds a `FakeVersionControl` when VCS is enabled and counts the builds.
pub struct FakeVcsFactory {
    pub available: bool,
    pub builds: Mutex<u32>,
}

impl FakeVcsFactory {
    pub fn new(available: bool) -> Self {
        Self {
            available,
            builds: Mutex::new(0),
        }
    }
}

impl VcsFactory for FakeVcsFactory {
    fn build(&self, config: &Config) -> Option<Arc<dyn VersionControl>> {
        *self.builds.lock().unwrap() += 1;
        if !config.get_vcs().enabled {
            return None;
        }

        Some(Arc::new(FakeVersionControl {
            available: self.available,
        }))
    }
}
