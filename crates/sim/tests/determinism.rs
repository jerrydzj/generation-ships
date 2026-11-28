//! The same scenario and seed must always produce the same voyage.

mod common;

use sim::state::change::Event;

#[test]
fn same_seed_gives_identical_voyages() {
    let scenario = common::first_launch();
    let (_, first) = common::run_voyage(&scenario, 42, 400);
    let (_, second) = common::run_voyage(&scenario, 42, 400);
    assert_eq!(first, second);
}

#[test]
fn different_seeds_give_different_failures() {
    let scenario = common::first_launch();
    let failures = |seed| {
        let (_, reports) = common::run_voyage(&scenario, seed, 400);
        reports
            .into_iter()
            .flat_map(|report| {
                report
                    .events
                    .into_iter()
                    .filter(|event| matches!(event, Event::UnitFailed { .. }))
                    .map(move |event| (report.tick, event))
            })
            .collect::<Vec<_>>()
    };
    assert_ne!(failures(1), failures(2));
}
