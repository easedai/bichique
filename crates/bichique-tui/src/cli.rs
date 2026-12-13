use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "bichique",
    version,
    about = "AI coding harness for developer teams"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Run the embedded demo session and print JSONL events.
    Runner,
}
