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

use crate::foundation::quantities::Hours;
use crate::foundation::random::{Decision, Randomness};
use crate::foundation::time::{TICK, Tick};
use crate::state::change::Change;
use crate::state::ship::{Ship, Subsystem, UnitRef};

/// Fails the working units whose draw this tick falls below their failure probability.
pub fn run(ship: &Ship, randomness: &Randomness, now: Tick) -> Vec<Change> {
    let mut changes = Vec::new();
    for subsystem in Subsystem::ALL {
        let bank = ship.bank(subsystem);
        let probability = failure_probability(bank.spec.mtbf, TICK);
        for (index, unit) in (0_u32..).zip(&bank.units) {
            if !unit.is_working() {
                continue;
            }
            let unit_ref = UnitRef { subsystem, index };
            let draw = randomness.uniform(Decision::UnitFailure, subject(unit_ref), now);
            if draw < probability {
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
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::state::fixtures;

    /// The slice 1 ship with only its two scrubber units, which fail every `mtbf` on average.
    fn scrubbers_only(mtbf: Hours) -> Ship {
        let mut ship = fixtures::ship();
        ship.reactor.bank.units.clear();
        ship.oxygen_recovery.bank.units.clear();
        ship.scrubber.bank.spec.mtbf = mtbf;
        ship
    }

    #[test]
    fn hourly_failure_probability_follows_from_mtbf() {
        // For a one-year MTBF, 1 − e^(−1/8760) ≈ 1/8760.
        let hourly = failure_probability(Hours(8760.0), Hours(1.0));
        assert_abs_diff_eq!(hourly, 1.0 / 8760.0, epsilon = 1e-8);
        assert_abs_diff_eq!(failure_probability(Hours(f64::INFINITY), Hours(1.0)), 0.0);
    }

    #[test]
    fn units_fail_at_the_rate_their_mtbf_implies() {
        let ship = scrubbers_only(Hours(20.0));
        let randomness = Randomness::new(1);
        let failures: usize = (0..20_000)
            .map(|tick| run(&ship, &randomness, Tick(tick)).len())
            .sum();
        // Two units for 20,000 hours at p = 1 − e^(−1/20) ≈ 0.0488 per hour: about 1,951
        // failures, with a standard deviation of about 43.
        assert_abs_diff_eq!(failures as f64, 1951.0, epsilon = 200.0);
    }

    #[test]
    fn failed_units_do_not_fail_again() {
        let mut ship = scrubbers_only(Hours(1e-9));
        ship.scrubber.bank.units[0] = fixtures::FAILED;
        let changes = run(&ship, &Randomness::new(1), Tick::LAUNCH);
        let unit = UnitRef {
            subsystem: Subsystem::Scrubber,
            index: 1,
        };
        assert_eq!(changes, vec![Change::Fail { unit }]);
    }
}
