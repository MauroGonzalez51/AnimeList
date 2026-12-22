# Design

## Context

Current layout under `apps/studio/src-tauri/src`: `config/mod.rs` (model, TOML load/save, home expansion, fs scope), `state.rs` (mutex-wrapped `Config` and `Arc<dyn VersionControl>`, adapter rebuild), `vcs/mod.rs` (port, types, `build` factory), `vcs/git.rs` (adapter), `commands/{config,vcs}.rs`. `save_config` orchestrates fs scope, file write, adapter rebuild and state update inline. See proposal.md for motivation.

## Goals / Non-Goals

**Goals:**
- Inward-only dependencies: `adapters` and `commands` depend on `application`, `ports` and `domain`; `application` depends on `ports` and `domain`; `domain` depends on nothing but `serde`.
- Every side effect (disk, git, Tauri scope) sits behind a port, so services run in unit tests with fakes.
- A new provider or a new feature touches one adapter plus the composition root.

**Non-Goals:**
- Splitting into separate crates or a workspace. One crate, modules only.
- Changing the IPC contract, the config file format or user-visible behavior.
- Adding features (branches, stash, other providers).
- Touching the frontend.

## Decisions

- **Layout.** `domain/{config,vcs}/` (one file per concept, re-exported from `mod.rs`), `ports/{config,vcs}/` (store and observer; version control and factory), `ports/fs_access.rs`, `application/{config_service,vcs_service}.rs`, `adapters/{toml_config_store,tauri_fs_access}.rs` and `adapters/vcs/{factory.rs,git/{cli,parse}.rs}`, `commands/*` (driving adapter), `state.rs` as composition root. Modules over crates: the app is small and a crate split adds build and visibility overhead for no current benefit.
- **`serde` stays in the domain.** `Config` and the VCS types derive `Serialize`/`Deserialize` because they are the IPC and file shapes today. A separate DTO layer would double every type for no behavior gain. Revisit if the file format and the IPC shape diverge.
- **Persistence concerns move out of `Config`.** `~` expansion/contraction and schema directory creation belong to `TomlConfigStore`, so `Config` holds plain paths. The load and save round trip stays byte-compatible with the current file.
- **`ConfigService::save`** does, in order: allow paths via `FsAccess`, persist via `ConfigStore`, notify `ConfigObserver`s, replace the in-memory config. The order matches today's `save_config`. A failure before persistence leaves memory unchanged, as it does now.
- **`ConfigObserver` over a direct `ConfigService` → `VcsService` link.** `VcsService` implements the observer and rebuilds its provider through `VcsFactory`. Alternative considered: have the command call both services. Rejected because it leaves orchestration in the transport layer.
- **`VcsFactory` port** replaces `vcs::build`. `ProviderFactory` maps `Provider::Git` to `GitCli` using `Config::store_directory()`. Adding a provider means a new enum variant, a new adapter and one match arm in the factory.
- **Async offload stays in `commands`.** `VcsService` is synchronous and exposes `provider()` and `is_available()`. Commands run the blocking call through Tauri's `spawn_blocking`, since the runtime is a transport detail and keeping it out of `application` avoids a spawner port. Alternative considered: a spawner closure or `Blocking` port injected into the service. Rejected because one helper function in `commands` does the same job.
- **`lombok-macros` kept, with one limit.** `Config` derives `New` and `Getter` (non-`Option` fields), and `AppState` derives `Getter`. The generated getter for an `Option` field calls `unwrap()` and panics on `None` (this is how the old `get_store_path` behaved), so `Config` marks those fields `#[get(skip)]` and writes `store_path()` and `store_schema_path()` by hand.
- **Boundary test.** A unit test walks `src/domain`, `src/ports` and `src/application` and fails on `tauri`, `directories`, `toml::`, `std::process` or `std::fs` imports. Cheap, and it keeps the rule enforced without a lint plugin.
- **Migration by moves.** Use `git mv` for `vcs/git.rs` and keep each step compiling and green, so each task group can land and be reviewed alone.

## Risks / Trade-offs

- [Behavior drift in save order or error text] → keep `save_config` error strings, and add service tests that assert call order with fakes.
- [Config file compatibility] → test that `TomlConfigStore` reads the current format, and that a save followed by a load returns the same `Config`.
- [More files and indirection for a small app] → accepted; limited to the four ports the app already needs. No port is added without a second implementation or a test fake that uses it.
- [`serde` in domain is not pure hexagonal] → documented decision above.
- [Large diff] → one task group per layer, each compiling and passing tests.
