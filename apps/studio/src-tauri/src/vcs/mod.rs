pub mod git;

use crate::config::{Config, Provider};
use serde::{Deserialize, Serialize};
use std::{fmt, sync::Arc};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    Modified,
    Added,
    Deleted,
    Renamed,
    Copied,
    TypeChanged,
    Untracked,
    Conflicted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub path: String,
    pub original_path: Option<String>,
    pub kind: ChangeKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffScope {
    Staged,
    Unstaged,
    Untracked,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Status {
    pub branch: Option<String>,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub staged: Vec<Change>,
    pub unstaged: Vec<Change>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RefKind {
    Branch,
    Tag,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ref {
    pub name: String,
    pub kind: RefKind,
    pub current: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Commit {
    pub hash: String,
    pub short_hash: String,
    pub parents: Vec<String>,
    pub author: String,
    pub date: String,
    pub subject: String,
    pub refs: Vec<Ref>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum VcsError {
    Disabled,
    GitMissing,
    NotARepository,
    EmptyMessage,
    NothingStaged,
    Failed { message: String },
}

impl VcsError {
    pub fn failed(message: impl Into<String>) -> Self {
        Self::Failed {
            message: message.into(),
        }
    }
}

impl fmt::Display for VcsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Disabled => write!(formatter, "version control is disabled"),
            Self::GitMissing => write!(formatter, "git was not found on PATH"),
            Self::NotARepository => write!(formatter, "the store is not inside a repository"),
            Self::EmptyMessage => write!(formatter, "commit message is empty"),
            Self::NothingStaged => write!(formatter, "there are no staged changes"),
            Self::Failed { message } => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for VcsError {}

pub type VcsResult<T> = Result<T, VcsError>;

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

/// Builds the adapter selected by the config, or `None` when VCS is disabled.
pub fn build(config: &Config) -> Option<Arc<dyn VersionControl>> {
    let settings = config.vcs_settings();
    if !settings.enabled {
        return None;
    }

    match settings.provider {
        Provider::Git => Some(Arc::new(git::GitCli::new(config.store_directory()))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_config_yields_no_adapter() {
        let config: Config = toml::from_str("[vcs]\nenabled = false").unwrap();

        assert!(build(&config).is_none());
    }

    #[test]
    fn default_config_yields_adapter() {
        let config: Config = toml::from_str("").unwrap();

        assert!(build(&config).is_some());
    }
}
