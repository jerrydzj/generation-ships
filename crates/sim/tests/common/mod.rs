//! Helpers shared by the integration tests.

// Each integration test file compiles this module separately and uses only some helpers.
#![allow(dead_code)]

use sim::{Scenario, Sim, TickReport};

/// The shipped first-launch scenario.
pub fn first_launch() -> Scenario {
    toml::from_str(include_str!("../../../../scenarios/first_launch.toml"))
        .expect("the shipped scenario parses")
}

/// The first-launch scenario with every unit made perfectly reliable.
pub fn first_launch_without_failures() -> Scenario {
    let mut scenario = first_launch();
    let never = sim::foundation::units::Hours(f64::INFINITY);
    scenario.reactor.convertor_mtbf_h = never;
    scenario.scrubber.mtbf_h = never;
    scenario.oxygen_recovery.mtbf_h = never;
    scenario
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
