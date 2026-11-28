//! Bodies respond to the air: blood oxygen, capacity, and death.

use crate::foundation::time::{TICK, Tick};
use crate::foundation::units::{Fraction, Hours};
use crate::laws::biology::{self, CauseOfDeath};
use crate::laws::physics::Atmosphere;
use crate::state::change::Change;
use crate::state::crew::{Body, Crew, Exposure, PersonId, Vital};

/// How every living body responds to one hour in `air`, ending at tick `now`.
pub fn run(crew: &Crew, air: &Atmosphere, now: Tick) -> Vec<Change> {
    crew.living()
        .map(|person| respond(person.id, &person.body, air, TICK, now))
        .collect()
}

/// How `body` responds to breathing `air` for `duration`.
///
/// Blood and capacity follow from the air; exposure to lethal conditions accumulates
/// while they last and resets once they end. If exposure has become lethal, the person
/// dies, and if both conditions are lethal at once, the one that has lasted longer is the
/// cause.
fn respond(person: PersonId, body: &Body, air: &Atmosphere, duration: Hours, now: Tick) -> Change {
    let blood = biology::arterial_blood(air);
    let capacity = biology::capacity(blood.saturation, air.co2);

    let accumulate = |so_far: Hours, lethal: bool| {
        if lethal {
            so_far + duration
        } else {
            Hours::ZERO
        }
    };
    let exposure = Exposure {
        severe_hypoxemia: accumulate(
            body.exposure.severe_hypoxemia,
            biology::is_lethal_saturation(blood.saturation),
        ),
        lethal_co2: accumulate(body.exposure.lethal_co2, biology::is_lethal_co2(air.co2)),
    };

    let (vital, capacity) = match cause_of_death(exposure) {
        Some(cause) => (Vital::Dead { cause, at: now }, Fraction::ZERO),
        None => (Vital::Alive, capacity),
    };
    Change::Respond {
        person,
        vital,
        blood,
        capacity,
        exposure,
    }
}

/// The cause of death if `exposure` has become lethal.
fn cause_of_death(exposure: Exposure) -> Option<CauseOfDeath> {
    let Exposure {
        severe_hypoxemia,
        lethal_co2,
    } = exposure;
    if severe_hypoxemia.max(lethal_co2) < biology::LETHAL_EXPOSURE {
        None
    } else if severe_hypoxemia >= lethal_co2 {
        Some(CauseOfDeath::Hypoxemia)
    } else {
        Some(CauseOfDeath::Hypercapnia)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::units::Kilopascals;
    use crate::state::change::Event;
    use crate::state::crew::Status;
    use crate::test_support::launch_world;

    fn air(o2: f64, co2: f64) -> Atmosphere {
        Atmosphere {
            o2: Kilopascals(o2),
            co2: Kilopascals(co2),
            n2: Kilopascals(80.06),
        }
    }

    /// The body after responding to `air` for `hours`.
    fn after(body: &Body, air: &Atmosphere, hours: f64) -> Body {
        let Change::Respond {
            vital,
            blood,
            capacity,
            exposure,
            ..
        } = respond(PersonId(0), body, air, Hours(hours), Tick::LAUNCH)
        else {
            unreachable!("respond always returns Change::Respond");
        };
        Body {
            vital,
            blood,
            capacity,
            exposure,
            ..*body
        }
    }

    #[test]
    fn one_hour_of_lethal_hypoxemia_kills() {
        let body = Body::new(&air(21.2, 0.04));
        let thin_air = air(9.0, 0.04);
        let half_hour = after(&body, &thin_air, 0.5);
        assert_eq!(half_hour.status(), Status::Unconscious);
        let hour = after(&half_hour, &thin_air, 0.5);
        assert!(matches!(
            hour.vital,
            Vital::Dead {
                cause: CauseOfDeath::Hypoxemia,
                ..
            }
        ));
    }

    #[test]
    fn exposure_resets_when_the_air_recovers() {
        let body = Body::new(&air(21.2, 0.04));
        let body = after(&body, &air(21.2, 12.0), 0.5);
        let body = after(&body, &air(21.2, 0.04), 0.5);
        assert!(after(&body, &air(21.2, 12.0), 0.5).is_alive());
    }

    #[test]
    fn thinning_air_impairs_then_kills_everyone() {
        let mut world = launch_world();
        let mut events = Vec::new();
        for change in run(&world.crew, &air(14.0, 0.2), Tick(0)) {
            events.extend(world.apply(&change));
        }
        assert_eq!(events.len(), 6);
        assert!(events.iter().all(|event| matches!(
            event,
            Event::StatusChanged {
                to: Status::Impaired,
                ..
            }
        )));

        events.clear();
        for change in run(&world.crew, &air(9.0, 0.2), Tick(1)) {
            events.extend(world.apply(&change));
        }
        assert!(events.iter().all(|event| matches!(
            event,
            Event::Died {
                cause: CauseOfDeath::Hypoxemia,
                ..
            }
        )));
        assert_eq!(world.crew.living_count(), 0);
    }
}
