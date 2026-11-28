//! The human body and how it responds to the air it breathes.
//!
//! Slice 1 models only the vital function its physics touches: getting oxygen from cabin
//! air into the blood ([`respiration`]) and tolerating CO₂ ([`tolerance`]). There is no
//! single health score, because medicine has none: a person dies when a vital function
//! fails. Organs, injury, illness, acclimatization and aging will be added here.

pub mod metabolism;
pub mod respiration;
pub mod tolerance;

use std::fmt;

use serde::{Deserialize, Serialize};

pub use respiration::Blood;

use crate::matter::Inventory;
use crate::quantity::{Fraction, Hours};
use crate::ship::Atmosphere;
use crate::time::Tick;

/// Why a person died.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CauseOfDeath {
    /// Too little oxygen in the blood for too long.
    Hypoxemia,
    /// CO₂ poisoning: too much CO₂ in the air for too long.
    Hypercapnia,
}

impl fmt::Display for CauseOfDeath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Hypoxemia => "low blood oxygen (hypoxemia)",
            Self::Hypercapnia => "CO₂ poisoning (hypercapnia)",
        })
    }
}

/// Whether a person is alive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "vital", rename_all = "snake_case")]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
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
    pub severe_hypoxemia: Hours,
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
    /// The matter the body has exchanged with the cabin (see [`crate::world::Place::Body`]).
    pub contents: Inventory,
}

impl Body {
    /// A living body that has been breathing `air`.
    pub fn new(air: &Atmosphere) -> Self {
        let blood = respiration::arterial_blood(air);
        Self {
            vital: Vital::Alive,
            blood,
            capacity: tolerance::capacity(blood.saturation, air.co2),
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
    use super::*;
    use crate::quantity::Kilopascals;

    fn air(o2: f64, co2: f64) -> Atmosphere {
        Atmosphere {
            o2: Kilopascals(o2),
            co2: Kilopascals(co2),
            n2: Kilopascals(80.06),
        }
    }

    #[test]
    fn sea_level_air_leaves_a_body_unimpaired() {
        let body = Body::new(&air(21.2, 0.04));
        assert_eq!(body.status(), Status::Unimpaired);
    }
}
