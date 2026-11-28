//! Scenarios that cannot describe a real voyage are rejected with a precise message.
//!
//! Each test breaks one field of the test ship, a valid scenario that never changes.

mod common;

use sim::state::ship::Subsystem;
use sim::state::world::World;
use sim::{Scenario, ScenarioError};

fn field_of(error: Result<World, ScenarioError>) -> String {
    error.expect_err("the scenario should be rejected").field
}

#[test]
fn the_test_ship_is_valid() {
    assert!(common::no_failures().build().is_ok());
}

#[test]
fn a_cabin_needs_a_positive_volume() {
    let mut scenario = common::no_failures();
    scenario.cabin.volume_m3 = sim::foundation::quantities::CubicMeters(0.0);
    assert_eq!(field_of(scenario.build()), "cabin.volume_m3");
}

#[test]
fn a_cabin_needs_a_finite_volume_and_temperature() {
    let mut scenario = common::no_failures();
    scenario.cabin.volume_m3 = sim::foundation::quantities::CubicMeters(f64::INFINITY);
    assert_eq!(field_of(scenario.build()), "cabin.volume_m3");
    let mut scenario = common::no_failures();
    scenario.cabin.temperature_k = sim::foundation::quantities::Kelvin(f64::INFINITY);
    assert_eq!(field_of(scenario.build()), "cabin.temperature_k");
}

#[test]
fn nobody_can_be_assigned_to_the_sealed_reactor() {
    let mut scenario = common::no_failures();
    scenario.crew.members[0].assignment = Some(Subsystem::Reactor);
    assert_eq!(field_of(scenario.build()), "crew.members[0].assignment");
}

#[test]
fn an_assignment_needs_a_proficiency() {
    let mut scenario = common::no_failures();
    scenario.crew.members[0]
        .proficiency
        .remove(&Subsystem::Scrubber);
    assert_eq!(field_of(scenario.build()), "crew.members[0].proficiency");
}

#[test]
fn names_must_be_unique() {
    let mut scenario = common::no_failures();
    scenario.crew.members[1].name = scenario.crew.members[0].name.clone();
    assert_eq!(field_of(scenario.build()), "crew.members[1].name");
}

#[test]
fn unknown_fields_and_out_of_range_proficiencies_fail_to_parse() {
    let text = include_str!("scenarios/no_failures.toml");
    let typo = text.replace("units = 2", "unit = 2");
    assert!(toml::from_str::<Scenario>(&typo).is_err());
    let too_good = text.replace("scrubber = 0.9", "scrubber = 1.9");
    assert!(toml::from_str::<Scenario>(&too_good).is_err());
}
