//! Matter is never created or destroyed, in any tick of a full voyage.

mod common;

use sim::Sim;

#[test]
fn every_tick_of_a_voyage_passes_the_conservation_audit() {
    let scenario = common::first_launch();
    for seed in 1..=5 {
        let mut sim = Sim::new(&scenario, seed).expect("valid scenario");
        while sim.world().crew.living_count() > 0 && sim.world().now.day() < 400 {
            sim.step();
            assert_eq!(
                sim.world().audit(),
                Ok(()),
                "seed {seed}, {}",
                sim.world().now
            );
        }
    }
}
