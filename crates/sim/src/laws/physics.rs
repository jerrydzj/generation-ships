//! Physical constants and the laws slice 1 needs: partial pressures, the ideal gas law,
//! Faraday's law and removal from well-mixed air.

use serde::Serialize;

use crate::foundation::quantities::{
    CubicMeters, Fraction, JoulesPerMole, Kelvin, Kilopascals, Moles, Volts,
};

/// The Avogadro constant, in particles per mole (exact since the 2019 SI redefinition).
const AVOGADRO_CONSTANT: f64 = 6.022_140_76e23;

/// The molar gas constant R, in joules per mole per kelvin: the Boltzmann constant
/// (1.380649 × 10⁻²³ J/K, exact in the SI) times the Avogadro constant.
pub const GAS_CONSTANT: f64 = 1.380_649e-23 * AVOGADRO_CONSTANT;

/// The Faraday constant F, the electric charge of one mole of electrons, in coulombs: the
/// elementary charge (1.602176634 × 10⁻¹⁹ C, exact in the SI) times the Avogadro constant.
pub const FARADAY_CONSTANT: f64 = 1.602_176_634e-19 * AVOGADRO_CONSTANT;

/// The partial pressures of a body of air, such as the cabin's.
///
/// Partial pressure is the share of total air pressure that one gas contributes, in
/// proportion to its share of the molecules (Dalton's law). Bodies respond to partial
/// pressure, because gas crosses from the lungs into the blood by diffusion, which is
/// driven by differences in partial pressure.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Atmosphere {
    /// Oxygen partial pressure.
    pub o2: Kilopascals,
    /// Carbon dioxide partial pressure.
    pub co2: Kilopascals,
    /// Nitrogen partial pressure.
    pub n2: Kilopascals,
}

impl Atmosphere {
    /// Total pressure: the sum of the partial pressures.
    pub fn total(&self) -> Kilopascals {
        self.o2 + self.co2 + self.n2
    }
}

/// Ideal gas law solved for pressure: p = nRT / V.
///
/// This converts what the simulation stores (moles in a volume) into what bodies and
/// machines respond to (pressure). Gases at room conditions behave ideally to well
/// under 1%.
pub fn pressure(amount: Moles, temperature: Kelvin, volume: CubicMeters) -> Kilopascals {
    let pascals = amount.0 * GAS_CONSTANT * temperature.0 / volume.0;
    Kilopascals(pascals / 1000.0)
}

/// Ideal gas law solved for amount: n = pV / RT.
pub fn amount(pressure: Kilopascals, temperature: Kelvin, volume: CubicMeters) -> Moles {
    let pascals = pressure.0 * 1000.0;
    Moles(pascals * volume.0 / (GAS_CONSTANT * temperature.0))
}

/// Faraday's law: electrical energy per mole of product = electrons per molecule × F × V.
///
/// Splitting water releases one O₂ molecule per four electrons pushed through the cell,
/// so at cell voltage V each mole of O₂ costs 4·F·V joules.
pub fn electrochemical_energy(electrons_per_molecule: f64, cell_voltage: Volts) -> JoulesPerMole {
    JoulesPerMole(electrons_per_molecule * FARADAY_CONSTANT * cell_voltage.0)
}

/// The share of a gas removed from well-mixed air of `volume` by a device that strips the
/// gas completely from `processed` of that air.
///
/// In well-mixed air, the device removes the gas at a rate proportional to the amount
/// present, so the amount decays exponentially and the share removed is
/// 1 − e^(−processed / volume). This exact solution, unlike a straight-line estimate,
/// can never remove more than the air holds, however long the step.
pub fn well_mixed_removal(processed: CubicMeters, volume: CubicMeters) -> Fraction {
    Fraction::clamped(1.0 - (-(processed / volume)).exp())
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;

    use super::*;

    #[test]
    fn one_kilopascal_of_gas_in_the_cabin_is_about_405_moles() {
        let moles = amount(Kilopascals(1.0), Kelvin(297.2), CubicMeters(1000.0));
        assert_abs_diff_eq!(moles.0, 404.7, epsilon = 0.1);
        let back = pressure(moles, Kelvin(297.2), CubicMeters(1000.0));
        assert_abs_diff_eq!(back.0, 1.0, epsilon = 1e-12);
    }

    #[test]
    fn electrolysis_at_1_9_volts_costs_about_733_kj_per_mole_of_oxygen() {
        let energy = electrochemical_energy(4.0, Volts(1.9));
        assert_abs_diff_eq!(energy.0 / 1000.0, 733.3, epsilon = 0.1);
    }

    #[test]
    fn processing_the_whole_volume_once_removes_63_percent() {
        // 1 − 1/e ≈ 0.632: the classic result for one volume of well-mixed air processed.
        let removed = well_mixed_removal(CubicMeters(1000.0), CubicMeters(1000.0));
        assert_abs_diff_eq!(removed.value(), 0.632, epsilon = 0.001);
    }

    #[test]
    fn partial_pressures_add_up_to_the_total() {
        let air = Atmosphere {
            o2: Kilopascals(21.2),
            co2: Kilopascals(0.04),
            n2: Kilopascals(80.06),
        };
        assert_abs_diff_eq!(air.total().0, 101.3, epsilon = 1e-9);
    }
}
