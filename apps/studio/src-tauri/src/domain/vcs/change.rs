use serde::{Deserialize, Serialize};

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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn change_serializes_with_snake_case_kind() {
        let change = Change {
            path: "a.txt".to_string(),
            original_path: Some("b.txt".to_string()),
            kind: ChangeKind::TypeChanged,
        };

        assert_eq!(
            serde_json::to_value(&change).unwrap(),
            json!({ "path": "a.txt", "original_path": "b.txt", "kind": "type_changed" })
        );
    }

    #[test]
    fn diff_scope_deserializes_from_snake_case() {
        let scope: DiffScope = serde_json::from_value(json!("untracked")).unwrap();

        assert_eq!(scope, DiffScope::Untracked);
    }
}
