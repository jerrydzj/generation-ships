//! Units fail at random.
//!
//! A working unit fails with a constant hourly probability, so its lifetime follows an
//! exponential distribution with mean equal to its mean time between failures (MTBF).
//! Real hardware fails more often when new (manufacturing defects) and when old (wear). A
//! constant rate models the long middle period between those, and it is the assumption
//! NASA uses to plan ISS spare parts.
//!
//! Each working unit fails this tick if its random draw falls below that probability. The
//! draw depends only on the seed, the unit and the tick (see
//! [`crate::foundation::random`]), so a unit's luck does not depend on anything else in
//! the ship.

use crate::foundation::random::{Decision, Randomness};
use crate::foundation::time::{TICK, Tick};
use crate::foundation::units::Hours;
use crate::state::change::Change;
use crate::state::ship::{Ship, Subsystem, UnitRef};

/// Fails the working units whose draw this tick falls below their failure probability.
pub fn run(ship: &Ship, randomness: &Randomness, now: Tick) -> Vec<Change> {
    let mut changes = Vec::new();
    for subsystem in Subsystem::ALL {
        let bank = ship.units(subsystem);
        let probability = failure_probability(bank.spec.mtbf, TICK);
        for (index, unit) in (0_u32..).zip(&bank.units) {
            let unit_ref = UnitRef { subsystem, index };
            let draw = || randomness.uniform(Decision::UnitFailure, subject(unit_ref), now);
            if unit.is_working() && draw() < probability {
                changes.push(Change::Fail { unit: unit_ref });
            }
        }
    }
    changes
}

/// The number that identifies `unit` among the random draws for unit failures.
fn subject(unit: UnitRef) -> u64 {
    ((unit.subsystem as u64) << 32) | u64::from(unit.index)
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
