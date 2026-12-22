# Tasks

## 1. Domain

- [x] 1.1 Move `Config`, `VcsConfig`, `Provider` to `domain/config.rs` with no `directories`, `tauri` or file I/O; keep the existing config unit tests; verify `cargo test` passes
- [x] 1.2 Move VCS value types and `VcsError` to `domain/vcs.rs`; verify `cargo build` passes and the JSON shape is unchanged via a serialization test per type

## 2. Ports

- [x] 2.1 Add `ports/` with `ConfigStore`, `FsAccess`, `ConfigObserver`, `VcsFactory`, and move `VersionControl` there; verify `cargo build` passes
- [x] 2.2 Add in-memory fakes for the ports under a `#[cfg(test)]` module for reuse by service tests; verify they compile in `cargo test`

## 3. Adapters

- [x] 3.1 Implement `TomlConfigStore` with config path resolution, `~` expansion/contraction and schema directory creation; verify tests: reads the current file format, save then load round-trips, missing file yields defaults
- [x] 3.2 Implement `TauriFsAccess` over the fs scope; verify `cargo build` passes
- [x] 3.3 Move `GitCli` to `adapters/vcs/git/` (CLI runner and output parsers in separate files) with `git mv` and add `ProviderFactory` in `adapters/vcs/factory.rs`; verify the existing git tests pass unchanged and a factory test returns an adapter for `Provider::Git`

## 4. Application services

- [x] 4.1 Implement `ConfigService` with get and save (allow paths, persist, notify observers, replace state); verify tests with fakes assert call order and that a persist failure leaves state unchanged
- [x] 4.2 Implement `VcsService` as `ConfigObserver` exposing the provider and availability; verify tests: disabled config yields `VcsError::Disabled`, config change rebuilds the provider, `is_available` is false when disabled
- [x] 4.3 Add the boundary test that fails on `tauri`, `directories`, `toml::`, `std::process` or `std::fs` imports in `domain`, `ports` and `application`; verify it passes, and fails when a forbidden import is added temporarily

## 5. Composition and commands

- [x] 5.1 Rewrite `AppState` as the composition root wiring adapters, services and observers; verify `moon run studio:cargo -- build` passes
- [x] 5.2 Reduce `commands/config.rs` and `commands/vcs.rs` to thin calls into the services, keeping command names, arguments and error strings; verify the invoke handler list is unchanged and `vue-tsc` still passes without frontend edits
- [x] 5.3 Remove the old `config::Config::save/new`, `vcs::build` and dead code; verify `cargo clippy` reports no new warnings and `cargo test` passes

## 6. Documentation

- [x] 6.1 Document the layers and dependency rule in `apps/studio/src-tauri/README.md` with a short "add a provider" recipe; verify every path and symbol named in the README exists with `grep`
