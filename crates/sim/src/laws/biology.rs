//! Human biology: how much a person breathes, how air becomes blood oxygen, and what the
//! body tolerates.
//!
//! ## Metabolism
//!
//! Values are from NASA's Life Support Baseline Values and Assumptions Document (BVAD),
//! Rev 2 (February 2022), Table 3-31. They describe an 82 kg reference astronaut who
//! exercises 90 minutes a day, averaged over a full day.
//!
//! The body burns food with O₂ and gives off CO₂ and water. The ratio of CO₂ out to O₂ in
//! is the respiratory quotient (RQ): 1.0 for pure carbohydrate, 0.7 for pure fat. The
//! BVAD values give a daily average of 0.88, so 12% of the oxygen breathed in does not
//! come back out as CO₂; it leaves the body bound in water.
//!
//! ## Respiration
//!
//! Cabin air becomes oxygen in the blood in three textbook steps, each one a line of code:
//!
//! 1. **Inspired air.** The airways saturate incoming air with water vapor, which takes
//!    6.3 kPa of the total pressure at body temperature, diluting the O₂.
//! 2. **Lung air (alveolar gas equation).** CO₂ leaving the blood takes more room, so lung
//!    O₂ = inspired O₂ − blood CO₂ ÷ RQ. At sea level this gives about 13.9 kPa.
//! 3. **Blood (Severinghaus equation).** Arterial O₂ is about 1 kPa below lung O₂.
//!    Hemoglobin loads O₂ along an S-shaped curve: saturation stays near 97% over a wide
//!    range, then falls steeply once arterial O₂ drops below about 8 kPa.
//!
//! The normal values these steps use (47 mmHg of water vapor at 37 °C, 40 mmHg of arterial
//! CO₂ and a 5–10 mmHg gap between lung and arterial O₂) are textbook physiology (West and
//! Luks, *West's Respiratory Physiology: The Essentials*).
//!
//! Not modeled yet: breathing faster when CO₂ rises or O₂ falls, acclimatization to low
//! O₂ over weeks, and differences between individuals.
//!
//! ## Tolerance
//!
//! Blood oxygen and the CO₂ in the air limit what a person can do, and kill:
//!
//! | Measure | Full capacity | Capacity falls linearly to 0 | Death |
//! |---|---|---|---|
//! | Blood O₂ saturation | ≥ 90% | 90% → 50% | below 50% for 1 hour |
//! | CO₂ in the air | ≤ 0.5 kPa | 0.5 → 7 kPa | ≥ 10 kPa for 1 hour |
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
//! - **One hour of lethal exposure** is this model's estimate (`PLACEHOLDER`). The
//!   literature gives thresholds for consciousness, not clean survival times.
//!
//! At sea-level pressure, 1% CO₂ is about 1 kPa.

use std::fmt;

use serde::Serialize;

use crate::foundation::quantities::{Fraction, Hours, Kilograms, Kilopascals, MolesPerHour};
use crate::foundation::time::DAY;
use crate::laws::chemistry::Substance;
use crate::laws::physics::Atmosphere;

// Metabolism.

/// O₂ consumed per person per day (BVAD Rev 2, Table 3-31).
pub const O2_CONSUMED_PER_DAY: Kilograms = Kilograms(0.895);

/// CO₂ produced per person per day (BVAD Rev 2, Table 3-31).
pub const CO2_PRODUCED_PER_DAY: Kilograms = Kilograms(1.085);

/// O₂ one person consumes per hour.
pub fn o2_consumption() -> MolesPerHour {
    Substance::O2.amount_in(O2_CONSUMED_PER_DAY) / DAY
}

/// CO₂ one person produces per hour.
pub fn co2_production() -> MolesPerHour {
    Substance::CO2.amount_in(CO2_PRODUCED_PER_DAY) / DAY
}

/// Moles of CO₂ given off per mole of O₂ consumed.
pub fn respiratory_quotient() -> f64 {
    co2_production() / o2_consumption()
}

