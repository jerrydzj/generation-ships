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
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::foundation::quantities::CubicMeters;
    use crate::state::fixtures;

    /// The CO₂ the scrubber captured, and the power it drew, given `power_share`.
    fn scrub(power_share: Fraction) -> (f64, Watts) {
        let ship = fixtures::ship();
        let (changes, power) = run(&ship.scrubber, &ship.cabin, power_share);
        let captured = match changes.as_slice() {
            [Change::Transfer { amount, .. }] => amount.0,
            other => panic!("scrubbing made {other:?}"),
        };
        (captured, power)
    }

    #[test]
    fn two_units_strip_the_co2_from_72_8_m3_of_air_an_hour() {
        let co2 = fixtures::cabin().air.get(Substance::CO2);
        let removed = physics::well_mixed_removal(CubicMeters(72.8), CubicMeters(1000.0));
        let (captured, power) = scrub(Fraction::ONE);
        assert_abs_diff_eq!(captured, co2.0 * removed.value(), epsilon = 1e-12);
        assert_abs_diff_eq!(power.0, 1400.0, epsilon = 1e-12);
    }

    #[test]
    fn half_power_halves_the_airflow_and_the_draw() {
        let co2 = fixtures::cabin().air.get(Substance::CO2);
        let removed = physics::well_mixed_removal(CubicMeters(36.4), CubicMeters(1000.0));
        let (captured, power) = scrub(Fraction::clamped(0.5));
        assert_abs_diff_eq!(captured, co2.0 * removed.value(), epsilon = 1e-12);
        assert_abs_diff_eq!(power.0, 700.0, epsilon = 1e-12);
    }
}
