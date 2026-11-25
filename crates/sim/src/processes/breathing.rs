//! Each living person takes O₂ from the cabin and gives back CO₂.
//!
//! Rates come from [`crate::body::metabolism`]. If the cabin holds less O₂ than a person
//! needs this hour, they take what is there and give off proportionally less CO₂.

use super::Process;
use crate::body::metabolism;
use crate::chemistry::Substance;
use crate::crew::Crew;
use crate::ledger::{Account, Ledger};
use crate::time::TICK;

/// Moves one hour of gas exchange between the cabin and each living body.
pub fn run(crew: &Crew, ledger: &mut Ledger) {
    let needed = metabolism::o2_consumption() * TICK;
    let exhaled_at_full_intake = metabolism::co2_production() * TICK;
    for person in crew.living() {
        let body = Account::Body(person.id);
        let inhaled = needed.min(ledger.balance(Account::Cabin, Substance::O2));
        let exhaled = exhaled_at_full_intake * (inhaled / needed);
        ledger.transfer(
            Process::Breathing,
            Substance::O2,
            Account::Cabin,
            body,
            inhaled,
        );
        ledger.transfer(
            Process::Breathing,
            Substance::CO2,
            body,
            Account::Cabin,
            exhaled,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::CauseOfDeath;
    use crate::quantity::Kilograms;
    use crate::test_support::{assert_close, launch_world};
    use crate::time::Tick;

    fn cabin_mass(ledger: &Ledger, substance: Substance) -> Kilograms {
        let amount = ledger.balance(Account::Cabin, substance);
        Kilograms(amount.0 * substance.molar_mass().0 / 1000.0)
    }

    #[test]
    fn one_person_day_matches_bvad() {
        let mut world = launch_world();
        world.crew.members.truncate(1);
        let (o2_before, co2_before) = (
            cabin_mass(&world.ledger, Substance::O2),
            cabin_mass(&world.ledger, Substance::CO2),
        );
        for _ in 0..24 {
            run(&world.crew, &mut world.ledger);
        }
        let o2_used = o2_before - cabin_mass(&world.ledger, Substance::O2);
        let co2_added = cabin_mass(&world.ledger, Substance::CO2) - co2_before;
        assert_close(o2_used.0, 0.895, 1e-9);
        assert_close(co2_added.0, 1.085, 1e-9);
    }

    #[test]
    fn the_dead_do_not_breathe() {
        let mut world = launch_world();
        for person in &mut world.crew.members {
            person.body.die(CauseOfDeath::Hypoxemia, Tick::LAUNCH);
        }
        run(&world.crew, &mut world.ledger);
        assert_eq!(world.ledger.take_journal(), Vec::new());
    }
}
