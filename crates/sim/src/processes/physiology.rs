//! Bodies respond to the air: blood oxygen, capacity, and death.

use crate::foundation::quantities::{Fraction, Hours};
use crate::foundation::time::{TICK, Tick};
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
        lethal_saturation: accumulate(
            body.exposure.lethal_saturation,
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
        lethal_saturation,
        lethal_co2,
    } = exposure;
    if lethal_saturation.max(lethal_co2) < biology::LETHAL_EXPOSURE {
        None
    } else if lethal_saturation >= lethal_co2 {
        Some(CauseOfDeath::Hypoxemia)
    } else {
        Some(CauseOfDeath::Hypercapnia)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::quantities::Kilopascals;
    use crate::state::crew::Status;
    use crate::state::fixtures;

    fn air(o2: f64, co2: f64) -> Atmosphere {
        Atmosphere {
            o2: Kilopascals(o2),
            co2: Kilopascals(co2),
            n2: Kilopascals(80.06),
        }
    }

    /// The body after it responds to `air` for `hours`.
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

    fn healthy() -> Body {
        Body::new(&fixtures::sea_level_air())
    }

    #[test]
    fn thin_air_impairs() {
        // 14 kPa of O₂ puts saturation near 85%, below the 90% threshold.
        assert_eq!(
            after(&healthy(), &air(14.0, 0.04), 1.0).status(),
            Status::Impaired
        );
    }

    #[test]
    fn one_hour_of_lethal_hypoxemia_kills() {
        let thin_air = air(9.0, 0.04);
        let half_hour = after(&healthy(), &thin_air, 0.5);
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
        let body = after(&healthy(), &air(21.2, 12.0), 0.5);
        let body = after(&body, &air(21.2, 0.04), 0.5);
        assert!(after(&body, &air(21.2, 12.0), 0.5).is_alive());
    }

    #[test]
    fn the_longer_lethal_exposure_is_the_cause_of_death() {
        let body = after(&healthy(), &air(21.2, 12.0), 0.5);
        let body = after(&body, &air(9.0, 12.0), 0.5);
        assert!(matches!(
            body.vital,
            Vital::Dead {
                cause: CauseOfDeath::Hypercapnia,
                ..
            }
        ));
    }

    #[test]
    fn only_the_living_respond() {
        let mut crew = fixtures::crew(2);
        crew.members[0].body.vital = Vital::Dead {
            cause: CauseOfDeath::Hypoxemia,
            at: Tick::LAUNCH,
        };
        let changes = run(&crew, &fixtures::sea_level_air(), Tick::LAUNCH);
        assert!(matches!(
            changes.as_slice(),
            [Change::Respond {
                person: PersonId(1),
                ..
            }]
        ));
    }
}
