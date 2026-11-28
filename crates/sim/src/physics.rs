//! Physical constants and the laws slice 1 needs: the ideal gas law, Faraday's law and
//! removal from well-mixed air.

use crate::quantity::{CubicMeters, Fraction, JoulesPerMole, Kelvin, Kilopascals, Moles, Volts};

/// The molar gas constant R, in joules per mole per kelvin (exact SI value).
pub const GAS_CONSTANT: f64 = 8.314_462_618;

/// The Faraday constant F: the electric charge of one mole of electrons, in coulombs.
pub const FARADAY_CONSTANT: f64 = 96_485.332_12;

/// Ideal gas law solved for pressure: p = nRT / V.
///
/// This converts what the simulation stores (moles in a volume) into what bodies and
/// machines respond to (pressure). Gases at cabin conditions behave ideally to well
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
    use super::*;
    use crate::test_support::assert_close;

    #[test]
    fn one_kilopascal_of_gas_in_the_cabin_is_about_405_moles() {
        let moles = amount(Kilopascals(1.0), Kelvin(297.2), CubicMeters(1000.0));
        assert_close(moles.0, 404.7, 0.1);
        let back = pressure(moles, Kelvin(297.2), CubicMeters(1000.0));
        assert_close(back.0, 1.0, 1e-12);
    }

    #[test]
    fn processing_the_whole_volume_once_removes_1_minus_1_over_e() {
        let removed = well_mixed_removal(CubicMeters(1000.0), CubicMeters(1000.0));
        assert_close(removed.value(), 1.0 - (-1.0_f64).exp(), 1e-15);
        assert_close(removed.value(), 0.632, 0.001);
    }

    #[test]
    fn electrolysis_at_1_9_volts_costs_about_733_kj_per_mole_of_oxygen() {
        let energy = electrochemical_energy(4.0, Volts(1.9));
        assert_close(energy.0 / 1000.0, 733.3, 0.1);
    }
}
