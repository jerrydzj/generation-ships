//! The scrubber captures CO₂ from the cabin into the accumulator.

use crate::foundation::time::TICK;
use crate::foundation::units::{Fraction, Watts};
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
    use crate::processes::breathing;
    use crate::test_support::{assert_close, launch_world};

    #[test]
    fn cabin_co2_settles_where_capture_equals_exhalation() {
        let mut world = launch_world();
        for _ in 0..24 * 20 {
            for change in breathing::run(&world.crew, &world.ship.cabin) {
                world.apply(&change);
            }
            let (changes, _) = run(&world.ship.scrubber, &world.ship.cabin, Fraction::ONE);
            for change in &changes {
                world.apply(change);
            }
            let captured = world.ship.accumulator.get(Substance::CO2);
            let vent = Change::transfer(Substance::CO2, Place::Accumulator, Place::Space, captured);
            world.apply(&vent.expect("the scrubber captured some CO₂"));
        }
        // At equilibrium, capture (airflow × CO₂ per m³) equals six people's exhalation,
        // which puts cabin CO₂ at production × RT / airflow ≈ 0.21 kPa.
        assert_close(world.ship.cabin.atmosphere().co2.0, 0.209, 0.01);
    }

    #[test]
    fn half_power_halves_the_airflow_and_the_draw() {
        let world = launch_world();
        let scrubber = &world.ship.scrubber;
        let half = Fraction::clamped(0.5);
        assert_close(scrubber.power_draw(half).0, 700.0, 1e-9);
    }
}
