# Design

## Context

Backend: Tauri commands in `src-tauri/src/commands`, `Config` (TOML) in `config/mod.rs`, state in `state.rs`. Frontend: Nuxt, sidebar in `app/layouts/sidebar.vue`. See proposal.md for motivation.

## Goals / Non-Goals

**Goals:** hexagonal split (port + git adapter); no auth code; non-blocking UI.

**Non-Goals:** branches, merge/rebase, stash, conflict resolution, hunk/line staging, amend, remotes/tags, clone/init, multi-repo, lane drawing in the graph. History shows dots and a line only; parents are returned so lanes can come later.

## Decisions

- **System `git` binary over `git2`.** Reuses the user's SSH keys and credential helpers. VS Code's git extension does the same. Cost: git must be installed; surfaced as a notice.
- **Port `VersionControl`** in `src-tauri/src/vcs/`: `status`, `diff`, `stage`, `unstage`, `discard`, `commit`, `push`, `pull`, `log(page)`, `commit_changes`, `commit_diff`. Returns domain types (`Change`, `Commit` with parents and refs), not raw git output. Staging stays in the port as an optional capability so index-less providers can fit later.
- **Adapter `GitCli`** is the only code that knows git flags. Uses `std::process::Command` with argument lists (no shell), `current_dir(repo)`, `GIT_PAGER=cat`, `LC_ALL=C`, and `GIT_TERMINAL_PROMPT=0`. Parses `status --porcelain=v2 -z --branch` and `log --topo-order -z --format=...` (hash, parents, author, date, subject, refs). Pagination via `-n`/`--skip`.
- **Repo root** from `git rev-parse --show-toplevel` run in the `store_path` directory.
- **Config:** `Config` gains `vcs: VcsConfig` with `#[serde(default)]`; `provider` is an enum `Provider { Git }`, so unknown values fail on deserialize. `AppState` builds the adapter once from config as `Option<Box<dyn VersionControl>>`; saving config rebuilds it.
- **Async:** commands are `async` and run git via `tokio::task::spawn_blocking` (or Tauri's async runtime) so push/pull never block the UI thread.
- **Frontend:** sidebar entry shown only when `vcs.enabled` and the adapter reports the store is inside a repository (`vcs_available`); one page with Changes and History sections; state in a Pinia store like the existing ones.

## Risks / Trade-offs

- Port shaped around one provider → keep it to "changes"; revisit when a second provider appears.
- `git` output differences across versions → use only stable porcelain formats.
- Discard is destructive → confirmation in UI; adapter never runs it implicitly.
- Non-fast-forward pulls make history look linear → accepted for v1.
