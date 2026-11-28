//! O₂ recovery turns captured CO₂ into O₂ and solid carbon; excess CO₂ is vented.
//!
//! Four changes, so the journal shows exactly what happened:
//! 1. move the CO₂ it can process from the accumulator into the machine;
//! 2. react it (CO₂ → C + O₂), leaving the carbon in the machine;
//! 3. send the O₂ to the cabin;
//! 4. vent whatever CO₂ is still in the accumulator, as the ISS does when its CO₂
//!    processor cannot keep up. That oxygen is lost to space.

use crate::foundation::quantities::{Fraction, Watts};
use crate::foundation::time::TICK;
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
    let processed = waiting.min(recovery.throughput(power_share) * TICK);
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
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::foundation::quantities::Moles;
    use crate::state::fixtures;

    fn accumulator(co2: f64) -> Inventory {
        Inventory::new(&[(Substance::CO2, Moles(co2))])
    }

    fn transfer(substance: Substance, from: Place, to: Place, amount: f64) -> Change {
        Change::transfer(substance, from, to, Moles(amount)).expect("a nonzero amount")
    }

    #[test]
    fn processes_up_to_its_throughput_and_vents_the_rest() {
        let recovery = fixtures::ship().oxygen_recovery;
        let (changes, power) = run(&recovery, &accumulator(10.0), Fraction::ONE);
        // Two units × 4 mol/h: 8 mol processed, 2 mol vented.
        let machine = Place::OxygenRecovery;
        assert_eq!(
            changes,
            vec![
                transfer(Substance::CO2, Place::Accumulator, machine, 8.0),
                Change::react(Reaction::BoschNet, machine, Moles(8.0)).expect("nonzero"),
                transfer(Substance::O2, machine, Place::Cabin, 8.0),
                transfer(Substance::CO2, Place::Accumulator, Place::Space, 2.0),
            ]
        );
        // 8 mol × 733.3 kJ/mol over one hour ≈ 1,629.5 W.
        assert_abs_diff_eq!(power.0, 1629.5, epsilon = 0.1);
    }

    #[test]
    fn nothing_is_vented_while_throughput_suffices() {
        let recovery = fixtures::ship().oxygen_recovery;
        let (changes, _) = run(&recovery, &accumulator(3.0), Fraction::ONE);
        assert!(!changes.iter().any(|change| matches!(
            change,
            Change::Transfer {
                to: Place::Space,
                ..
            }
        )));
    }
}
