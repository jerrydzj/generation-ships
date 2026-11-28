//! `gs run`: one voyage, printed as a log.

use std::path::PathBuf;

use sim::Sim;

use crate::render;
use crate::scenario_file;
use crate::trace::TraceWriter;

/// Options for `gs run`.
#[derive(clap::Args)]
pub struct Args {
    /// Scenario file to launch.
    #[arg(long, default_value = scenario_file::DEFAULT_PATH)]
    scenario: PathBuf,
    /// Seed that fixes every random outcome.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Stop after this many days if anyone is still alive.
    #[arg(long, default_value_t = 3650)]
    days: u64,
    /// Print a status line every this many days.
    #[arg(long, default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..))]
    every: u64,
    /// Write every tick's complete record to this JSON Lines file.
    #[arg(long)]
    trace: Option<PathBuf>,
}

/// Runs one voyage and prints its log.
pub fn run(args: &Args) -> anyhow::Result<()> {
    let scenario = scenario_file::load(&args.scenario)?;
    let mut sim = Sim::new(&scenario, args.seed)?;
    let launch = sim.world().clone();
    let mut trace = args.trace.as_deref().map(TraceWriter::create).transpose()?;

    println!("{}", render::header(&scenario, sim.world(), args.seed));
    println!("{}", render::status_line(sim.world(), None));

    while sim.world().crew.living_count() > 0 && sim.world().now.day() < args.days {
        let report = sim.step();
        for line in render::event_lines(sim.world(), &report) {
            println!("{line}");
        }
        if let Some(trace) = &mut trace {
            trace.write(&report, sim.world())?;
        }
        let now = sim.world().now;
        if now.hour_of_day() == 0 && now.day() % args.every == 0 {
            println!("{}", render::status_line(sim.world(), Some(&report)));
        }
    }

    println!("{}", render::summary(&launch, sim.world()));
    if let Some(trace) = trace {
        let path = trace.finish()?;
        eprintln!("Trace written to {}", path.display());
    }
    Ok(())
}
