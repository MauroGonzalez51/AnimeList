use crate::domain::vcs::{Change, ChangeKind, Commit, Ref, RefKind, Status};

const FIELD_SEPARATOR: char = '\x1f';
pub(super) const LOG_FORMAT: &str = "--format=%H%x1f%P%x1f%an%x1f%aI%x1f%s%x1f%D";

fn kind_from_code(code: char) -> Option<ChangeKind> {
    match code {
        'M' => Some(ChangeKind::Modified),
        'A' => Some(ChangeKind::Added),
        'D' => Some(ChangeKind::Deleted),
        'R' => Some(ChangeKind::Renamed),
        'C' => Some(ChangeKind::Copied),
        'T' => Some(ChangeKind::TypeChanged),
        _ => None,
    }
}

fn push_entry(status: &mut Status, codes: &str, path: &str, original: Option<&str>) {
    let mut chars = codes.chars();
    let index = chars.next().and_then(kind_from_code);
    let worktree = chars.next().and_then(kind_from_code);

    let build = |kind| Change {
        path: path.to_string(),
        original_path: original.map(str::to_string),
        kind,
    };

    if let Some(kind) = index {
        status.staged.push(build(kind));
    }
    if let Some(kind) = worktree {
        status.unstaged.push(build(kind));
    }
}

fn parse_header(status: &mut Status, header: &str) {
    if let Some(head) = header.strip_prefix("branch.head ") {
        if head != "(detached)" {
            status.branch = Some(head.to_string());
        }
        return;
    }

    if let Some(upstream) = header.strip_prefix("branch.upstream ") {
        status.upstream = Some(upstream.to_string());
        return;
    }

    if let Some(counts) = header.strip_prefix("branch.ab ") {
        let mut parts = counts.split(' ');
        let ahead = parts
            .next()
            .and_then(|part| part.trim_start_matches('+').parse().ok());
        let behind = parts
            .next()
            .and_then(|part| part.trim_start_matches('-').parse().ok());
        status.ahead = ahead.unwrap_or(0);
        status.behind = behind.unwrap_or(0);
    }
}

pub(super) fn parse_status(raw: &str) -> Status {
    let mut status = Status::default();
    let mut records = raw.split('\0');

    while let Some(record) = records.next() {
        if let Some(header) = record.strip_prefix("# ") {
            parse_header(&mut status, header);
            continue;
        }

        match record.as_bytes().first() {
            Some(b'1') => {
                let parts: Vec<&str> = record.splitn(9, ' ').collect();
                if let [_, codes, .., path] = parts.as_slice() {
                    push_entry(&mut status, codes, path, None);
                }
            }
            Some(b'2') => {
                let parts: Vec<&str> = record.splitn(10, ' ').collect();
                let original = records.next();
                if let [_, codes, .., path] = parts.as_slice() {
                    push_entry(&mut status, codes, path, original);
                }
            }
            Some(b'u') => {
                let parts: Vec<&str> = record.splitn(11, ' ').collect();
                if let Some(path) = parts.last() {
                    status.unstaged.push(Change {
                        path: path.to_string(),
                        original_path: None,
                        kind: ChangeKind::Conflicted,
                    });
                }
            }
            Some(b'?') => {
                status.unstaged.push(Change {
                    path: record[2..].to_string(),
                    original_path: None,
                    kind: ChangeKind::Untracked,
                });
            }
            _ => {}
        }
    }

    status
}

fn parse_refs(raw: &str) -> Vec<Ref> {
    raw.split(", ")
        .filter(|name| !name.is_empty())
        .map(|name| {
            if let Some(branch) = name.strip_prefix("HEAD -> ") {
                return Ref {
                    name: branch.to_string(),
                    kind: RefKind::Branch,
                    current: true,
                };
            }
            if let Some(tag) = name.strip_prefix("tag: ") {
                return Ref {
                    name: tag.to_string(),
                    kind: RefKind::Tag,
                    current: false,
                };
            }

            Ref {
                name: name.to_string(),
                kind: RefKind::Branch,
                current: name == "HEAD",
            }
        })
        .collect()
}

pub(super) fn parse_log(raw: &str) -> Vec<Commit> {
    raw.split('\0')
        .filter(|record| !record.trim().is_empty())
        .filter_map(|record| {
            let fields: Vec<&str> = record
                .trim_start_matches('\n')
                .split(FIELD_SEPARATOR)
                .collect();
            let [hash, parents, author, date, subject, refs] = fields.as_slice() else {
                return None;
            };

            Some(Commit {
                hash: hash.to_string(),
                short_hash: hash.chars().take(7).collect(),
                parents: parents.split_whitespace().map(str::to_string).collect(),
                author: author.to_string(),
                date: date.to_string(),
                subject: subject.to_string(),
                refs: parse_refs(refs),
            })
        })
        .collect()
}

pub(super) fn parse_name_status(raw: &str) -> Vec<Change> {
    let mut tokens = raw.split('\0').filter(|token| !token.is_empty());
    let mut changes = Vec::new();

    while let Some(code) = tokens.next() {
        let Some(kind) = code.chars().next().and_then(kind_from_code) else {
            tokens.next();
            continue;
        };

        let Some(first) = tokens.next() else {
            break;
        };

        if matches!(kind, ChangeKind::Renamed | ChangeKind::Copied) {
            let Some(second) = tokens.next() else {
                break;
            };
            changes.push(Change {
                path: second.to_string(),
                original_path: Some(first.to_string()),
                kind,
            });
            continue;
        }

        changes.push(Change {
            path: first.to_string(),
            original_path: None,
            kind,
        });
    }

    changes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_name_status_handles_rename() {
        let changes = parse_name_status("R100\0old.txt\0new.txt\0D\0gone.txt\0");

        assert_eq!(changes.len(), 2);
        assert_eq!(changes[0].kind, ChangeKind::Renamed);
        assert_eq!(changes[0].path, "new.txt");
        assert_eq!(changes[0].original_path.as_deref(), Some("old.txt"));
        assert_eq!(changes[1].kind, ChangeKind::Deleted);
    }
}
