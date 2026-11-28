//! The crew: who they are, what they are good at, what they are assigned to do, and the
//! state of their bodies.
//!
//! Three quantities describe how well someone does a job:
//!
//! - **Proficiency** (per person, per subsystem): how well this person does that
//!   subsystem's work. Fixed in slice 1; later derived from aptitude and learned skill.
//! - **Capacity** (per person, see [`Body::capacity`]): the share of their normal
//!   performance available right now, for any task.
//! - **Performance** = proficiency × capacity: how well they are doing the work right now.
//!
//! A body has no single health score, because medicine has none: a person dies when a
//! vital function fails. Slice 1 models the two that its physics touches, getting oxygen
//! into the blood and tolerating CO₂ (see [`crate::laws::biology`]).

use std::collections::BTreeMap;
use std::fmt;

use serde::Serialize;

use crate::foundation::quantities::{Fraction, Hours};
use crate::foundation::time::{DAY, Tick};
use crate::laws::biology::{self, Blood, CauseOfDeath};
use crate::laws::physics::Atmosphere;
use crate::state::matter::Inventory;
use crate::state::ship::Subsystem;

/// Identifies a person. Ids are never reused: the dead stay in the roster.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct PersonId(pub u32);

impl fmt::Display for PersonId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "person {}", self.0)
    }
}

/// Everyone aboard.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Crew {
    /// The people, indexed by [`PersonId`].
    pub members: Vec<Person>,
    /// Hours of assigned work per day, the same for everyone.
    pub work_hours_per_day: Hours,
}

impl Crew {
    /// The person with id `id`.
    ///
    /// # Panics
    /// If no such person exists, which would mean an id was invented rather than issued.
    pub fn get(&self, id: PersonId) -> &Person {
        &self.members[id.0 as usize]
    }

    /// The person with id `id`, for changing them.
    ///
    /// # Panics
    /// If no such person exists, which would mean an id was invented rather than issued.
    pub(super) fn get_mut(&mut self, id: PersonId) -> &mut Person {
        &mut self.members[id.0 as usize]
    }

    /// The living crew.
    pub fn living(&self) -> impl Iterator<Item = &Person> {
        self.members.iter().filter(|person| person.body.is_alive())
    }

    /// How many people are alive.
    pub fn living_count(&self) -> usize {
        self.living().count()
    }

    /// The share of each hour spent on assigned work, averaged over the day. Slice 1 has no
    /// shifts, so 8 hours a day becomes one third of every hour.
    pub fn duty_fraction(&self) -> Fraction {
        Fraction::clamped(self.work_hours_per_day / DAY)
    }
}

/// One crew member.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Person {
    /// This person's id.
    pub id: PersonId,
    /// Name, for people reading the log.
    pub name: String,
    /// The subsystem this person maintains, if any.
    pub assignment: Option<Subsystem>,
    /// Proficiency at each subsystem's work. Read it through [`Person::proficiency`], which
    /// later slices will compute from aptitude and skill instead of looking it up.
    pub proficiencies: BTreeMap<Subsystem, Fraction>,
    /// This person's body.
    pub body: Body,
}

impl Person {
    /// How well this person does `subsystem`'s work. Zero if never trained for it.
    pub fn proficiency(&self, subsystem: Subsystem) -> Fraction {
        self.proficiencies
            .get(&subsystem)
            .copied()
            .unwrap_or(Fraction::ZERO)
    }

    /// How well this person is doing `subsystem`'s work right now: proficiency × capacity.
    pub fn performance(&self, subsystem: Subsystem) -> Fraction {
        self.proficiency(subsystem) * self.body.capacity
    }
}

/// Whether a person is alive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Vital {
    /// Alive.
    Alive,
    /// Dead, with the cause and the tick of death.
    Dead {
        /// Why the person died.
        cause: CauseOfDeath,
        /// When the person died.
        at: Tick,
    },
}

/// A person's condition, derived from their capacity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Full capacity.
    Unimpaired,
    /// Some capacity lost.
    Impaired,
    /// No capacity: alive but unable to act.
    Unconscious,
    /// Dead.
    Dead,
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unimpaired => "unimpaired",
            Self::Impaired => "impaired",
            Self::Unconscious => "unconscious",
            Self::Dead => "dead",
        })
    }
}

/// How long a person has continuously breathed lethal air.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Exposure {
    /// Time spent with blood saturation below the lethal threshold.
    pub lethal_saturation: Hours,
    /// Time spent in air with CO₂ at or above the lethal threshold.
    pub lethal_co2: Hours,
}

/// One person's body.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Body {
    /// Alive or dead.
    pub vital: Vital,
    /// Blood oxygen, as of the latest tick.
    pub blood: Blood,
    /// The share of this person's normal physical and mental performance available right
    /// now, for any task. In slice 1 only the air sets it.
    pub capacity: Fraction,
    /// Running exposure to lethal conditions.
    pub exposure: Exposure,
    /// The matter the body has exchanged with the cabin. Its amounts may go negative (see
    /// [`crate::state::world::Place::Body`]).
    pub contents: Inventory,
}

impl Body {
    /// A living body that has been breathing `air`.
    pub fn new(air: &Atmosphere) -> Self {
        let blood = biology::arterial_blood(air);
        Self {
            vital: Vital::Alive,
            blood,
            capacity: biology::capacity(blood.saturation, air.co2),
            exposure: Exposure::default(),
            contents: Inventory::default(),
        }
    }

    /// Whether the person is alive.
    pub fn is_alive(&self) -> bool {
        self.vital == Vital::Alive
    }

    /// The person's condition.
    pub fn status(&self) -> Status {
        if !self.is_alive() {
            Status::Dead
        } else if self.capacity == Fraction::ONE {
            Status::Unimpaired
        } else if self.capacity == Fraction::ZERO {
            Status::Unconscious
        } else {
            Status::Impaired
        }
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::state::fixtures;

    #[test]
    fn sea_level_air_leaves_a_body_unimpaired() {
        let body = Body::new(&fixtures::sea_level_air());
        assert_eq!(body.status(), Status::Unimpaired);
    }

    #[test]
    fn status_follows_capacity_until_death() {
        let mut body = Body::new(&fixtures::sea_level_air());
        body.capacity = Fraction::clamped(0.5);
        assert_eq!(body.status(), Status::Impaired);
        body.capacity = Fraction::ZERO;
        assert_eq!(body.status(), Status::Unconscious);
        body.vital = Vital::Dead {
            cause: CauseOfDeath::Hypoxemia,
            at: Tick::LAUNCH,
        };
        assert_eq!(body.status(), Status::Dead);
    }

    #[test]
    fn performance_is_proficiency_times_capacity() {
        let mut person = fixtures::person(0);
        let proficiency = Fraction::new(0.8).expect("a valid proficiency");
        person
            .proficiencies
            .insert(Subsystem::Scrubber, proficiency);
        person.body.capacity = Fraction::clamped(0.5);
        assert_abs_diff_eq!(person.performance(Subsystem::Scrubber).value(), 0.4);
        assert_eq!(
            person.performance(Subsystem::OxygenRecovery),
            Fraction::ZERO
        );
    }

    #[test]
    fn an_eight_hour_workday_is_a_third_of_every_hour() {
        assert_abs_diff_eq!(fixtures::crew(1).duty_fraction().value(), 1.0 / 3.0);
    }
}
