//! The cabin: one sealed, well-mixed volume of air.
//!
//! The cabin's gases live in the ledger under [`Account::Cabin`]; this module holds the
//! cabin's fixed properties and turns its gas amounts into pressures.

use serde::{Deserialize, Serialize};

use crate::chemistry::Substance;
use crate::ledger::{Account, Ledger};
use crate::physics;
use crate::quantity::{CubicMeters, Kelvin, Kilopascals};

/// The cabin's fixed properties.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Cabin {
    /// Air volume.
    pub volume: CubicMeters,
    /// Air temperature. Fixed in slice 1; the heat slice will make it change.
    pub temperature: Kelvin,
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
    /// The cabin's current air, computed from the gas amounts in the ledger.
    pub fn atmosphere(&self, ledger: &Ledger) -> Atmosphere {
        let pressure = |substance| {
            physics::pressure(
                ledger.balance(Account::Cabin, substance),
                self.temperature,
                self.volume,
            )
        };
        Atmosphere {
            o2: pressure(Substance::O2),
            co2: pressure(Substance::CO2),
            n2: pressure(Substance::N2),
        }
    }
}
