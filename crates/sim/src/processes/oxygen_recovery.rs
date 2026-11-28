//! O₂ recovery turns captured CO₂ into O₂ and solid carbon; excess CO₂ is vented.
//!
//! Four changes, so the journal shows exactly what happened:
//! 1. move the CO₂ it can process from the accumulator into the machine;
//! 2. react it (CO₂ → C + O₂), leaving the carbon in the machine;
//! 3. send the O₂ to the cabin;
//! 4. vent whatever CO₂ is still in the accumulator, as the ISS does when its CO₂
//!    processor cannot keep up. That oxygen is lost to space.

use crate::change::Change;
use crate::chemistry::{Reaction, Substance};
use crate::ledger::{Account, Ledger};
use crate::quantity::{Fraction, Watts};
use crate::ship::OxygenRecovery;
use crate::time::TICK;

/// Processes one hour of captured CO₂ and returns the changes and the power drawn.
pub fn run(
    recovery: &OxygenRecovery,
    power_share: Fraction,
    ledger: &Ledger,
) -> (Vec<Change>, Watts) {
    let machine = Account::OxygenRecovery;
    let reaction = Reaction::BoschNet;

    let waiting = ledger.balance(Account::Accumulator, Substance::CO2);
    let processed = waiting.min(recovery.capacity(power_share) * TICK);
    let recovered = processed * reaction.equation().net_coefficient(Substance::O2);
    let excess = waiting - processed;

    let changes = [
        Change::transfer(Substance::CO2, Account::Accumulator, machine, processed),
        Change::react(reaction, machine, processed),
        Change::transfer(Substance::O2, machine, Account::Cabin, recovered),
        Change::transfer(Substance::CO2, Account::Accumulator, Account::Space, excess),
    ]
    .into_iter()
    .flatten()
    .collect();
    (changes, recovery.power_draw(processed, TICK))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantity::Moles;
    use crate::test_support::{assert_close, launch_world};

    #[test]
    fn processes_up_to_capacity_and_vents_the_rest() {
        let mut world = launch_world();
        world
            .ledger
            .open(Account::Accumulator, Substance::CO2, Moles(10.0));
        let cabin_o2_before = world.ledger.balance(Account::Cabin, Substance::O2);

        let (changes, power) = run(&world.ship.oxygen_recovery, Fraction::ONE, &world.ledger);
        for change in &changes {
            world.apply(change);
        }

        // Two units × 4 mol/h: 8 mol processed, 2 mol vented.
        let balance = |account, substance| world.ledger.balance(account, substance).0;
        assert_close(balance(Account::OxygenRecovery, Substance::C), 8.0, 1e-12);
        assert_close(balance(Account::Space, Substance::CO2), 2.0, 1e-12);
        assert_close(balance(Account::Accumulator, Substance::CO2), 0.0, 1e-12);
        let cabin_o2_gain = world.ledger.balance(Account::Cabin, Substance::O2) - cabin_o2_before;
        assert_close(cabin_o2_gain.0, 8.0, 1e-9);
        // 8 mol × 733.3 kJ/mol over one hour ≈ 1.63 kW.
        assert_close(power.0, 1629.6, 0.5);
        assert_eq!(world.ledger.audit(), Ok(()));
    }
}
