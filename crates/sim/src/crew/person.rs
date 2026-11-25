//! One crew member.

use std::collections::BTreeMap;

use serde::Serialize;

use super::PersonId;
use crate::body::Body;
use crate::quantity::Fraction;
use crate::ship::Subsystem;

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
