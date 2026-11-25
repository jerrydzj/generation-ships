//! Physical constants and the two laws slice 1 needs: the ideal gas law and Faraday's law.

use crate::quantity::{CubicMeters, JoulesPerMole, Kelvin, Kilopascals, Moles, Volts};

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
    fn electrolysis_at_1_9_volts_costs_about_733_kj_per_mole_of_oxygen() {
        let energy = electrochemical_energy(4.0, Volts(1.9));
        assert_close(energy.0 / 1000.0, 733.3, 0.1);
    }
}
