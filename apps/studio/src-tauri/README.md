# AnimeList Studio backend

Rust backend of the Tauri app, split in layers. Dependencies point inward only.

```
commands ─┐
adapters ─┼─> application ─> ports ─> domain
state    ─┘
```

| Layer | Path | Holds | May import |
| --- | --- | --- | --- |
| domain | `src/domain` | `Config`, VCS value types, `VcsError` | `serde`, `std` (no I/O) |
| ports | `src/ports` | traits the app needs: `ConfigStore`, `FsAccess`, `ConfigObserver`, `VersionControl`, `VcsFactory` | `domain` |
| application | `src/application` | `ConfigService`, `VcsService`: use cases | `domain`, `ports` |
| adapters | `src/adapters` | `TomlConfigStore`, `TauriFsAccess`, `vcs/git` (`GitCli`), `vcs/factory` (`ProviderFactory`) | everything |
| commands | `src/commands` | thin Tauri command wrappers | `application`, `domain` |
| composition | `src/state.rs` | `AppState`: builds adapters and services | everything |

`tests/architecture.rs` fails `cargo test` when `domain`, `ports` or `application` import `tauri`, `directories`, `toml::`, `std::process` or `std::fs`.

Service tests use the in-memory fakes in `src/ports/fakes.rs`.

## Add a VCS provider

1. Add a variant to `Provider` in `src/domain/config.rs`.
2. Implement `VersionControl` in a new folder next to `src/adapters/vcs/git/`, and register it in `src/adapters/vcs/mod.rs`.
3. Add the match arm in `ProviderFactory::build` (`src/adapters/vcs/factory.rs`).
4. Add the provider name to the frontend config schema (`app/lib/tauri/index.ts`).

Nothing in `application`, `ports` or `commands` changes.

## Add a command

1. Add the use case to a service in `src/application`, behind existing ports.
2. Add a thin `#[tauri::command]` in `src/commands` and register it in `src/lib.rs`.
3. Add the matching schema to `app/lib/tauri`.
