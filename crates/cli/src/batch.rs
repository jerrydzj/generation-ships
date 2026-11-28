//! `gs batch`: many seeds of one scenario, summarized.
//!
//! Each seed is an independent voyage, so the seeds are split across CPU cores. Results
//! are sorted by seed before printing, so the output does not depend on thread timing.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::thread;

use sim::laws::biology::CauseOfDeath;
use sim::state::change::Event;
use sim::state::crew::Vital;
use sim::{Scenario, Sim};

use crate::scenario_file;

/// Options for `gs batch`.
#[derive(clap::Args)]
pub struct Args {
    /// Scenario file to launch.
    #[arg(long, default_value = scenario_file::DEFAULT_PATH)]
    scenario: PathBuf,
    /// How many voyages to run.
    #[arg(long, default_value_t = 1000, value_parser = clap::value_parser!(u64).range(1..))]
    seeds: u64,
    /// Seed of the first voyage; the others follow consecutively.
    #[arg(long, default_value_t = 1)]
    first_seed: u64,
    /// Stop each voyage after this many days if anyone is still alive.
    #[arg(long, default_value_t = 3650)]
    days: u64,
}

/// How one voyage ended.
struct Outcome {
    seed: u64,
    /// The day the ship was lost, or `None` if someone was still alive at the end.
    day_lost: Option<u64>,
    deaths: Vec<CauseOfDeath>,
    unit_failures: usize,
}

/// Runs the voyages and prints the summary.
pub fn run(args: &Args) -> anyhow::Result<()> {
    let scenario = scenario_file::load(&args.scenario)?;
    Sim::new(&scenario, args.first_seed)?; // Fail early, once, if the scenario is invalid.

    let seeds: Vec<u64> = (args.first_seed..args.first_seed + args.seeds).collect();
    let threads = thread::available_parallelism().map_or(1, usize::from);
    let chunk = seeds.len().div_ceil(threads);
    let mut outcomes: Vec<Outcome> = thread::scope(|scope| {
        let workers: Vec<_> = seeds
            .chunks(chunk)
            .map(|chunk| {
                let scenario = &scenario;
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|&seed| voyage(scenario, seed, args.days))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("a voyage thread panicked"))
            .collect()
    });
    outcomes.sort_by_key(|outcome| outcome.seed);

    print!("{}", summarize(&scenario, args, &outcomes));
    Ok(())
}

fn voyage(scenario: &Scenario, seed: u64, max_days: u64) -> Outcome {
    let mut sim = Sim::new(scenario, seed).expect("scenario was validated before the batch");
    let mut unit_failures = 0;
    let mut day_lost = None;
    while sim.world().crew.living_count() > 0 && sim.world().now.day() < max_days {
        let report = sim.step();
        unit_failures += report
            .events
            .iter()
            .filter(|event| matches!(event, Event::UnitFailed { .. }))
            .count();
        if report.events.contains(&Event::ShipLost) {
            day_lost = Some(report.tick.day());
        }
    }
    let deaths = sim
        .world()
        .crew
        .members
        .iter()
        .filter_map(|person| match person.body.vital {
            Vital::Dead { cause, .. } => Some(cause),
            Vital::Alive => None,
        })
        .collect();
    Outcome {
        seed,
        day_lost,
        deaths,
        unit_failures,
    }
}

/// The `--scenario` flag a replay needs, or nothing for the default scenario.
fn scenario_flag(args: &Args) -> String {
    if args.scenario == Path::new(scenario_file::DEFAULT_PATH) {
        String::new()
    } else {
        format!(" --scenario {}", args.scenario.display())
    }
}

fn summarize(scenario: &Scenario, args: &Args, outcomes: &[Outcome]) -> String {
    let mut out = String::new();
    let last_seed = args.first_seed + args.seeds - 1;
    let _ = writeln!(
        out,
        "{} voyages of \"{}\", seeds {}–{last_seed}, up to {} days each.\n",
        outcomes.len(),
        scenario.name,
        args.first_seed,
        args.days
    );

    let mut lost: Vec<(u64, u64)> = outcomes
        .iter()
        .filter_map(|outcome| outcome.day_lost.map(|day| (day, outcome.seed)))
        .collect();
    lost.sort_unstable();
    let _ = writeln!(out, "Ship lost:      {} of {}", lost.len(), outcomes.len());
    if let (Some(&(first, first_seed)), Some(&(last, _))) = (lost.first(), lost.last()) {
        let percentile = |p: usize| lost[(lost.len() - 1) * p / 100].0;
        let _ = writeln!(
            out,
            "Day lost:       earliest {first} · 10th percentile {} · median {} · 90th percentile {} · latest {last}",
            percentile(10),
            percentile(50),
            percentile(90),
        );
        let _ = writeln!(
            out,
            "Earliest loss:  seed {first_seed}, day {first}. Replay it with `cargo gs run --seed {first_seed}{}`.",
            scenario_flag(args)
        );
    }

    let mut causes: BTreeMap<CauseOfDeath, usize> = BTreeMap::new();
    for cause in outcomes.iter().flat_map(|outcome| &outcome.deaths) {
        *causes.entry(*cause).or_insert(0) += 1;
    }
    let causes: Vec<String> = causes
        .iter()
        .map(|(cause, count)| format!("{count} × {cause}"))
        .collect();
    let _ = writeln!(
        out,
        "Deaths:         {}",
        if causes.is_empty() {
            "none".to_owned()
        } else {
            causes.join(", ")
        }
    );

    let failures: Vec<usize> = outcomes
        .iter()
        .map(|outcome| outcome.unit_failures)
        .collect();
    let mean = failures.iter().sum::<usize>() as f64 / failures.len() as f64;
    let _ = writeln!(
        out,
        "Unit failures:  {mean:.1} per voyage on average, {} at most",
        failures.iter().max().copied().unwrap_or(0)
    );
    out
}
