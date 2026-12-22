//! In-memory test doubles for the ports.

mod config;
mod fs;
mod vcs;

pub use config::{InMemoryConfigStore, RecordingObserver};
pub use fs::FakeFsAccess;
pub use vcs::FakeVcsFactory;

use std::sync::{Arc, Mutex};

/// Ordered log of port calls shared between fakes.
pub type CallLog = Arc<Mutex<Vec<String>>>;

pub fn call_log() -> CallLog {
    Arc::new(Mutex::new(Vec::new()))
}

pub fn calls(log: &CallLog) -> Vec<String> {
    log.lock().unwrap().clone()
}
