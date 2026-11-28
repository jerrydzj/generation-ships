//! Assigned crew work on failed units.
//!
//! For each repairable subsystem, its assigned crew who can still work pair up with its
//! failed units in order, one person per unit. Each pair adds one hour × duty fraction ×
//! performance of repair work. With an 8-hour workday (duty fraction 1/3), a person at
//! full performance finishes an 8-hour repair in one day; at half performance, in two.

use crate::foundation::quantities::Fraction;
use crate::foundation::time::TICK;
use crate::state::change::Change;
use crate::state::crew::Crew;
use crate::state::ship::{Service, Ship, Subsystem, UnitRef};

/// One hour of repair work on every failed unit that has a worker.
pub fn run(ship: &Ship, crew: &Crew) -> Vec<Change> {
    let duty = crew.duty_fraction();
    let mut changes = Vec::new();
    for subsystem in Subsystem::ALL {
        let bank = ship.bank(subsystem);
        if bank.spec.service == Service::Sealed {
            continue;
        }
        let mut workers = crew.living().filter(|person| {
            person.assignment == Some(subsystem) && person.performance(subsystem) > Fraction::ZERO
        });
        for (index, unit) in (0_u32..).zip(&bank.units) {
            if unit.is_working() {
                continue;
            }
            let Some(worker) = workers.next() else {
                break;
            };
            changes.push(Change::Repair {
                unit: UnitRef { subsystem, index },
                by: worker.id,
                work: TICK * (duty * worker.performance(subsystem)).value(),
            });
        }
    }
    changes
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::state::crew::PersonId;
    use crate::state::fixtures;

    /// A crew of `size` where person 0 maintains the scrubber at `proficiency`.
    fn crew_with_scrubber_worker(size: u32, proficiency: f64) -> Crew {
        let mut crew = fixtures::crew(size);
        let worker = &mut crew.members[0];
        worker.assignment = Some(Subsystem::Scrubber);
        let proficiency = Fraction::new(proficiency).expect("a valid proficiency");
        worker
            .proficiencies
            .insert(Subsystem::Scrubber, proficiency);
        crew
    }

    /// The slice 1 ship with the first `count` scrubber units failed.
    fn ship_with_failed_scrubbers(count: usize) -> Ship {
        let mut ship = fixtures::ship();
        for unit in ship.scrubber.bank.units.iter_mut().take(count) {
            *unit = fixtures::FAILED;
        }
        ship
    }

    /// The work each change adds.
    fn work(changes: &[Change]) -> Vec<f64> {
        changes
            .iter()
            .map(|change| match change {
                Change::Repair { work, .. } => work.0,
                other => panic!("repairs made {other:?}"),
            })
            .collect()
    }

    #[test]
    fn a_worker_adds_their_duty_share_of_each_hour_scaled_by_performance() {
        // An 8-hour workday is a third of every hour; half proficiency halves the work.
        let ship = ship_with_failed_scrubbers(1);
        let full = run(&ship, &crew_with_scrubber_worker(1, 1.0));
        let half = run(&ship, &crew_with_scrubber_worker(1, 0.5));
        assert_eq!(work(&full).len(), 1);
        assert_abs_diff_eq!(work(&full)[0], 1.0 / 3.0, epsilon = 1e-12);
        assert_abs_diff_eq!(work(&half)[0], 1.0 / 6.0, epsilon = 1e-12);
    }

    #[test]
    fn one_worker_takes_one_failed_unit_in_order() {
        let changes = run(
            &ship_with_failed_scrubbers(2),
            &crew_with_scrubber_worker(1, 1.0),
        );
        assert!(matches!(
            changes.as_slice(),
            [Change::Repair {
                unit: UnitRef { index: 0, .. },
                by: PersonId(0),
                ..
            }]
        ));
    }

    #[test]
    fn unconscious_workers_leave_the_job_to_conscious_ones() {
        let mut crew = crew_with_scrubber_worker(2, 1.0);
        crew.members[1].assignment = Some(Subsystem::Scrubber);
        crew.members[1]
            .proficiencies
            .insert(Subsystem::Scrubber, Fraction::ONE);
        crew.members[0].body.capacity = Fraction::ZERO;
        let changes = run(&ship_with_failed_scrubbers(1), &crew);
        assert!(matches!(
            changes.as_slice(),
            [Change::Repair {
                by: PersonId(1),
                ..
            }]
        ));
    }

    #[test]
    fn sealed_units_are_never_repaired() {
        let mut ship = fixtures::ship();
        ship.reactor.bank.units[0] = fixtures::FAILED;
        let mut crew = fixtures::crew(1);
        crew.members[0].assignment = Some(Subsystem::Reactor);
        crew.members[0]
            .proficiencies
            .insert(Subsystem::Reactor, Fraction::ONE);
        assert_eq!(run(&ship, &crew), Vec::new());
    }
}
