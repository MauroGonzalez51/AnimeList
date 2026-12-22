use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "animelist", version, about = "AnimeList CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Open AnimeList Studio
    Studio,
}
