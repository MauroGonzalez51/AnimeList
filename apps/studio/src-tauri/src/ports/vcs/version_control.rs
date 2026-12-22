use crate::domain::vcs::{Change, Commit, DiffScope, Status, VcsResult};

/// Provider-agnostic version control port. Paths are relative to the repository root.
pub trait VersionControl: Send + Sync {
    /// True when the configured location is inside a repository this provider can operate on.
    fn is_available(&self) -> bool;
    fn status(&self) -> VcsResult<Status>;
    fn diff(&self, path: &str, scope: DiffScope) -> VcsResult<String>;
    fn stage(&self, paths: &[String]) -> VcsResult<()>;
    fn unstage(&self, paths: &[String]) -> VcsResult<()>;
    fn discard(&self, change: &Change) -> VcsResult<()>;
    fn commit(&self, message: &str) -> VcsResult<()>;
    fn push(&self) -> VcsResult<()>;
    fn pull(&self) -> VcsResult<()>;
    fn log(&self, skip: u32, limit: u32) -> VcsResult<Vec<Commit>>;
    fn commit_changes(&self, hash: &str) -> VcsResult<Vec<Change>>;
    fn commit_diff(&self, hash: &str, path: &str) -> VcsResult<String>;
}
