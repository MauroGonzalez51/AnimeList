# AnimeList CLI

Command line interface for AnimeList. The binary is called `animelist`. It is the main entry point of the project, and AnimeList Studio runs as one of its subcommands.

## Commands

| Command | What it does |
| --- | --- |
| `animelist studio` | Opens AnimeList Studio, the desktop GUI. |
| `animelist --help` | Lists every command. |
| `animelist --version` | Prints the version. |

## Requirements

- [Rust](https://rustup.rs/) 1.90 or newer (`cargo`)
- [Node.js](https://nodejs.org/) and [pnpm](https://pnpm.io/), to generate the Studio frontend
- The [Tauri system dependencies](https://v2.tauri.app/start/prerequisites/) for your platform (on Linux, `webkit2gtk` and friends)

## Build

The CLI links Studio as a library, so the Studio frontend must exist before Cargo compiles it. Tauri embeds `apps/studio/.output/public` into the binary.

From the repository root:

```sh
pnpm install
pnpm --filter @animelist/apps-studio generate
cargo build --release -p cli
```

The binary is `target/release/animelist`.

To install it into `~/.cargo/bin`:

```sh
cargo install --path apps/cli
```

### Build without Studio

The `studio` feature is on by default. Turn it off for a small build that needs no Tauri, no webkit and no frontend:

```sh
cargo build --release -p cli --no-default-features
```

In that build, `animelist studio` exits with an error saying the build does not include Studio.

## Development

```sh
cargo run -p cli -- --help
cargo run -p cli -- studio
cargo check -p cli --no-default-features
```

The `studio` feature enables Tauri's `custom-protocol`, so `animelist studio` always shows the embedded frontend and never the dev server. To work on the Studio UI with hot reload, run Tauri from `apps/studio` instead.

## Architecture

The CLI separates input handling, contracts and implementations, so a new command or a new backend does not touch the rest.

```
src/
├── main.rs        # binary entry point
├── lib.rs
├── cli/           # clap parsing, dispatch, composition root
│   ├── parser.rs  # Cli and Commands
│   ├── run.rs     # run, production_deps, dispatch
│   ├── deps.rs    # Deps: the collaborators handlers receive
│   └── commands/  # one handler per command
├── ports/         # traits the commands need from outside
└── adapters/      # implementations of the ports
```

`ports` never imports `clap` or `cli`. `cli::run::production_deps` is the only place that builds real adapters.

### Adding a command

1. Add a variant to `Commands` in `src/cli/parser.rs`.
2. Add a handler in `src/cli/commands/` that receives `&Deps`.
3. Add a match arm in `dispatch` in `src/cli/run.rs`.
4. If the command needs something external, add a trait in `src/ports/`, an adapter in `src/adapters/`, and a field on `Deps` built in `production_deps`.
