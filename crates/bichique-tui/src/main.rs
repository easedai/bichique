mod app;
mod cli;
mod ui;

use anyhow::Context;
use bichique_runner::DemoApproval;
use clap::Parser;
use tracing_subscriber::EnvFilter;

use crate::app::App;
use crate::cli::{Cli, Command};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    match Cli::parse().command {
        Some(Command::Runner) => {
            init_tracing();
            bichique_runner::run_demo_cli().await
        }
        None => run_tui().await,
    }
}

async fn run_tui() -> anyhow::Result<()> {
    let handle = bichique_runner::start_demo(DemoApproval::AskForEcho);
    let mut app = App::new(handle);
    let mut terminal = ratatui::init();
    let result = app.run(&mut terminal).await;
    ratatui::restore();
    result.context("TUI event loop failed")
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_env("BICHIQUE_LOG").unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .init();
}
