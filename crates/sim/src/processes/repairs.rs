//! Assigned crew work on failed units.
//!
//! For each repairable subsystem, its assigned crew who can still work pair up with its
//! failed units in order, one person per unit. Each pair adds one hour × duty fraction ×
//! performance of repair work. With an 8-hour workday (duty fraction 1/3), a person at
//! full performance finishes an 8-hour repair in one day; at half performance, in two.

use crate::crew::Crew;
use crate::event::Event;
use crate::quantity::Fraction;
use crate::ship::{Service, Ship, Subsystem, UnitRef};
use crate::time::TICK;

/// Applies one hour of repair work and reports finished repairs.
pub fn run(ship: &mut Ship, crew: &Crew, events: &mut Vec<Event>) {
    let duty = crew.schedule.duty_fraction();
    for subsystem in Subsystem::ALL {
        let bank = ship.units_mut(subsystem);
        let Service::Repairable { work: required } = bank.spec.service else {
            continue;
        };
        let mut workers = crew.living().filter(|person| {
            person.assignment == Some(subsystem) && person.performance(subsystem) > Fraction::ZERO
        });
        for (index, unit) in (0_u32..).zip(bank.units.iter_mut()) {
            if unit.is_working() {
                continue;
            }
            let Some(worker) = workers.next() else {
                break;
            };
            let work = TICK * (duty * worker.performance(subsystem).value());
            if unit.add_repair_work(work, required) {
                events.push(Event::UnitRepaired {
                    unit: UnitRef { subsystem, index },
                    by: worker.id,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crew::PersonId;
    use crate::test_support::launch_world;
    use crate::world::World;

    /// Hours of repairs until the first failed unit of `subsystem` works again.
    fn hours_to_repair(world: &mut World, subsystem: Subsystem) -> Option<u32> {
        world.ship.units_mut(subsystem).units[0].fail();
        for hour in 1..=1000 {
            let mut events = Vec::new();
            run(&mut world.ship, &world.crew, &mut events);
            if !events.is_empty() {
                return Some(hour);
            }
        }
        None
    }

    fn set_proficiency(world: &mut World, person: u32, value: f64) {
        let proficiency = Fraction::new(value).expect("valid proficiency");
        world.crew.members[person as usize]
            .proficiencies
            .insert(Subsystem::Scrubber, proficiency);
    }

    #[test]
    fn full_performance_finishes_an_eight_hour_repair_in_one_day() {
        let mut world = launch_world();
        set_proficiency(&mut world, 0, 1.0);
        assert_eq!(hours_to_repair(&mut world, Subsystem::Scrubber), Some(24));
    }

    #[test]
    fn half_performance_takes_two_days() {
        let mut world = launch_world();
        set_proficiency(&mut world, 0, 0.5);
        assert_eq!(hours_to_repair(&mut world, Subsystem::Scrubber), Some(48));
    }

    #[test]
    fn sealed_units_are_never_repaired() {
        let mut world = launch_world();
        assert_eq!(hours_to_repair(&mut world, Subsystem::Reactor), None);
    }

    #[test]
    fn unconscious_workers_leave_the_job_to_conscious_ones() {
        let mut world = launch_world();
        world.crew.members[0].body.capacity = Fraction::ZERO;
        world.ship.scrubber.units.units[0].fail();
        let mut events = Vec::new();
        for _ in 0..1000 {
            run(&mut world.ship, &world.crew, &mut events);
        }
        // Amara (person 0) is unconscious, so Dalia (person 3) does the repair.
        assert_eq!(
            events,
            vec![Event::UnitRepaired {
                unit: UnitRef {
                    subsystem: Subsystem::Scrubber,
                    index: 0
                },
                by: PersonId(3),
            }]
        );
    }
}
