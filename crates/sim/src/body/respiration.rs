//! How cabin air becomes oxygen in the blood.
//!
//! Three textbook steps, each one a line of code:
//!
//! 1. **Inspired air.** The airways saturate incoming air with water vapor, which takes
//!    6.3 kPa of the total pressure at body temperature, diluting the O₂.
//! 2. **Lung air (alveolar gas equation).** CO₂ leaving the blood takes more room, so lung
//!    O₂ = inspired O₂ − blood CO₂ ÷ RQ. At sea level this gives about 13.9 kPa.
//! 3. **Blood (Severinghaus equation).** Arterial O₂ is about 1 kPa below lung O₂.
//!    Hemoglobin loads O₂ along an S-shaped curve: saturation stays near 97% over a wide
//!    range, then falls steeply once arterial O₂ drops below about 8 kPa.
//!
//! Not modeled yet: breathing faster when CO₂ rises or O₂ falls, acclimatization to low
//! O₂ over weeks, and differences between individuals.

use serde::Serialize;

use super::metabolism;
use crate::quantity::{Fraction, Kilopascals};
use crate::ship::Atmosphere;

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
    let displaced_by_co2 = ARTERIAL_CO2 / metabolism::respiratory_quotient();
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantity::MMHG_PER_KPA;
    use crate::test_support::assert_close;

    fn sea_level() -> Atmosphere {
        Atmosphere {
            o2: Kilopascals(21.2),
            co2: Kilopascals(0.04),
            n2: Kilopascals(80.06),
        }
    }

    #[test]
    fn sea_level_air_gives_textbook_lung_and_blood_values() {
        assert_close(alveolar_o2(&sea_level()).0, 13.9, 0.1);
        let blood = arterial_blood(&sea_level());
        assert_close(blood.arterial_o2.mmhg(), 96.5, 1.0);
        assert_close(blood.saturation.value(), 0.975, 0.002);
    }

    #[test]
    fn saturation_is_half_at_the_textbook_p50() {
        // P50, the pressure at 50% saturation, is about 26.9 mmHg for human blood.
        let half = saturation(Kilopascals(26.86 / MMHG_PER_KPA));
        assert_close(half.value(), 0.5, 0.002);
    }

    #[test]
    fn saturation_is_90_percent_near_60_mmhg() {
        let s = saturation(Kilopascals(60.0 / MMHG_PER_KPA));
        assert_close(s.value(), 0.906, 0.002);
    }
}
