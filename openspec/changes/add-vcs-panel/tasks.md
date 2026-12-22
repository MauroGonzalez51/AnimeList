# Tasks

## 1. Config

- [x] 1.1 Add `VcsConfig` (`enabled`, `provider` enum) with serde defaults to `Config`; verify with unit tests: old config loads, defaults apply, unknown provider errors naming the value
- [x] 1.2 Expose `vcs` through `get_config`/`save_config` and the frontend config type; verify round-trip in a test

## 2. Port and git adapter

- [x] 2.1 Define `VersionControl` port and domain types (`Change`, `Commit`, errors) in `src-tauri/src/vcs/`; verify `cargo build` passes
- [x] 2.2 Implement `GitCli` base: git detection, repo root resolution, hardened env; verify tests against a temp repo for found, not-a-repo, and git-missing cases
- [x] 2.3 Implement `status` and `diff`; verify tests against a temp repo with staged, unstaged, and untracked files
- [x] 2.4 Implement `stage`, `unstage`, `discard`, `commit`; verify tests, including empty-message and nothing-staged rejection
- [x] 2.5 Implement `push` and `pull` with `GIT_TERMINAL_PROMPT=0`; verify tests using a local bare remote, and that a credential-requiring remote fails instead of hanging
- [x] 2.6 Implement `log` (paged), `commit_changes`, `commit_diff`; verify tests for ordering, pagination, parents, and refs

## 3. Tauri wiring

- [x] 3.1 Build the adapter from config in `AppState`, rebuild on `save_config`; verify disabled config yields no adapter
- [x] 3.2 Add async commands for every port operation and register them in `lib.rs`; verify `moon run studio:cargo -- build` passes and commands appear in the invoke handler

## 4. Frontend

- [x] 4.1 Add VCS store/composable wrapping the commands; verify typecheck passes
- [ ] 4.2 Add sidebar entry gated by `vcs.enabled` and `vcs_available`; verify it is shown for a store inside a repo and hidden when disabled or outside a repo
- [ ] 4.3 Build Changes UI: staged/unstaged groups, branch, diff view, stage/unstage/discard with confirmation, commit box; verify manually against a scratch repo
- [ ] 4.4 Build History UI: paged commit list with ref badges, commit detail with files and diffs; verify manually, including load-more
- [ ] 4.5 Add notices for missing git and store outside a repo, plus i18n strings; verify both states manually
- [ ] 4.6 Add push/pull buttons with error display; verify against a local remote
