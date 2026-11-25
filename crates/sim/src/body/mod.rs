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

    /// Updates blood, capacity and exposure after breathing `air` for `duration`.
    ///
    /// Returns the cause of death if the exposure has become lethal; the caller records
    /// the death with [`Body::die`]. If both conditions are lethal at once, the one that
    /// has lasted longer is the cause.
    pub fn respond_to(&mut self, air: &Atmosphere, duration: Hours) -> Option<CauseOfDeath> {
        self.blood = respiration::arterial_blood(air);
        self.capacity = tolerance::capacity(self.blood.saturation, air.co2);

        let accumulate = |so_far: Hours, lethal: bool| {
            if lethal {
                so_far + duration
            } else {
                Hours::ZERO
            }
        };
        self.exposure.severe_hypoxemia = accumulate(
            self.exposure.severe_hypoxemia,
            tolerance::is_lethal_saturation(self.blood.saturation),
        );
        self.exposure.lethal_co2 =
            accumulate(self.exposure.lethal_co2, tolerance::is_lethal_co2(air.co2));

        let Exposure {
            severe_hypoxemia,
            lethal_co2,
        } = self.exposure;
        let longest = severe_hypoxemia.max(lethal_co2);
        if longest < tolerance::LETHAL_EXPOSURE {
            None
        } else if severe_hypoxemia >= lethal_co2 {
            Some(CauseOfDeath::Hypoxemia)
        } else {
            Some(CauseOfDeath::Hypercapnia)
        }
    }

    /// Records death from `cause` at `at`.
    pub fn die(&mut self, cause: CauseOfDeath, at: Tick) {
        self.vital = Vital::Dead { cause, at };
        self.capacity = Fraction::ZERO;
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

    #[test]
    fn one_hour_of_lethal_hypoxemia_kills() {
        let mut body = Body::new(&air(21.2, 0.04));
        let thin_air = air(9.0, 0.04);
        assert_eq!(body.respond_to(&thin_air, Hours(0.5)), None);
        assert_eq!(body.status(), Status::Unconscious);
        assert_eq!(
            body.respond_to(&thin_air, Hours(0.5)),
            Some(CauseOfDeath::Hypoxemia)
        );
    }

    #[test]
    fn exposure_resets_when_the_air_recovers() {
        let mut body = Body::new(&air(21.2, 0.04));
        body.respond_to(&air(21.2, 12.0), Hours(0.5));
        body.respond_to(&air(21.2, 0.04), Hours(0.5));
        assert_eq!(body.respond_to(&air(21.2, 12.0), Hours(0.5)), None);
    }
}
