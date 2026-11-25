//! `gs`: the command-line shell around the generation ship simulation.
//!
//! The shell does everything the core refuses to do: parse arguments, read scenario
//! files, print, and write traces. It contains no simulation logic, so any other frontend
//! can replace it without changing a single rule of the simulation.

mod batch;
mod render;
mod run;
mod scenario_file;
mod trace;

use clap::{Parser, Subcommand};

/// Run generation ship voyages from the terminal.
#[derive(Parser)]
#[command(name = "gs", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run one voyage and print its log.
    Run(run::Args),
    /// Run many seeds and summarize how long the ship lasts.
    Batch(batch::Args),
}

fn main() -> anyhow::Result<()> {
    match Cli::parse().command {
        Command::Run(args) => run::run(&args),
        Command::Batch(args) => batch::run(&args),
    }
}
