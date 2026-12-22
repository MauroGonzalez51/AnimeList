# Proposal

## Why

The Rust backend mixes concerns. `Config` is both the domain model and the TOML persistence (`ProjectDirs`, home expansion, file I/O) and also touches Tauri's fs scope. `AppState` builds the git adapter itself. Commands reach into `AppState` mutexes and orchestrate saving, scope and adapter rebuilds. The `vcs` module holds the port, the domain types, the provider factory and the adapter wiring side by side. Adding a feature or a second provider means editing all of these, and nothing outside `vcs/git.rs` can be tested without Tauri or the real filesystem.

## What Changes

- Split `src-tauri/src` into `domain`, `ports`, `application`, `adapters`, and the existing `commands` as a thin Tauri layer. Dependencies point inward only.
- Pure domain: `Config`, `VcsConfig`, `Provider`, VCS value types and `VcsError`. No `tauri`, `directories`, `toml` or process code.
- New ports: `ConfigStore` (load/save), `FsAccess` (allow a path for the frontend), `VersionControl` (moved), `VcsFactory` (build a provider from config), `ConfigObserver` (react to saved config).
- New application services: `ConfigService` (get, save with scope, persist and notify) and `VcsService` (holds the current provider, maps "disabled" to `VcsError::Disabled`, async offload).
- Adapters: `TomlConfigStore` (path resolution, `~` expansion and contraction, schema directory creation), `TauriFsAccess`, `GitCli` and `ProviderFactory` grouped under `adapters/vcs/`.
- `AppState` becomes the composition root: constructs adapters and services, nothing else.
- Tests for services use in-memory fakes. A test fails the build if `domain` or `application` imports `tauri`, `directories`, `toml` or `std::process`.
- No behavior change: same Tauri command names and payloads, same `config.toml` format and location, same errors.

## Capabilities

### New Capabilities

### Modified Capabilities

This is an internal refactor with no spec-level change, so the change sets `skip_specs: true`.

## Impact

- `apps/studio/src-tauri/src`: all of `config`, `state`, `vcs`, `commands`, `lib.rs`. File moves with `git mv` where possible so history follows.
- No new crates expected. No frontend change.
- Existing tests keep passing, relocated with their code.
