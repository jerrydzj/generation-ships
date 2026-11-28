//! The scrubber captures CO₂ from the cabin into the accumulator.

use crate::foundation::quantities::{Fraction, Watts};
use crate::foundation::time::TICK;
use crate::laws::chemistry::Substance;
use crate::laws::physics;
use crate::state::change::Change;
use crate::state::ship::{Cabin, Scrubber};
use crate::state::world::Place;

/// Captures one hour of CO₂ and returns the changes and the power drawn.
pub fn run(scrubber: &Scrubber, cabin: &Cabin, power_share: Fraction) -> (Vec<Change>, Watts) {
    let processed = scrubber.airflow(power_share) * TICK;
    let removed = physics::well_mixed_removal(processed, cabin.volume);
    let captured = cabin.air.get(Substance::CO2) * removed.value();
    let changes = Change::transfer(Substance::CO2, Place::Cabin, Place::Accumulator, captured)
        .into_iter()
        .collect();
    (changes, scrubber.power_draw(power_share))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::fixtures;

    #[test]
    fn captures_the_co2_its_airflow_strips_from_the_cabin_in_an_hour() {
        let ship = fixtures::ship();
        for share in [Fraction::ONE, Fraction::clamped(0.5)] {
            let (changes, power) = run(&ship.scrubber, &ship.cabin, share);
            let processed = ship.scrubber.airflow(share) * TICK;
            let removed = physics::well_mixed_removal(processed, ship.cabin.volume);
            let captured = ship.cabin.air.get(Substance::CO2) * removed.value();
            let expected =
                fixtures::transfer(Substance::CO2, Place::Cabin, Place::Accumulator, captured.0);
            assert_eq!(changes, vec![expected]);
            assert_eq!(power, ship.scrubber.power_draw(share));
        }
    }
}
