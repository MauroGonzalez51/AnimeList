use std::path::Path;

/// Grants the frontend access to a file on disk.
pub trait FsAccess: Send + Sync {
    fn allow_file(&self, path: &Path) -> anyhow::Result<()>;
}
