//! The ship: its cabin and the subsystems that keep the cabin habitable.
//!
//! Each subsystem is built from identical replaceable units (see [`mod@unit`]). A subsystem's
//! module holds its design parameters and the physics of what it does; the per-hour
//! behavior lives in [`crate::processes`].

pub mod cabin;
pub mod oxygen_recovery;
pub mod reactor;
pub mod scrubber;
pub mod unit;

use std::fmt;

use serde::{Deserialize, Serialize};

pub use cabin::{Atmosphere, Cabin};
pub use oxygen_recovery::OxygenRecovery;
pub use reactor::Reactor;
pub use scrubber::Scrubber;
pub use unit::{FailureModel, Service, Unit, UnitBank, UnitRef, UnitSpec, UnitState};

use crate::matter::Inventory;

/// The ship's subsystems.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Subsystem {
    /// The fission reactor that supplies electricity.
    Reactor,
    /// The CO₂ scrubber that captures CO₂ from cabin air.
    Scrubber,
    /// O₂ recovery, which turns captured CO₂ back into O₂.
    OxygenRecovery,
}

impl Subsystem {
    /// Every subsystem, in a fixed order.
    pub const ALL: [Self; 3] = [Self::Reactor, Self::Scrubber, Self::OxygenRecovery];

    /// What one of this subsystem's units is called.
    pub fn unit_noun(self) -> &'static str {
        match self {
            Self::Reactor => "convertor",
            Self::Scrubber | Self::OxygenRecovery => "unit",
        }
    }
}

impl fmt::Display for Subsystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Reactor => "reactor",
            Self::Scrubber => "CO₂ scrubber",
            Self::OxygenRecovery => "O₂ recovery",
        })
    }
}

/// The whole ship.
#[derive(Clone, Debug, Serialize)]
pub struct Ship {
    /// The pressurized living space.
    pub cabin: Cabin,
    /// The power source.
    pub reactor: Reactor,
    /// CO₂ removal.
    pub scrubber: Scrubber,
    /// O₂ recovery from captured CO₂.
    pub oxygen_recovery: OxygenRecovery,
    /// CO₂ captured by the scrubber and waiting for O₂ recovery.
    pub accumulator: Inventory,
}

impl Ship {
    /// The units of `subsystem`.
    pub fn units(&self, subsystem: Subsystem) -> &UnitBank {
        match subsystem {
            Subsystem::Reactor => &self.reactor.convertors,
            Subsystem::Scrubber => &self.scrubber.units,
            Subsystem::OxygenRecovery => &self.oxygen_recovery.units,
        }
    }

    /// The units of `subsystem`, for changing their state.
    pub fn units_mut(&mut self, subsystem: Subsystem) -> &mut UnitBank {
        match subsystem {
            Subsystem::Reactor => &mut self.reactor.convertors,
            Subsystem::Scrubber => &mut self.scrubber.units,
            Subsystem::OxygenRecovery => &mut self.oxygen_recovery.units,
        }
    }
}
