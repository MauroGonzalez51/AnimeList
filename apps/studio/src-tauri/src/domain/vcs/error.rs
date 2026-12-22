use serde::Serialize;
use std::fmt;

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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn errors_serialize_with_kind_tag() {
        assert_eq!(
            serde_json::to_value(VcsError::GitMissing).unwrap(),
            json!({ "kind": "git_missing" })
        );
        assert_eq!(
            serde_json::to_value(VcsError::failed("boom")).unwrap(),
            json!({ "kind": "failed", "message": "boom" })
        );
    }
}
