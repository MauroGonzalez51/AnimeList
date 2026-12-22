use super::{
    Change, ChangeKind, Commit, DiffScope, Ref, RefKind, Status, VcsError, VcsResult,
    VersionControl,
};
use std::{
    io,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

const FIELD_SEPARATOR: char = '\x1f';
const LOG_FORMAT: &str = "--format=%H%x1f%P%x1f%an%x1f%aI%x1f%s%x1f%D";

/// Git adapter. Shells out to the system `git` binary so the user's own auth setup applies.
pub struct GitCli {
    program: String,
    directory: Option<PathBuf>,
    extra_env: Vec<(String, String)>,
}

impl GitCli {
    pub fn new(directory: Option<PathBuf>) -> Self {
        Self {
            program: "git".to_string(),
            directory,
            extra_env: Vec::new(),
        }
    }

    #[cfg(test)]
    fn with_program(mut self, program: &str) -> Self {
        self.program = program.to_string();
        self
    }

    #[cfg(test)]
    fn with_env(mut self, key: &str, value: &str) -> Self {
        self.extra_env.push((key.to_string(), value.to_string()));
        self
    }

    fn command(&self, cwd: &Path) -> Command {
        let mut command = Command::new(&self.program);
        command
            .current_dir(cwd)
            .env("GIT_PAGER", "cat")
            .env("LC_ALL", "C")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GCM_INTERACTIVE", "never")
            .env("GIT_EDITOR", "true")
            .env("GIT_MERGE_AUTOEDIT", "no")
            .stdin(Stdio::null());

        for (key, value) in &self.extra_env {
            command.env(key, value);
        }

        command
    }

    /// Runs git and accepts any exit code listed in `ok_codes`.
    fn exec(&self, cwd: &Path, args: &[&str], ok_codes: &[i32]) -> VcsResult<Output> {
        let output = self
            .command(cwd)
            .args(args)
            .output()
            .map_err(|error| match error.kind() {
                io::ErrorKind::NotFound => VcsError::GitMissing,
                _ => VcsError::failed(format!("could not run git: {error}")),
            })?;

        match output.status.code() {
            Some(code) if ok_codes.contains(&code) => Ok(output),
            code => Err(VcsError::failed(failure_message(&output, code))),
        }
    }

    fn run(&self, cwd: &Path, args: &[&str]) -> VcsResult<String> {
        let output = self.exec(cwd, args, &[0])?;
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// Resolves the repository containing the configured directory.
    pub fn repo_root(&self) -> VcsResult<PathBuf> {
        let directory = match &self.directory {
            Some(directory) if directory.is_dir() => directory,
            _ => return Err(VcsError::NotARepository),
        };

        let output = self
            .command(directory)
            .args(["rev-parse", "--show-toplevel"])
            .output()
            .map_err(|error| match error.kind() {
                io::ErrorKind::NotFound => VcsError::GitMissing,
                _ => VcsError::failed(format!("could not run git: {error}")),
            })?;

        if output.status.success() {
            let root = String::from_utf8_lossy(&output.stdout).trim().to_string();
            return Ok(PathBuf::from(root));
        }

        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("not a git repository") {
            return Err(VcsError::NotARepository);
        }

        Err(VcsError::failed(failure_message(
            &output,
            output.status.code(),
        )))
    }

    fn has_head(&self, root: &Path) -> VcsResult<bool> {
        let output = self.exec(root, &["rev-parse", "--verify", "--quiet", "HEAD"], &[0, 1])?;
        Ok(output.status.success())
    }
}

impl VersionControl for GitCli {
    fn is_available(&self) -> bool {
        self.repo_root().is_ok()
    }

    fn status(&self) -> VcsResult<Status> {
        let root = self.repo_root()?;
        let raw = self.run(
            &root,
            &[
                "status",
                "--porcelain=v2",
                "-z",
                "--branch",
                "--untracked-files=all",
            ],
        )?;

        Ok(parse_status(&raw))
    }

    fn diff(&self, path: &str, scope: DiffScope) -> VcsResult<String> {
        let root = self.repo_root()?;
        let args: Vec<&str> = match scope {
            DiffScope::Staged => vec![
                "diff",
                "--no-color",
                "--no-ext-diff",
                "--cached",
                "--",
                path,
            ],
            DiffScope::Unstaged => vec!["diff", "--no-color", "--no-ext-diff", "--", path],
            DiffScope::Untracked => vec![
                "diff",
                "--no-color",
                "--no-ext-diff",
                "--no-index",
                "--",
                "/dev/null",
                path,
            ],
        };

        let ok_codes: &[i32] = match scope {
            DiffScope::Untracked => &[0, 1],
            _ => &[0],
        };
        let output = self.exec(&root, &args, ok_codes)?;

        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    fn stage(&self, paths: &[String]) -> VcsResult<()> {
        if paths.is_empty() {
            return Ok(());
        }

        let root = self.repo_root()?;
        let mut args = vec!["add", "--"];
        args.extend(paths.iter().map(String::as_str));
        self.run(&root, &args)?;

        Ok(())
    }

    fn unstage(&self, paths: &[String]) -> VcsResult<()> {
        if paths.is_empty() {
            return Ok(());
        }

        let root = self.repo_root()?;
        let mut args = match self.has_head(&root)? {
            true => vec!["restore", "--staged", "--"],
            false => vec!["rm", "--cached", "-r", "-q", "--"],
        };
        args.extend(paths.iter().map(String::as_str));
        self.run(&root, &args)?;

        Ok(())
    }

    fn discard(&self, change: &Change) -> VcsResult<()> {
        let root = self.repo_root()?;
        let path = change.path.as_str();

        match change.kind {
            ChangeKind::Untracked => self.run(&root, &["clean", "-f", "-q", "--", path])?,
            _ => self.run(&root, &["restore", "--worktree", "--", path])?,
        };

        Ok(())
    }

    fn commit(&self, message: &str) -> VcsResult<()> {
        let message = message.trim();
        if message.is_empty() {
            return Err(VcsError::EmptyMessage);
        }

        let root = self.repo_root()?;
        let staged = self.exec(&root, &["diff", "--cached", "--quiet"], &[0, 1])?;
        if staged.status.success() {
            return Err(VcsError::NothingStaged);
        }

        self.run(&root, &["commit", "-m", message])?;

        Ok(())
    }

    fn push(&self) -> VcsResult<()> {
        let root = self.repo_root()?;
        self.run(&root, &["push"])?;

        Ok(())
    }

    fn pull(&self) -> VcsResult<()> {
        let root = self.repo_root()?;
        self.run(&root, &["pull"])?;

        Ok(())
    }

    fn log(&self, skip: u32, limit: u32) -> VcsResult<Vec<Commit>> {
        let root = self.repo_root()?;
        if limit == 0 || !self.has_head(&root)? {
            return Ok(Vec::new());
        }

        let limit = limit.to_string();
        let skip = format!("--skip={skip}");
        let raw = self.run(
            &root,
            &[
                "log",
                "--topo-order",
                "--no-color",
                "-z",
                LOG_FORMAT,
                "-n",
                &limit,
                &skip,
                "HEAD",
            ],
        )?;

        Ok(parse_log(&raw))
    }

    fn commit_changes(&self, hash: &str) -> VcsResult<Vec<Change>> {
        check_revision(hash)?;
        let root = self.repo_root()?;
        let raw = self.run(
            &root,
            &[
                "show",
                "--format=",
                "--name-status",
                "-z",
                "-M",
                "--first-parent",
                hash,
            ],
        )?;

        Ok(parse_name_status(&raw))
    }

    fn commit_diff(&self, hash: &str, path: &str) -> VcsResult<String> {
        check_revision(hash)?;
        let root = self.repo_root()?;

        self.run(
            &root,
            &[
                "show",
                "--format=",
                "--no-color",
                "--no-ext-diff",
                "--first-parent",
                hash,
                "--",
                path,
            ],
        )
    }
}

fn failure_message(output: &Output, code: Option<i32>) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !stderr.is_empty() {
        return stderr;
    }

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if !stdout.is_empty() {
        return stdout;
    }

    match code {
        Some(code) => format!("git exited with status {code}"),
        None => "git was terminated by a signal".to_string(),
    }
}

fn check_revision(revision: &str) -> VcsResult<()> {
    if revision.is_empty() || !revision.chars().all(|char| char.is_ascii_hexdigit()) {
        return Err(VcsError::failed(format!("invalid revision: {revision}")));
    }

    Ok(())
}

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

fn parse_status(raw: &str) -> Status {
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

fn parse_log(raw: &str) -> Vec<Commit> {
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

fn parse_name_status(raw: &str) -> Vec<Change> {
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
    use std::{
        fs,
        io::{Read, Write},
        net::TcpListener,
        sync::atomic::{AtomicU32, Ordering},
        thread,
    };

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let id = COUNTER.fetch_add(1, Ordering::SeqCst);
            let path =
                std::env::temp_dir().join(format!("animelist-vcs-{}-{id}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path.canonicalize().unwrap())
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let output = Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("LC_ALL", "C")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn configure(dir: &Path) {
        git(dir, &["config", "user.email", "test@example.com"]);
        git(dir, &["config", "user.name", "Test"]);
        git(dir, &["config", "commit.gpgsign", "false"]);
    }

    fn init_repo() -> (TempDir, GitCli) {
        let temp = TempDir::new();
        git(temp.path(), &["init", "-q", "-b", "main"]);
        configure(temp.path());
        let adapter = GitCli::new(Some(temp.path().to_path_buf()));
        (temp, adapter)
    }

    fn write(dir: &Path, name: &str, content: &str) {
        fs::write(dir.join(name), content).unwrap();
    }

    fn commit_file(dir: &Path, name: &str, content: &str, message: &str) {
        write(dir, name, content);
        git(dir, &["add", "--", name]);
        git(dir, &["commit", "-q", "-m", message]);
    }

    fn paths(changes: &[Change]) -> Vec<&str> {
        changes.iter().map(|change| change.path.as_str()).collect()
    }

    #[test]
    fn repo_root_found() {
        let (temp, adapter) = init_repo();
        fs::create_dir(temp.path().join("sub")).unwrap();
        let nested = GitCli::new(Some(temp.path().join("sub")));

        assert_eq!(adapter.repo_root().unwrap(), temp.path());
        assert_eq!(nested.repo_root().unwrap(), temp.path());
    }

    #[test]
    fn repo_root_not_a_repo() {
        let temp = TempDir::new();
        let adapter = GitCli::new(Some(temp.path().to_path_buf()));
        let missing = GitCli::new(Some(temp.path().join("nope")));
        let unset = GitCli::new(None);

        assert_eq!(adapter.repo_root(), Err(VcsError::NotARepository));
        assert_eq!(missing.repo_root(), Err(VcsError::NotARepository));
        assert_eq!(unset.repo_root(), Err(VcsError::NotARepository));
    }

    #[test]
    fn availability_follows_repository_presence() {
        let (_repo, adapter) = init_repo();
        let outside = TempDir::new();
        let outside_adapter = GitCli::new(Some(outside.path().to_path_buf()));
        let missing =
            GitCli::new(Some(outside.path().to_path_buf())).with_program("git-does-not-exist-xyz");

        assert!(adapter.is_available());
        assert!(!outside_adapter.is_available());
        assert!(!missing.is_available());
        assert!(!GitCli::new(None).is_available());
    }

    #[test]
    fn repo_root_git_missing() {
        let temp = TempDir::new();
        let adapter =
            GitCli::new(Some(temp.path().to_path_buf())).with_program("git-does-not-exist-xyz");

        assert_eq!(adapter.repo_root(), Err(VcsError::GitMissing));
    }

    #[test]
    fn status_reports_staged_unstaged_and_untracked() {
        let (temp, adapter) = init_repo();
        commit_file(temp.path(), "a.txt", "one\n", "first");
        commit_file(temp.path(), "b.txt", "one\n", "second");
        write(temp.path(), "a.txt", "two\n");
        write(temp.path(), "b.txt", "two\n");
        git(temp.path(), &["add", "--", "b.txt"]);
        write(temp.path(), "c.txt", "new\n");

        let status = adapter.status().unwrap();

        assert_eq!(status.branch.as_deref(), Some("main"));
        assert_eq!(paths(&status.staged), vec!["b.txt"]);
        assert_eq!(status.staged[0].kind, ChangeKind::Modified);
        assert_eq!(paths(&status.unstaged), vec!["a.txt", "c.txt"]);
        assert_eq!(status.unstaged[0].kind, ChangeKind::Modified);
        assert_eq!(status.unstaged[1].kind, ChangeKind::Untracked);
    }

    #[test]
    fn status_reports_rename() {
        let (temp, adapter) = init_repo();
        commit_file(temp.path(), "a.txt", "one\nmore\ncontent\n", "first");
        git(temp.path(), &["mv", "a.txt", "b.txt"]);

        let status = adapter.status().unwrap();

        assert_eq!(status.staged.len(), 1);
        assert_eq!(status.staged[0].kind, ChangeKind::Renamed);
        assert_eq!(status.staged[0].path, "b.txt");
        assert_eq!(status.staged[0].original_path.as_deref(), Some("a.txt"));
    }

    #[test]
    fn diff_for_each_scope() {
        let (temp, adapter) = init_repo();
        commit_file(temp.path(), "a.txt", "one\n", "first");
        write(temp.path(), "a.txt", "two\n");
        git(temp.path(), &["add", "--", "a.txt"]);
        write(temp.path(), "a.txt", "three\n");
        write(temp.path(), "new.txt", "fresh\n");

        let staged = adapter.diff("a.txt", DiffScope::Staged).unwrap();
        let unstaged = adapter.diff("a.txt", DiffScope::Unstaged).unwrap();
        let untracked = adapter.diff("new.txt", DiffScope::Untracked).unwrap();

        assert!(staged.contains("+two"), "{staged}");
        assert!(unstaged.contains("+three"), "{unstaged}");
        assert!(untracked.contains("+fresh"), "{untracked}");
    }

    #[test]
    fn stage_and_unstage() {
        let (temp, adapter) = init_repo();
        commit_file(temp.path(), "a.txt", "one\n", "first");
        write(temp.path(), "a.txt", "two\n");

        adapter.stage(&["a.txt".to_string()]).unwrap();
        let status = adapter.status().unwrap();
        assert_eq!(paths(&status.staged), vec!["a.txt"]);
        assert!(status.unstaged.is_empty());

        adapter.unstage(&["a.txt".to_string()]).unwrap();
        let status = adapter.status().unwrap();
        assert!(status.staged.is_empty());
        assert_eq!(paths(&status.unstaged), vec!["a.txt"]);
    }

    #[test]
    fn unstage_works_before_first_commit() {
        let (temp, adapter) = init_repo();
        write(temp.path(), "a.txt", "one\n");
        adapter.stage(&["a.txt".to_string()]).unwrap();

        adapter.unstage(&["a.txt".to_string()]).unwrap();

        let status = adapter.status().unwrap();
        assert!(status.staged.is_empty());
        assert_eq!(status.unstaged[0].kind, ChangeKind::Untracked);
    }

    #[test]
    fn discard_tracked_and_untracked() {
        let (temp, adapter) = init_repo();
        commit_file(temp.path(), "a.txt", "one\n", "first");
        write(temp.path(), "a.txt", "two\n");
        write(temp.path(), "new.txt", "fresh\n");

        for change in adapter.status().unwrap().unstaged {
            adapter.discard(&change).unwrap();
        }

        assert_eq!(
            fs::read_to_string(temp.path().join("a.txt")).unwrap(),
            "one\n"
        );
        assert!(!temp.path().join("new.txt").exists());
        assert!(adapter.status().unwrap().unstaged.is_empty());
    }

    #[test]
    fn commit_creates_commit_and_clears_staged() {
        let (temp, adapter) = init_repo();
        write(temp.path(), "a.txt", "one\n");
        adapter.stage(&["a.txt".to_string()]).unwrap();

        adapter.commit("  first commit \n").unwrap();

        assert!(adapter.status().unwrap().staged.is_empty());
        assert_eq!(
            git(temp.path(), &["log", "-1", "--format=%s"]).trim(),
            "first commit"
        );
    }

    #[test]
    fn commit_rejects_empty_message_and_nothing_staged() {
        let (temp, adapter) = init_repo();
        write(temp.path(), "a.txt", "one\n");
        adapter.stage(&["a.txt".to_string()]).unwrap();

        assert_eq!(adapter.commit("   "), Err(VcsError::EmptyMessage));
        adapter.commit("first").unwrap();
        assert_eq!(adapter.commit("second"), Err(VcsError::NothingStaged));
    }

    fn setup_remote() -> (TempDir, TempDir, GitCli, TempDir, GitCli) {
        let remote = TempDir::new();
        git(remote.path(), &["init", "-q", "--bare", "-b", "main"]);
        let remote_url = remote.path().to_str().unwrap().to_string();

        let first = TempDir::new();
        git(first.path(), &["init", "-q", "-b", "main"]);
        configure(first.path());
        git(first.path(), &["remote", "add", "origin", &remote_url]);
        commit_file(first.path(), "a.txt", "one\n", "first");
        git(first.path(), &["push", "-q", "-u", "origin", "main"]);
        let first_adapter = GitCli::new(Some(first.path().to_path_buf()));

        let second = TempDir::new();
        git(second.path(), &["clone", "-q", &remote_url, "."]);
        configure(second.path());
        let second_adapter = GitCli::new(Some(second.path().to_path_buf()));

        (remote, first, first_adapter, second, second_adapter)
    }

    #[test]
    fn push_and_pull_with_local_remote() {
        let (_remote, first, first_adapter, second, second_adapter) = setup_remote();
        commit_file(first.path(), "b.txt", "two\n", "second");

        let status = first_adapter.status().unwrap();
        assert_eq!(status.upstream.as_deref(), Some("origin/main"));
        assert_eq!(status.ahead, 1);

        first_adapter.push().unwrap();
        assert_eq!(first_adapter.status().unwrap().ahead, 0);

        second_adapter.pull().unwrap();
        assert!(second.path().join("b.txt").exists());
    }

    #[test]
    fn push_without_upstream_reports_git_message() {
        let (_temp, adapter) = init_repo();
        write(_temp.path(), "a.txt", "one\n");
        adapter.stage(&["a.txt".to_string()]).unwrap();
        adapter.commit("first").unwrap();

        let error = adapter.push().unwrap_err();

        assert!(matches!(error, VcsError::Failed { .. }), "{error:?}");
    }

    #[test]
    fn push_to_credential_requiring_remote_fails_instead_of_hanging() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut buffer = [0u8; 4096];
                let _ = stream.read(&mut buffer);
                let _ = stream.write_all(
                    b"HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"test\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
            }
        });

        let temp = TempDir::new();
        git(temp.path(), &["init", "-q", "-b", "main"]);
        configure(temp.path());
        git(
            temp.path(),
            &[
                "remote",
                "add",
                "origin",
                &format!("http://127.0.0.1:{port}/repo.git"),
            ],
        );
        git(temp.path(), &["config", "branch.main.remote", "origin"]);
        git(
            temp.path(),
            &["config", "branch.main.merge", "refs/heads/main"],
        );
        commit_file(temp.path(), "a.txt", "one\n", "first");

        let adapter = GitCli::new(Some(temp.path().to_path_buf()))
            .with_env("GIT_CONFIG_GLOBAL", "/dev/null")
            .with_env("GIT_CONFIG_SYSTEM", "/dev/null")
            .with_env("GIT_ASKPASS", "")
            .with_env("SSH_ASKPASS", "");

        let started = std::time::Instant::now();
        let error = adapter.push().unwrap_err();

        assert!(started.elapsed() < std::time::Duration::from_secs(20));
        assert!(matches!(error, VcsError::Failed { .. }), "{error:?}");
    }

    #[test]
    fn log_orders_paginates_and_reports_parents_and_refs() {
        let (temp, adapter) = init_repo();
        commit_file(temp.path(), "a.txt", "1\n", "first");
        commit_file(temp.path(), "a.txt", "2\n", "second");
        commit_file(temp.path(), "a.txt", "3\n", "third");
        git(temp.path(), &["tag", "v1"]);

        let all = adapter.log(0, 10).unwrap();
        let subjects: Vec<&str> = all.iter().map(|commit| commit.subject.as_str()).collect();
        assert_eq!(subjects, vec!["third", "second", "first"]);

        assert!(all[2].parents.is_empty());
        assert_eq!(all[0].parents, vec![all[1].hash.clone()]);
        assert_eq!(all[0].short_hash.len(), 7);
        assert_eq!(all[0].author, "Test");

        assert!(all[0].refs.contains(&Ref {
            name: "main".to_string(),
            kind: RefKind::Branch,
            current: true,
        }));
        assert!(all[0].refs.contains(&Ref {
            name: "v1".to_string(),
            kind: RefKind::Tag,
            current: false,
        }));
        assert!(all[1].refs.is_empty());

        let page = adapter.log(1, 1).unwrap();
        assert_eq!(page.len(), 1);
        assert_eq!(page[0].subject, "second");
        assert!(adapter.log(3, 10).unwrap().is_empty());
    }

    #[test]
    fn log_of_empty_repo_is_empty() {
        let (_temp, adapter) = init_repo();

        assert!(adapter.log(0, 10).unwrap().is_empty());
    }

    #[test]
    fn commit_changes_and_diff() {
        let (temp, adapter) = init_repo();
        commit_file(temp.path(), "a.txt", "one\nmore\ncontent\nhere\n", "first");
        write(temp.path(), "a.txt", "two\nmore\ncontent\nhere\n");
        write(temp.path(), "b.txt", "new\n");
        git(temp.path(), &["add", "-A"]);
        git(temp.path(), &["commit", "-q", "-m", "second"]);
        let hash = adapter.log(0, 1).unwrap()[0].hash.clone();

        let changes = adapter.commit_changes(&hash).unwrap();
        assert_eq!(paths(&changes), vec!["a.txt", "b.txt"]);
        assert_eq!(changes[0].kind, ChangeKind::Modified);
        assert_eq!(changes[1].kind, ChangeKind::Added);

        let diff = adapter.commit_diff(&hash, "a.txt").unwrap();
        assert!(diff.contains("+two"), "{diff}");
        assert!(!diff.contains("new"), "{diff}");

        let root_hash = adapter.log(1, 1).unwrap()[0].hash.clone();
        let root_changes = adapter.commit_changes(&root_hash).unwrap();
        assert_eq!(paths(&root_changes), vec!["a.txt"]);
        assert_eq!(root_changes[0].kind, ChangeKind::Added);
    }

    #[test]
    fn commit_changes_rejects_non_hex_revision() {
        let (_temp, adapter) = init_repo();

        assert!(matches!(
            adapter.commit_changes("--output=/tmp/x"),
            Err(VcsError::Failed { .. })
        ));
    }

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
