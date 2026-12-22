# vcs-panel Specification

## Purpose
Lets users version the AnimeList store from inside Studio, with a source control panel backed by a pluggable VCS provider.

## Requirements

### Requirement: Config gating
The config SHALL support `vcs.enabled` (default `true`) and `vcs.provider` (default `"git"`). An existing config without a `[vcs]` section MUST still load. An unknown provider MUST fail config loading with an error naming the value. The sidebar entry SHALL be shown only when `vcs.enabled` is `true` and `store_path` is inside a repository of the configured provider.

#### Scenario: Enabled by default
- **WHEN** the config has no `[vcs]` section and `store_path` is inside a git repository
- **THEN** the sidebar shows a Source Control entry

#### Scenario: Disabled
- **WHEN** `vcs.enabled = false`
- **THEN** the sidebar has no Source Control entry

#### Scenario: Store outside a repository
- **WHEN** `vcs.enabled = true` and `store_path` is not inside a repository, or git is missing
- **THEN** the sidebar has no Source Control entry

#### Scenario: Unknown provider
- **WHEN** `vcs.provider = "svn"`
- **THEN** config loading fails with an error that names `svn`

### Requirement: Repository resolution
The panel SHALL operate on the repository containing the directory of `store_path`.

#### Scenario: Store inside a repository
- **WHEN** `store_path` is inside a git repository
- **THEN** the panel operates on that repository's root

#### Scenario: Store outside a repository
- **WHEN** `store_path` is not inside a repository
- **THEN** the panel shows a notice and offers no operations

#### Scenario: Git unavailable
- **WHEN** `git` is not on `PATH`
- **THEN** the panel shows a notice that git is missing

### Requirement: Changes
The panel SHALL list changed files in separate staged and unstaged groups, with the current branch name. It SHALL show the diff of a selected file.

#### Scenario: Modified store
- **WHEN** `AnimeList.yaml` has uncommitted edits
- **THEN** it appears under unstaged changes, and selecting it shows its diff

### Requirement: Stage, unstage, discard
The panel SHALL stage, unstage, and discard changes per file. Discard MUST require confirmation.

#### Scenario: Stage a file
- **WHEN** the user stages an unstaged file
- **THEN** it moves to the staged group

#### Scenario: Discard declined
- **WHEN** the user cancels the discard confirmation
- **THEN** the file is left untouched

### Requirement: Commit
The panel SHALL create a commit from staged changes with a user-provided message. An empty message or an empty staged group MUST block the commit.

#### Scenario: Commit
- **WHEN** the user commits with a message and staged changes
- **THEN** a commit is created and the staged group is empty

### Requirement: Push and pull
The panel SHALL run push and pull against the current branch's upstream. Operations MUST NOT block on interactive prompts, and failures MUST show git's error message.

#### Scenario: Credentials required
- **WHEN** git needs an interactive credential prompt
- **THEN** the operation fails with git's message instead of hanging

### Requirement: History
The panel SHALL list commits of the current branch, newest first, with short hash, message, author, date, and ref badges. It SHALL load more on demand. Selecting a commit SHALL show its changed files and per-file diffs.

#### Scenario: Load more
- **WHEN** the user scrolls to the end of the loaded commits
- **THEN** the next page of older commits is appended

#### Scenario: Inspect a commit
- **WHEN** the user selects a commit
- **THEN** its changed files are listed and selecting one shows its diff

### Requirement: Provider abstraction
All VCS operations SHALL go through a provider-agnostic port; the panel MUST NOT depend on git-specific output.

#### Scenario: Provider selection
- **WHEN** the app starts with `vcs.enabled = true`
- **THEN** the adapter matching `vcs.provider` is used
