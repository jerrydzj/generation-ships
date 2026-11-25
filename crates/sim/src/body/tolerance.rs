//! How blood oxygen and cabin CO₂ limit what a person can do, and when they kill.
//!
//! | Measure | Full capacity | Capacity falls linearly to 0 | Death |
//! |---|---|---|---|
//! | Blood O₂ saturation | ≥ 90% | 90% → 50% | below 50% for 1 hour |
//! | Cabin CO₂ | ≤ 0.5 kPa | 0.5 → 7 kPa | ≥ 10 kPa for 1 hour |
//!
//! Sources:
//! - **90% saturation** is the clinical threshold for low blood oxygen (hypoxemia).
//! - **50% saturation:** aviation studies report loss of consciousness as saturation falls
//!   below 50% (Ernsting, 1963).
//! - **0.5 kPa CO₂** is the US OSHA 8-hour exposure limit (0.5%). ISS crews report
//!   problems from 0.36 kPa, likely because without gravity there is no convection to
//!   carry exhaled CO₂ away from the face.
//! - **7 kPa CO₂:** unconsciousness within minutes at 7–10% (US EPA review).
//! - **10 kPa CO₂:** convulsions, coma and death above 10% (Langford, 2005).
//! - **One hour of lethal exposure** is this model's estimate. The literature gives
//!   thresholds for consciousness, not clean survival times.
//!
//! At cabin pressure near sea level, 1% CO₂ is about 1 kPa.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::quantity::{Fraction, Hours, Kilopascals};

/// A straight-line ramp: factor 1 at `full`, factor 0 at `zero`, clamped outside.
///
/// It works in either direction: if `zero` is below `full`, the factor falls as the input
/// falls; if `zero` is above `full`, the factor falls as the input rises.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ramp {
    /// The input value at which the factor is still 1.
    pub full: f64,
    /// The input value at which the factor reaches 0.
    pub zero: f64,
}

impl Ramp {
    /// The factor for input `x`.
    pub fn factor(self, x: f64) -> Fraction {
        Fraction::clamped((x - self.zero) / (self.full - self.zero))
    }
}

/// Capacity factor from blood O₂ saturation.
pub const SATURATION_RAMP: Ramp = Ramp {
    full: 0.90,
    zero: 0.50,
};

/// Capacity factor from cabin CO₂, in kPa.
pub const CO2_RAMP: Ramp = Ramp {
    full: 0.5,
    zero: 7.0,
};

/// Saturation below which exposure counts toward death.
pub const LETHAL_SATURATION: f64 = 0.50;

/// Cabin CO₂ at or above which exposure counts toward death.
pub const LETHAL_CO2: Kilopascals = Kilopascals(10.0);

/// Continuous lethal exposure that kills.
pub const LETHAL_EXPOSURE: Hours = Hours(1.0);

/// A person's capacity given blood saturation and cabin CO₂: the two factors multiplied.
pub fn capacity(saturation: Fraction, co2: Kilopascals) -> Fraction {
    SATURATION_RAMP.factor(saturation.value()) * CO2_RAMP.factor(co2.0)
}

/// Whether blood saturation is low enough to count toward death.
pub fn is_lethal_saturation(saturation: Fraction) -> bool {
    saturation.value() < LETHAL_SATURATION
}

/// Whether cabin CO₂ is high enough to count toward death.
pub fn is_lethal_co2(co2: Kilopascals) -> bool {
    co2 >= LETHAL_CO2
}

/// Bands of cabin CO₂, named by their effect on people.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Co2Band {
    /// No effect.
    Nominal,
    /// Lowers capacity.
    Impairing,
    /// Causes unconsciousness.
    Incapacitating,
    /// Kills within an hour.
    Lethal,
}

impl fmt::Display for Co2Band {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Nominal => "nominal",
            Self::Impairing => "impairing",
            Self::Incapacitating => "incapacitating",
            Self::Lethal => "lethal",
        })
    }
}

/// The band that cabin CO₂ at `co2` falls in.
pub fn co2_band(co2: Kilopascals) -> Co2Band {
    if co2 >= LETHAL_CO2 {
        Co2Band::Lethal
    } else if co2.0 >= CO2_RAMP.zero {
        Co2Band::Incapacitating
    } else if co2.0 > CO2_RAMP.full {
        Co2Band::Impairing
    } else {
        Co2Band::Nominal
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::assert_close;

    #[test]
    fn ramps_work_in_both_directions() {
        assert_eq!(SATURATION_RAMP.factor(0.95), Fraction::ONE);
        assert_close(SATURATION_RAMP.factor(0.70).value(), 0.5, 1e-12);
        assert_eq!(SATURATION_RAMP.factor(0.40), Fraction::ZERO);
        assert_eq!(CO2_RAMP.factor(0.3), Fraction::ONE);
        assert_close(CO2_RAMP.factor(3.75).value(), 0.5, 1e-12);
        assert_eq!(CO2_RAMP.factor(8.0), Fraction::ZERO);
    }

    #[test]
    fn co2_bands_follow_the_thresholds() {
        assert_eq!(co2_band(Kilopascals(0.4)), Co2Band::Nominal);
        assert_eq!(co2_band(Kilopascals(2.0)), Co2Band::Impairing);
        assert_eq!(co2_band(Kilopascals(8.0)), Co2Band::Incapacitating);
        assert_eq!(co2_band(Kilopascals(10.0)), Co2Band::Lethal);
    }
}
