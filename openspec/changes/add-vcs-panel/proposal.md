# Proposal

## Why

`AnimeList.yaml` changes on every edit, but versioning it means leaving Studio for a terminal or another editor. A built-in source control panel closes that loop.

## What Changes

- New sidebar entry, shown only when the store is inside a repository, opening a Source Control page, modeled on VS Code's: changes, diff, stage/unstage/discard, commit, push/pull, current branch, and commit history.
- New `[vcs]` config section: `enabled` (default `true`) and `provider` (default `"git"`).
- Backend talks to git through a provider port. The only provider, `git`, runs the system `git` binary, so auth is whatever the user already configured.
- The repo is the one containing `store_path`.

## Capabilities

### New Capabilities
- `vcs-panel`: config-gated source control panel for the store's repository.

### Modified Capabilities

## Impact

- `apps/studio/src-tauri`: `config` (new `vcs` section), new `vcs` port and `git` adapter, new Tauri commands. No new crates expected.
- `apps/studio/app`: sidebar entry, new page, composable/store for VCS state, i18n strings.
- Runtime requirement: `git` on `PATH` when `vcs.enabled = true`.
