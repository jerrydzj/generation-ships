//! The crew: who they are, what they are good at, and what they are assigned to do.
//!
//! Three quantities describe how well someone does a job:
//!
//! - **Proficiency** (per person, per subsystem): how well this person does that
//!   subsystem's work. Fixed in slice 1; later derived from aptitude and learned skill.
//! - **Capacity** (per person, see [`crate::body::Body::capacity`]): the share of their
//!   normal performance available right now, for any task.
//! - **Performance** = proficiency × capacity: how well they are doing the work right now.

mod person;

use std::fmt;

use serde::{Deserialize, Serialize};

pub use person::Person;

use crate::quantity::Hours;
use crate::time::DAY;

/// Identifies a person. Ids are never reused: the dead stay in the roster.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PersonId(pub u32);

impl fmt::Display for PersonId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "person {}", self.0)
    }
}

/// How much of each day the crew spends on assigned work.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct WorkSchedule {
    /// Hours of assigned work per day.
    pub hours_per_day: Hours,
}

impl WorkSchedule {
    /// The share of each hour spent working, averaged over the day. Slice 1 has no shifts,
    /// so 8 hours a day becomes one third of every hour.
    pub fn duty_fraction(self) -> f64 {
        self.hours_per_day / DAY
    }
}

/// Everyone aboard.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Crew {
    /// The people, indexed by [`PersonId`].
    pub members: Vec<Person>,
    /// The work schedule everyone follows.
    pub schedule: WorkSchedule,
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
    pub fn get_mut(&mut self, id: PersonId) -> &mut Person {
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
}
