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

/// Checkpoints, save files and agent benchmarks all need the world to be plain data.
/// This fails to compile or run if someone adds state that cannot be serialized.
#[test]
fn the_world_is_plain_serializable_data() {
    let (sim, _) = common::run_voyage(&common::first_launch(), 7, 30);
    let world = sim.world();
    let json = serde_json::to_value(world).expect("the world serializes");
    assert_eq!(json["now"], 30 * 24);
    assert_eq!(
        json["crew"]["members"][0]["name"],
        world.crew.members[0].name
    );
}
