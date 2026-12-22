use clap::Parser;

use crate::adapters::studio::production_studio;
use crate::cli::commands;
use crate::cli::deps::Deps;
use crate::cli::parser::{Cli, Commands};

pub fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let deps = production_deps();
    dispatch(cli.command, &deps)
}

fn production_deps() -> Deps {
    Deps {
        studio: production_studio(),
    }
}

fn dispatch(command: Commands, deps: &Deps) -> anyhow::Result<()> {
    match command {
        Commands::Studio { command } => commands::studio::handle(command, deps),
    }
}