// Respiration.

/// Water vapor pressure in the airways at 37 °C (47 mmHg).
pub const LUNG_WATER_VAPOR: Kilopascals = Kilopascals(6.3);

/// Normal arterial CO₂ pressure (40 mmHg).
pub const ARTERIAL_CO2: Kilopascals = Kilopascals(5.3);

/// Normal gap between lung and arterial O₂ in a healthy adult (about 5–10 mmHg).
pub const ALVEOLAR_ARTERIAL_GAP: Kilopascals = Kilopascals(1.0);

/// Oxygen in the arterial blood.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Blood {
    /// Partial pressure of O₂ dissolved in arterial blood.
    pub arterial_o2: Kilopascals,
    /// Share of hemoglobin carrying O₂: the number a pulse oximeter shows.
    pub saturation: Fraction,
}

/// O₂ pressure of air after the airways humidify it.
pub fn inspired_o2(air: &Atmosphere) -> Kilopascals {
    let total = air.total();
    if total <= LUNG_WATER_VAPOR {
        return Kilopascals::ZERO;
    }
    air.o2 * ((total - LUNG_WATER_VAPOR) / total)
}

/// O₂ pressure in the lungs' air sacs (alveolar gas equation).
pub fn alveolar_o2(air: &Atmosphere) -> Kilopascals {
    let displaced_by_co2 = ARTERIAL_CO2 / respiratory_quotient();
    (inspired_o2(air) - displaced_by_co2).max(Kilopascals::ZERO)
}

/// Arterial blood oxygen for a person breathing `air`.
pub fn arterial_blood(air: &Atmosphere) -> Blood {
    let arterial_o2 = (alveolar_o2(air) - ALVEOLAR_ARTERIAL_GAP).max(Kilopascals::ZERO);
    Blood {
        arterial_o2,
        saturation: saturation(arterial_o2),
    }
}

/// Hemoglobin O₂ saturation at arterial O₂ pressure `arterial_o2`.
///
/// Severinghaus (1979) fitted this curve to human blood:
/// S = 1 / (1 + 23,400 / (P³ + 150·P)), with P in mmHg.
pub fn saturation(arterial_o2: Kilopascals) -> Fraction {
    let p = arterial_o2.mmhg();
    if p <= 0.0 {
        return Fraction::ZERO;
    }
    Fraction::clamped(1.0 / (1.0 + 23_400.0 / (p.powi(3) + 150.0 * p)))
}

// Tolerance.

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

/// Capacity factor from the CO₂ in the air, in kPa.
pub const CO2_RAMP: Ramp = Ramp {
    full: 0.5,
    zero: 7.0,
};

/// Saturation below which exposure counts toward death.
pub const LETHAL_SATURATION: f64 = 0.50;

/// CO₂ in the air at or above which exposure counts toward death.
pub const LETHAL_CO2: Kilopascals = Kilopascals(10.0);

/// Continuous lethal exposure that kills. PLACEHOLDER: this model's estimate (see the
/// module docs).
pub const LETHAL_EXPOSURE: Hours = Hours(1.0);

/// A person's capacity given blood saturation and the CO₂ in the air: the two factors
/// multiplied.
pub fn capacity(saturation: Fraction, co2: Kilopascals) -> Fraction {
    SATURATION_RAMP.factor(saturation.value()) * CO2_RAMP.factor(co2.0)
}

/// Whether blood saturation is low enough to count toward death.
pub fn is_lethal_saturation(saturation: Fraction) -> bool {
    saturation.value() < LETHAL_SATURATION
}

/// Whether the CO₂ in the air is high enough to count toward death.
pub fn is_lethal_co2(co2: Kilopascals) -> bool {
    co2 >= LETHAL_CO2
}

/// Bands of CO₂ in the air, named by their effect on people.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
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

/// The band that CO₂ at `co2` falls in.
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

