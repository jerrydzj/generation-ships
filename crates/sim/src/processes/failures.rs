//! Units fail at random.
//!
//! Each working unit fails this tick if its random draw falls below its hourly failure
//! probability. The draw depends only on the seed, the unit and the tick (see
//! [`crate::random`]), so a unit's luck does not depend on anything else in the ship.

use crate::event::Event;
use crate::random::{Draw, Randomness};
use crate::ship::{Ship, Subsystem, UnitRef};
use crate::time::{TICK, Tick};

/// Fails working units whose draw this tick falls below their failure probability.
pub fn run(ship: &mut Ship, randomness: &Randomness, now: Tick, events: &mut Vec<Event>) {
    for subsystem in Subsystem::ALL {
        let bank = ship.units_mut(subsystem);
        let probability = bank.spec.failure.probability_within(TICK);
        for (index, unit) in (0_u32..).zip(bank.units.iter_mut()) {
            if !unit.is_working() {
                continue;
            }
            let unit_ref = UnitRef { subsystem, index };
            if randomness.uniform(Draw::UnitFailure(unit_ref), now) < probability {
                unit.fail();
                events.push(Event::UnitFailed { unit: unit_ref });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantity::Hours;
    use crate::ship::{FailureModel, Unit};
    use crate::test_support::{assert_close, launch_world};

    #[test]
    fn failures_happen_at_the_rate_mtbf_implies() {
        let mut ship = launch_world().ship;
        ship.scrubber.units.spec.failure = FailureModel::Exponential { mtbf: Hours(100.0) };
        let randomness = Randomness::new(1);
        let mut scrubber_failures = 0;
        for tick in 0..100_000 {
            let mut events = Vec::new();
            run(&mut ship, &randomness, Tick(tick), &mut events);
            scrubber_failures += events
                .iter()
                .filter(|event| {
                    matches!(event, Event::UnitFailed { unit } if unit.subsystem == Subsystem::Scrubber)
                })
                .count();
            ship.scrubber.units.units.fill(Unit::WORKING);
        }
        // Two units for 100,000 hours at p = 1 − e^(−1/100) per hour: about 1,990 failures,
        // with a standard deviation of about 45.
        assert_close(
            f64::from(u32::try_from(scrubber_failures).unwrap()),
            1990.0,
            200.0,
        );
    }
}
