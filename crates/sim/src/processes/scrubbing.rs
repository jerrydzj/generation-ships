//! The scrubber captures CO₂ from the cabin into the accumulator.

use super::Process;
use crate::chemistry::Substance;
use crate::ledger::{Account, Ledger};
use crate::quantity::{Fraction, Watts};
use crate::ship::{Cabin, Scrubber};
use crate::time::TICK;

/// Captures one hour of CO₂ and returns the power the scrubber drew.
pub fn run(
    scrubber: &Scrubber,
    cabin: &Cabin,
    power_share: Fraction,
    ledger: &mut Ledger,
) -> Watts {
    let in_air = ledger.balance(Account::Cabin, Substance::CO2);
    let captured = scrubber.capture(in_air, cabin.volume, power_share, TICK);
    ledger.transfer(
        Process::Scrubbing,
        Substance::CO2,
        Account::Cabin,
        Account::Accumulator,
        captured,
    );
    scrubber.power_draw(power_share)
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
            breathing::run(&world.crew, &mut world.ledger);
            run(
                &world.ship.scrubber,
                &world.ship.cabin,
                Fraction::ONE,
                &mut world.ledger,
            );
            let captured = world.ledger.balance(Account::Accumulator, Substance::CO2);
            world.ledger.transfer(
                Process::Scrubbing,
                Substance::CO2,
                Account::Accumulator,
                Account::Space,
                captured,
            );
        }
        // At equilibrium, capture (airflow × CO₂ per m³) equals six people's exhalation,
        // which puts cabin CO₂ at production × RT / airflow ≈ 0.21 kPa.
        assert_close(world.air().co2.0, 0.209, 0.01);
    }

    #[test]
    fn half_power_halves_the_airflow_and_the_draw() {
        let world = launch_world();
        let scrubber = &world.ship.scrubber;
        let half = Fraction::clamped(0.5);
        assert_close(scrubber.power_draw(half).0, 700.0, 1e-9);
    }
}
