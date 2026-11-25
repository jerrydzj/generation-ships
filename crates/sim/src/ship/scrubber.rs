//! The CO₂ scrubber: modeled on the ISS Four Bed CO₂ Scrubber.
//!
//! Fans push cabin air through beds of zeolite, a mineral that traps CO₂; heating a bed
//! releases the trapped CO₂ for O₂ recovery. Each unit processes a fixed airflow and
//! captures all the CO₂ in it, so the amount captured each hour rises with the cabin's
//! CO₂ level. That makes CO₂ settle where capture equals what the crew exhales.

use serde::Serialize;

use super::unit::UnitBank;
use crate::quantity::{CubicMeters, CubicMetersPerHour, Fraction, Hours, Moles, Watts};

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

    /// CO₂ captured over `duration` from a cabin of `cabin_volume` holding `co2` of it.
    ///
    /// In well-mixed air, processing airflow Q removes CO₂ at a rate proportional to the
    /// amount present, so over time t the captured fraction is 1 − e^(−Q·t / V). Using
    /// this exact solution instead of a straight-line estimate means the scrubber can never
    /// capture more CO₂ than the cabin holds, however long the step.
    pub fn capture(
        &self,
        co2: Moles,
        cabin_volume: CubicMeters,
        power_share: Fraction,
        duration: Hours,
    ) -> Moles {
        let airflow = self.airflow_per_unit * (self.units.working() as f64 * power_share.value());
        let processed = airflow * duration;
        co2 * (1.0 - (-(processed / cabin_volume)).exp())
    }
}
