//! O₂ recovery: a Bosch reactor plus a water electrolyzer.
//!
//! The Bosch reactor turns captured CO₂ and hydrogen into solid carbon and water; the
//! electrolyzer splits the water into hydrogen (sent back) and O₂ (sent to the cabin).
//! The net effect is CO₂ → C + O₂ (see [`crate::chemistry::Reaction::BoschNet`]).
//!
//! The electrolyzer, a flight-proven design (the ISS Oxygen Generation Assembly), uses
//! nearly all the electricity. Each O₂ molecule takes four electrons, so by Faraday's law
//! a cell at 1.9 V uses 4 × F × 1.9 V ≈ 733 kJ per mole of O₂. The Bosch step releases
//! heat that the machine cannot turn back into electricity, so slice 1 ignores it.
//! The Bosch reactor has only been ground-tested; carbon fouling its catalyst is its main
//! unsolved problem, and slice 1 does not model that either.

use serde::Serialize;

use super::unit::UnitBank;
use crate::matter::Inventory;
use crate::physics;
use crate::quantity::{Fraction, Hours, JoulesPerMole, Moles, MolesPerHour, Volts, Watts};
use crate::time::TICK;

/// Electrons pushed through the electrolysis cell per O₂ molecule released.
pub const ELECTRONS_PER_O2: f64 = 4.0;

/// O₂ recovery.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OxygenRecovery {
    /// The O₂ recovery units.
    pub units: UnitBank,
    /// CO₂ one working unit can process per hour at full power.
    pub capacity_per_unit: MolesPerHour,
    /// Operating voltage of the electrolysis cells.
    pub cell_voltage: Volts,
    /// What is inside the machine: solid carbon from the Bosch reaction builds up here.
    pub contents: Inventory,
}

impl OxygenRecovery {
    /// Electricity used per mole of O₂ recovered.
    pub fn energy_per_mole(&self) -> JoulesPerMole {
        physics::electrochemical_energy(ELECTRONS_PER_O2, self.cell_voltage)
    }

    /// CO₂ the working units can process per hour when given `power_share` of their demand.
    pub fn capacity(&self, power_share: Fraction) -> MolesPerHour {
        self.capacity_per_unit * (self.units.working() as f64 * power_share.value())
    }

    /// Power needed to run all working units at full capacity.
    pub fn power_demand(&self) -> Watts {
        self.power_draw(self.capacity(Fraction::ONE) * TICK, TICK)
    }

    /// Power drawn while processing `processed` CO₂ over `duration`.
    pub fn power_draw(&self, processed: Moles, duration: Hours) -> Watts {
        self.energy_per_mole() * processed / duration
    }
}
