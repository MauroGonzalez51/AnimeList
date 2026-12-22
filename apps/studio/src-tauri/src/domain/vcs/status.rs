use super::Change;
use serde::Serialize;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Status {
    pub branch: Option<String>,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub staged: Vec<Change>,
    pub unstaged: Vec<Change>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn status_serializes_all_fields() {
        let value = serde_json::to_value(Status::default()).unwrap();

        assert_eq!(
            value,
            json!({
                "branch": null,
                "upstream": null,
                "ahead": 0,
                "behind": 0,
                "staged": [],
                "unstaged": []
            })
        );
    }
}
