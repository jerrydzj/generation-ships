//! Helpers shared by the integration tests.

// Each integration test file compiles this module separately and uses only some helpers.
#![allow(dead_code)]

use sim::{Scenario, Sim, TickReport};

/// The game's shipped scenario. Tests of invariants run it, because invariants must hold
/// for the ship people actually fly.
pub fn first_launch() -> Scenario {
    toml::from_str(include_str!("../../../../scenarios/first_launch.toml"))
        .expect("the shipped scenario parses")
}

/// The test ship: the slice 1 ship with hardware that never fails. Tests with
/// hand-calculated answers run it, so tuning the game's scenario cannot break them.
pub fn no_failures() -> Scenario {
    toml::from_str(include_str!("../scenarios/no_failures.toml")).expect("the test ship parses")
}

/// Runs `scenario` with `seed` until everyone dies or `max_days` pass, returning every report.
pub fn run_voyage(scenario: &Scenario, seed: u64, max_days: u64) -> (Sim, Vec<TickReport>) {
    let mut sim = Sim::new(scenario, seed).expect("valid scenario");
    let mut reports = Vec::new();
    while sim.world().crew.living_count() > 0 && sim.world().now.day() < max_days {
        reports.push(sim.step());
    }
    (sim, reports)
}
