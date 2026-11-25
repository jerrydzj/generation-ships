//! How much O₂ a person uses and how much CO₂ they give off.
//!
//! Values are from NASA's Life Support Baseline Values and Assumptions Document (BVAD),
//! Rev 2 (February 2022), Table 3-31. They describe an 82 kg reference astronaut who
//! exercises 90 minutes a day, averaged over a full day.
//!
//! The body burns food with O₂ and gives off CO₂ and water. The ratio of CO₂ out to O₂ in
//! is the respiratory quotient (RQ): 1.0 for pure carbohydrate, 0.7 for pure fat. The
//! BVAD values give a daily average of 0.88, so 12% of the oxygen breathed in does not
//! come back out as CO₂; it leaves the body bound in water.

use crate::chemistry::Substance;
use crate::quantity::{Kilograms, MolesPerHour};
use crate::time::DAY;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::assert_close;

    #[test]
    fn bvad_values_convert_to_moles() {
        assert_close(o2_consumption().0 * 24.0, 27.97, 0.01);
        assert_close(co2_production().0 * 24.0, 24.65, 0.01);
        assert_close(respiratory_quotient(), 0.881, 0.001);
    }
}
