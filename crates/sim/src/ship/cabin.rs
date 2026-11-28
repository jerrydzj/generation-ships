//! The cabin: one sealed, well-mixed volume of air.
//!
//! The cabin holds its air as amounts of each gas and turns them into pressures.

use serde::{Deserialize, Serialize};

use crate::chemistry::Substance;
use crate::matter::Inventory;
use crate::physics;
use crate::quantity::{CubicMeters, Kelvin, Kilopascals};

/// The pressurized living space.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Cabin {
    /// Air volume.
    pub volume: CubicMeters,
    /// Air temperature. Fixed in slice 1; the heat slice will make it change.
    pub temperature: Kelvin,
    /// The air: the amount of each gas.
    pub air: Inventory,
}

/// The cabin air's partial pressures at one moment.
///
/// Partial pressure is the share of total air pressure that one gas contributes, in
/// proportion to its share of the molecules (Dalton's law). Bodies respond to partial
/// pressure, because gas crosses from the lungs into the blood by diffusion, which is
/// driven by differences in partial pressure.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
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

impl Cabin {
    /// The air's partial pressures, computed from its gas amounts.
    pub fn atmosphere(&self) -> Atmosphere {
        let pressure =
            |substance| physics::pressure(self.air.get(substance), self.temperature, self.volume);
        Atmosphere {
            o2: pressure(Substance::O2),
            co2: pressure(Substance::CO2),
            n2: pressure(Substance::N2),
        }
    }
}
