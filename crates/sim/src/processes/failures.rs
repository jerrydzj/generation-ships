//! Units fail at random.
//!
//! A working unit fails with a constant hourly probability, so its lifetime follows an
//! exponential distribution with mean equal to its MTBF. Each working unit fails this tick
//! if its random draw falls below that probability. The draw depends only on the seed,
//! the unit and the tick (see [`crate::random`]), so a unit's luck does not depend on
//! anything else in the ship.

use crate::change::Change;
use crate::quantity::Hours;
use crate::random::{Draw, Randomness};
use crate::ship::{Ship, Subsystem, UnitRef};
use crate::time::{TICK, Tick};

/// Fails the working units whose draw this tick falls below their failure probability.
pub fn run(ship: &Ship, randomness: &Randomness, now: Tick) -> Vec<Change> {
    let mut changes = Vec::new();
    for subsystem in Subsystem::ALL {
        let bank = ship.units(subsystem);
        let probability = failure_probability(bank.spec.mtbf, TICK);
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

/// The probability that a working unit with mean time between failures `mtbf` fails
/// within `duration`: 1 − e^(−duration / MTBF).
fn failure_probability(mtbf: Hours, duration: Hours) -> f64 {
    1.0 - (-(duration / mtbf)).exp()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{assert_close, launch_world};

    #[test]
    fn hourly_failure_probability_follows_from_mtbf() {
        assert_close(
            failure_probability(Hours(8760.0), Hours(1.0)),
            1.0 / 8760.0,
            1e-8,
        );
        assert_close(
            failure_probability(Hours(f64::INFINITY), Hours(1.0)),
            0.0,
            0.0,
        );
    }

    #[test]
    fn failures_happen_at_the_rate_mtbf_implies() {
        let mut ship = launch_world().ship;
        ship.scrubber.units.spec.mtbf = Hours(100.0);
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
