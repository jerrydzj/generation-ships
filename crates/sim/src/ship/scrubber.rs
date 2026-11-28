//! The CO₂ scrubber: modeled on the ISS Four Bed CO₂ Scrubber.
//!
//! Fans push cabin air through beds of zeolite, a mineral that traps CO₂; heating a bed
//! releases the trapped CO₂ for O₂ recovery. Each unit processes a fixed airflow and
//! captures all the CO₂ in it, so the amount captured each hour rises with the cabin's
//! CO₂ level (see [`crate::physics::well_mixed_removal`]). That makes CO₂ settle where
//! capture equals what the crew exhales.

use serde::Serialize;

use super::unit::UnitBank;
use crate::quantity::{CubicMetersPerHour, Fraction, Watts};

/// The CO₂ scrubber.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Scrubber {
    /// The scrubber units.
    pub units: UnitBank,
    /// Cabin air processed per hour by one working unit at full power.
    pub airflow_per_unit: CubicMetersPerHour,
    /// Electricity one working unit draws at full power.
    pub power_per_unit: Watts,
}

impl Scrubber {
    /// Power the scrubber needs to run all working units at full airflow.
    pub fn power_demand(&self) -> Watts {
        self.power_per_unit * self.units.working() as f64
    }

    /// Power drawn when given `power_share` of its demand.
    pub fn power_draw(&self, power_share: Fraction) -> Watts {
        self.power_demand() * power_share.value()
    }

    /// Cabin air processed per hour when given `power_share` of its demand.
    pub fn airflow(&self, power_share: Fraction) -> CubicMetersPerHour {
        self.airflow_per_unit * (self.units.working() as f64 * power_share.value())
    }
}
