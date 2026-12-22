use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "animelist", version, about = "AnimeList CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Open AnimeList Studio
    Studio {
        #[command(subcommand)]
        command: Option<StudioCommands>,
    },
}

#[derive(Debug, Subcommand)]
pub enum StudioCommands {
    /// Install the .desktop entry and icon under the user data directory
    Setup(SetupArgs),
}

#[derive(Debug, Args)]
pub struct SetupArgs {
    /// Path of the .desktop file (default: <data dir>/applications/animelist.desktop)
    #[arg(long, value_name = "PATH")]
    pub desktop: Option<PathBuf>,
    /// Path of the icon file (default: <data dir>/icons/hicolor/512x512/apps/animelist.png)
    #[arg(long, value_name = "PATH")]
    pub icon: Option<PathBuf>,
    /// Overwrite files whose content differs
    #[arg(long)]
    pub force: bool,
    /// Print what would be written without writing
    #[arg(long)]
    pub dry_run: bool,
}
