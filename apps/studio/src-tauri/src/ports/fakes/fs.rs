use super::CallLog;
use crate::ports::fs_access::FsAccess;
use std::path::Path;

pub struct FakeFsAccess {
    pub fail: bool,
    log: CallLog,
}

impl FakeFsAccess {
    pub fn new(log: CallLog) -> Self {
        Self { fail: false, log }
    }
}

impl FsAccess for FakeFsAccess {
    fn allow_file(&self, path: &Path) -> anyhow::Result<()> {
        self.log
            .lock()
            .unwrap()
            .push(format!("fs.allow {}", path.display()));
        if self.fail {
            anyhow::bail!("denied");
        }

        Ok(())
    }
}
