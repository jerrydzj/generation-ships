//! The reactor: modeled on NASA's Kilopower 10 kWe design.
//!
//! A uranium-235 core produces about 43 kW of heat. Sodium heat pipes carry it to eight
//! Stirling convertors, heat engines that drive linear alternators, each making 1.25 kW of
//! electricity. The core regulates itself: as it heats up it expands, more neutrons
//! escape, and power drops, so it follows demand without active control.
//!
//! The design runs 12–15 years without maintenance, and its convertors sit next to the
//! radioactive core, so the crew cannot repair them: a failed convertor stays failed.
//! Fuel use (about 17 g of U-235 a year) and waste heat are not modeled yet.

use serde::Serialize;

use super::unit::UnitBank;
use crate::quantity::Watts;

/// The reactor and its power convertors.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Reactor {
    /// The Stirling convertors.
    pub convertors: UnitBank,
    /// Electricity from one working convertor.
    pub output_per_convertor: Watts,
}

impl Reactor {
    /// Electricity the reactor can supply right now.
    pub fn available_power(&self) -> Watts {
        self.output_per_convertor * self.convertors.working() as f64
    }
}
