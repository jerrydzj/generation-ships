//! Units fail at random.
//!
//! Each working unit fails this tick if its random draw falls below its hourly failure
//! probability. The draw depends only on the seed, the unit and the tick (see
//! [`crate::random`]), so a unit's luck does not depend on anything else in the ship.

use crate::change::Change;
use crate::random::{Draw, Randomness};
use crate::ship::{Ship, Subsystem, UnitRef};
use crate::time::{TICK, Tick};

/// Fails the working units whose draw this tick falls below their failure probability.
pub fn run(ship: &Ship, randomness: &Randomness, now: Tick) -> Vec<Change> {
    let mut changes = Vec::new();
    for subsystem in Subsystem::ALL {
        let bank = ship.units(subsystem);
        let probability = bank.spec.failure.probability_within(TICK);
        for (index, unit) in (0_u32..).zip(&bank.units) {
            let unit_ref = UnitRef { subsystem, index };
            if unit.is_working()
                && randomness.uniform(Draw::UnitFailure(unit_ref), now) < probability
            {
                changes.push(Change::Fail { unit: unit_ref });
            }
        }
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantity::Hours;
    use crate::ship::FailureModel;
    use crate::test_support::{assert_close, launch_world};

    #[test]
    fn failures_happen_at_the_rate_mtbf_implies() {
        let mut ship = launch_world().ship;
        ship.scrubber.units.spec.failure = FailureModel::Exponential { mtbf: Hours(100.0) };
        let randomness = Randomness::new(1);
        let scrubber_failures = (0..100_000)
            .flat_map(|tick| run(&ship, &randomness, Tick(tick)))
            .filter(|change| {
                matches!(change, Change::Fail { unit } if unit.subsystem == Subsystem::Scrubber)
            })
            .count();
        // Two units for 100,000 hours at p = 1 − e^(−1/100) per hour: about 1,990 failures,
        // with a standard deviation of about 45.
        assert_close(
            f64::from(u32::try_from(scrubber_failures).unwrap()),
            1990.0,
            200.0,
        );
    }
}
