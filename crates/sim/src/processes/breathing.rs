//! Each living person takes O₂ from the cabin and gives back CO₂.
//!
//! Rates come from [`crate::laws::biology`]. If the cabin holds less O₂ than a person
//! needs this hour, they take what is there and give off proportionally less CO₂.

use crate::foundation::time::TICK;
use crate::laws::biology;
use crate::laws::chemistry::Substance;
use crate::state::change::Change;
use crate::state::crew::Crew;
use crate::state::ship::Cabin;
use crate::state::world::Place;

/// One hour of gas exchange between the cabin and each living body.
pub fn run(crew: &Crew, cabin: &Cabin) -> Vec<Change> {
    let needed = biology::o2_consumption() * TICK;
    let exhaled_at_full_intake = biology::co2_production() * TICK;
    let mut o2_left = cabin.air.get(Substance::O2);
    let mut changes = Vec::with_capacity(2 * crew.members.len());
    for person in crew.living() {
        let body = Place::Body(person.id);
        let inhaled = needed.min(o2_left);
        o2_left -= inhaled;
        let exhaled = exhaled_at_full_intake * (inhaled / needed);
        changes.extend(Change::transfer(Substance::O2, Place::Cabin, body, inhaled));
        changes.extend(Change::transfer(
            Substance::CO2,
            body,
            Place::Cabin,
            exhaled,
        ));
    }
    changes
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::foundation::quantities::Moles;
    use crate::foundation::time::Tick;
    use crate::laws::biology::CauseOfDeath;
    use crate::state::crew::{PersonId, Vital};
    use crate::state::fixtures;
    use crate::state::matter::Inventory;

    /// One hour of one person's O₂ intake and CO₂ output, from the BVAD rates.
    fn hourly() -> (Moles, Moles) {
        (
            biology::o2_consumption() * TICK,
            biology::co2_production() * TICK,
        )
    }

    fn transfer(substance: Substance, from: Place, to: Place, amount: Moles) -> Change {
        Change::transfer(substance, from, to, amount).expect("a nonzero amount")
    }

    #[test]
    fn each_living_person_takes_an_hour_of_oxygen_and_returns_an_hour_of_co2() {
        let (o2, co2) = hourly();
        let body = |id| Place::Body(PersonId(id));
        assert_eq!(
            run(&fixtures::crew(2), &fixtures::cabin()),
            vec![
                transfer(Substance::O2, Place::Cabin, body(0), o2),
                transfer(Substance::CO2, body(0), Place::Cabin, co2),
                transfer(Substance::O2, Place::Cabin, body(1), o2),
                transfer(Substance::CO2, body(1), Place::Cabin, co2),
            ]
        );
    }

    #[test]
    fn the_dead_do_not_breathe() {
        let mut crew = fixtures::crew(2);
        crew.members[0].body.vital = Vital::Dead {
            cause: CauseOfDeath::Hypoxemia,
            at: Tick::LAUNCH,
        };
        let changes = run(&crew, &fixtures::cabin());
        assert_eq!(changes.len(), 2);
        assert!(changes.iter().all(|change| matches!(
            change,
            Change::Transfer { from, to, .. }
                if *from == Place::Body(PersonId(1)) || *to == Place::Body(PersonId(1))
        )));
    }

    #[test]
    fn a_cabin_short_of_oxygen_shares_out_what_is_left() {
        // One and a half hours of one person's O₂ for two people: the first takes a full
        // hour's worth, the second takes the remaining half and exhales half the CO₂.
        let (o2, co2) = hourly();
        let cabin = Cabin {
            air: Inventory::new(&[(Substance::O2, o2 * 1.5)]),
            ..fixtures::cabin()
        };
        let amounts: Vec<f64> = run(&fixtures::crew(2), &cabin)
            .into_iter()
            .map(|change| match change {
                Change::Transfer { amount, .. } => amount.0,
                other => panic!("breathing made {other:?}"),
            })
            .collect();
        let expected = [o2.0, co2.0, o2.0 * 0.5, co2.0 * 0.5];
        assert_eq!(amounts.len(), expected.len());
        for (amount, expected) in amounts.into_iter().zip(expected) {
            assert_abs_diff_eq!(amount, expected, epsilon = 1e-12);
        }
    }
}
