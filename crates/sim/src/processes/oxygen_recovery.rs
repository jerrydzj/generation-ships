//! O₂ recovery turns captured CO₂ into O₂ and solid carbon; excess CO₂ is vented.
//!
//! Four changes, so the journal shows exactly what happened:
//! 1. move the CO₂ it can process from the accumulator into the machine;
//! 2. react it (CO₂ → C + O₂), leaving the carbon in the machine;
//! 3. send the O₂ to the cabin;
//! 4. vent whatever CO₂ is still in the accumulator, as the ISS does when its CO₂
//!    processor cannot keep up. That oxygen is lost to space.

use crate::foundation::time::TICK;
use crate::foundation::units::{Fraction, Watts};
use crate::laws::chemistry::{Reaction, Substance};
use crate::state::change::Change;
use crate::state::matter::Inventory;
use crate::state::ship::OxygenRecovery;
use crate::state::world::Place;

/// Processes one hour of the CO₂ in `accumulator` and returns the changes and the power
/// drawn.
pub fn run(
    recovery: &OxygenRecovery,
    accumulator: &Inventory,
    power_share: Fraction,
) -> (Vec<Change>, Watts) {
    let machine = Place::OxygenRecovery;
    let reaction = Reaction::BoschNet;

    let waiting = accumulator.get(Substance::CO2);
    let processed = waiting.min(recovery.capacity(power_share) * TICK);
    let recovered = processed * reaction.equation().net_coefficient(Substance::O2);
    let excess = waiting - processed;

    let changes = [
        Change::transfer(Substance::CO2, Place::Accumulator, machine, processed),
        Change::react(reaction, machine, processed),
        Change::transfer(Substance::O2, machine, Place::Cabin, recovered),
        Change::transfer(Substance::CO2, Place::Accumulator, Place::Space, excess),
    ]
    .into_iter()
    .flatten()
    .collect();
    (changes, recovery.power_draw(processed, TICK))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::units::Moles;
    use crate::test_support::{assert_close, launch_world};

    #[test]
    fn processes_up_to_capacity_and_vents_the_rest() {
        let mut world = launch_world();
        world.ship.accumulator = Inventory::new(&[(Substance::CO2, Moles(10.0))]);
        world.launch_atoms = world.atoms();
        let cabin_o2_before = world.ship.cabin.air.get(Substance::O2);

        let (changes, power) = run(
            &world.ship.oxygen_recovery,
            &world.ship.accumulator,
            Fraction::ONE,
        );
        for change in &changes {
            world.apply(change);
        }

        // Two units × 4 mol/h: 8 mol processed, 2 mol vented.
        let ship = &world.ship;
        assert_close(
            ship.oxygen_recovery.contents.get(Substance::C).0,
            8.0,
            1e-12,
        );
        assert_close(world.space.get(Substance::CO2).0, 2.0, 1e-12);
        assert_close(ship.accumulator.get(Substance::CO2).0, 0.0, 1e-12);
        let cabin_o2_gain = world.ship.cabin.air.get(Substance::O2) - cabin_o2_before;
        assert_close(cabin_o2_gain.0, 8.0, 1e-9);
        // 8 mol × 733.3 kJ/mol over one hour ≈ 1.63 kW.
        assert_close(power.0, 1629.6, 0.5);
        assert_eq!(world.audit(), Ok(()));
    }
}
