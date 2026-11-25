//! Bodies respond to the air: blood oxygen, capacity, and death.

use crate::crew::Crew;
use crate::event::Event;
use crate::ship::Atmosphere;
use crate::time::{TICK, Tick};

/// Updates every living body for one hour in `air` and reports changes in condition.
pub fn run(crew: &mut Crew, air: &Atmosphere, now: Tick, events: &mut Vec<Event>) {
    for person in crew.members.iter_mut().filter(|p| p.body.is_alive()) {
        let before = person.body.status();
        if let Some(cause) = person.body.respond_to(air, TICK) {
            person.body.die(cause, now);
            events.push(Event::Died {
                person: person.id,
                cause,
            });
            continue;
        }
        let after = person.body.status();
        if after != before {
            events.push(Event::StatusChanged {
                person: person.id,
                from: before,
                to: after,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{CauseOfDeath, Status};
    use crate::quantity::Kilopascals;
    use crate::test_support::launch_world;

    fn air(o2: f64) -> Atmosphere {
        Atmosphere {
            o2: Kilopascals(o2),
            co2: Kilopascals(0.2),
            n2: Kilopascals(80.06),
        }
    }

    #[test]
    fn thinning_air_impairs_then_kills_everyone() {
        let mut crew = launch_world().crew;
        let mut events = Vec::new();
        run(&mut crew, &air(14.0), Tick(0), &mut events);
        assert_eq!(events.len(), 6);
        assert!(events.iter().all(|event| matches!(
            event,
            Event::StatusChanged {
                to: Status::Impaired,
                ..
            }
        )));

        events.clear();
        run(&mut crew, &air(9.0), Tick(1), &mut events);
        assert!(events.iter().all(|event| matches!(
            event,
            Event::Died {
                cause: CauseOfDeath::Hypoxemia,
                ..
            }
        )));
        assert_eq!(crew.living_count(), 0);
    }
}
