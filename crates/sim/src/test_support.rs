//! Helpers shared by the crate's unit tests.

use crate::simulation::scenario::Scenario;
use crate::state::world::World;

/// Asserts that `actual` is within `tolerance` of `expected`.
#[track_caller]
pub fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected} ± {tolerance}, got {actual}"
    );
}

/// The shipped first-launch scenario.
pub fn first_launch() -> Scenario {
    toml::from_str(include_str!("../../../scenarios/first_launch.toml"))
        .expect("the shipped scenario parses")
}

/// The first-launch world at launch.
pub fn launch_world() -> World {
    first_launch()
        .build()
        .expect("the shipped scenario is valid")
}
