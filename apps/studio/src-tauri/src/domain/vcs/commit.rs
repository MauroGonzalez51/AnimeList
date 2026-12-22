use serde::Serialize;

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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn commit_serializes_refs() {
        let commit = Commit {
            hash: "abcdef0123".to_string(),
            short_hash: "abcdef0".to_string(),
            parents: vec![],
            author: "A".to_string(),
            date: "2024-01-01T00:00:00+00:00".to_string(),
            subject: "s".to_string(),
            refs: vec![Ref {
                name: "main".to_string(),
                kind: RefKind::Branch,
                current: true,
            }],
        };

        let value = serde_json::to_value(commit).unwrap();

        assert_eq!(
            value["refs"],
            json!([{ "name": "main", "kind": "branch", "current": true }])
        );
    }
}
