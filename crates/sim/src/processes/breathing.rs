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
    let mut changes = Vec::new();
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
    use super::*;
    use crate::foundation::time::Tick;
    use crate::foundation::units::Kilograms;
    use crate::laws::biology::CauseOfDeath;
    use crate::state::crew::Vital;
    use crate::test_support::{assert_close, launch_world};

    fn cabin_mass(cabin: &Cabin, substance: Substance) -> Kilograms {
        let amount = cabin.air.get(substance);
        Kilograms(amount.0 * substance.molar_mass().0 / 1000.0)
    }

    #[test]
    fn one_person_day_matches_bvad() {
        let mut world = launch_world();
        world.crew.members.truncate(1);
        let (o2_before, co2_before) = (
            cabin_mass(&world.ship.cabin, Substance::O2),
            cabin_mass(&world.ship.cabin, Substance::CO2),
        );
        for _ in 0..24 {
            for change in run(&world.crew, &world.ship.cabin) {
                world.apply(&change);
            }
        }
        let o2_used = o2_before - cabin_mass(&world.ship.cabin, Substance::O2);
        let co2_added = cabin_mass(&world.ship.cabin, Substance::CO2) - co2_before;
        assert_close(o2_used.0, 0.895, 1e-9);
        assert_close(co2_added.0, 1.085, 1e-9);
    }

    #[test]
    fn the_dead_do_not_breathe() {
        let mut world = launch_world();
        for person in &mut world.crew.members {
            person.body.vital = Vital::Dead {
                cause: CauseOfDeath::Hypoxemia,
                at: Tick::LAUNCH,
            };
        }
        assert_eq!(run(&world.crew, &world.ship.cabin), Vec::new());
    }
}