/// Why a person died.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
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

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::foundation::quantities::MMHG_PER_KPA;

    fn sea_level() -> Atmosphere {
        Atmosphere {
            o2: Kilopascals(21.2),
            co2: Kilopascals(0.04),
            n2: Kilopascals(80.06),
        }
    }

    #[test]
    fn bvad_rates_convert_to_moles() {
        assert_abs_diff_eq!(o2_consumption().0 * 24.0, 27.97, epsilon = 0.01);
        assert_abs_diff_eq!(co2_production().0 * 24.0, 24.65, epsilon = 0.01);
        assert_abs_diff_eq!(respiratory_quotient(), 0.881, epsilon = 0.001);
    }

    #[test]
    fn sea_level_air_gives_normal_blood_values() {
        // Normal arterial blood: O₂ pressure 75–100 mmHg and O₂ saturation 95–100%
        // (MedlinePlus, "Blood gases").
        let blood = arterial_blood(&sea_level());
        let arterial_o2 = blood.arterial_o2.mmhg();
        assert!((75.0..=100.0).contains(&arterial_o2), "{arterial_o2} mmHg");
        let saturation = blood.saturation.value();
        assert!(
            (0.95..=1.0).contains(&saturation),
            "saturation {saturation}"
        );
    }

    #[test]
    fn the_alveolar_gas_equation_matches_a_hand_calculation() {
        // Inspired O₂ is 21.2 × (101.3 − 6.3) / 101.3 = 19.882 kPa. CO₂ leaving the blood
        // takes 5.3 / 0.8814 = 6.013 kPa of that, leaving 13.869 kPa in the lungs.
        assert_abs_diff_eq!(alveolar_o2(&sea_level()).0, 13.869, epsilon = 0.001);
    }

    #[test]
    fn saturation_is_half_at_the_textbook_p50() {
        // P50, the pressure at 50% saturation, is about 26.8 mmHg for human blood.
        let half = saturation(Kilopascals(26.8 / MMHG_PER_KPA));
        assert_abs_diff_eq!(half.value(), 0.5, epsilon = 0.005);
    }

    #[test]
    fn saturation_is_90_percent_at_60_mmhg() {
        // The clinical rule of thumb: an arterial O₂ of 60 mmHg gives 90% saturation.
        let ninety = saturation(Kilopascals(60.0 / MMHG_PER_KPA));
        assert_abs_diff_eq!(ninety.value(), 0.90, epsilon = 0.01);
    }

    #[test]
    fn ramps_work_in_both_directions() {
        assert_eq!(SATURATION_RAMP.factor(0.95), Fraction::ONE);
        assert_abs_diff_eq!(SATURATION_RAMP.factor(0.70).value(), 0.5, epsilon = 1e-12);
        assert_eq!(SATURATION_RAMP.factor(0.40), Fraction::ZERO);
        assert_eq!(CO2_RAMP.factor(0.3), Fraction::ONE);
        assert_abs_diff_eq!(CO2_RAMP.factor(3.75).value(), 0.5, epsilon = 1e-12);
        assert_eq!(CO2_RAMP.factor(8.0), Fraction::ZERO);
    }

    #[test]
    fn capacity_multiplies_the_two_factors() {
        let half_saturation = Fraction::clamped(0.70);
        let capacity = capacity(half_saturation, Kilopascals(3.75));
        assert_abs_diff_eq!(capacity.value(), 0.25, epsilon = 1e-12);
    }

    #[test]
    fn co2_bands_follow_the_thresholds() {
        assert_eq!(co2_band(Kilopascals(0.4)), Co2Band::Nominal);
        assert_eq!(co2_band(Kilopascals(2.0)), Co2Band::Impairing);
        assert_eq!(co2_band(Kilopascals(8.0)), Co2Band::Incapacitating);
        assert_eq!(co2_band(Kilopascals(10.0)), Co2Band::Lethal);
    }
}
