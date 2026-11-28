//! Replaceable units and their reliability.
//!
//! Every subsystem is a bank of identical units that are either working or failed. A
//! working unit fails at random with a constant hourly probability set by its mean time
//! between failures (MTBF). Real hardware fails more often when new (manufacturing
//! defects) and when old (wear). A constant rate models the long middle period between
//! those, and it is the assumption NASA uses to plan ISS spare parts.
//!
//! A failed unit returns to service after a fixed amount of hands-on repair work. Crew
//! deliver that work at a speed set by their performance (see [`crate::processes::repairs`]).

use std::fmt;

use serde::Serialize;

use super::Subsystem;
use crate::quantity::Hours;

/// Identifies one unit: which subsystem it belongs to and its position in that bank.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct UnitRef {
    /// The subsystem the unit belongs to.
    pub subsystem: Subsystem,
    /// Position in the subsystem's bank, starting at 0.
    pub index: u32,
}

/// Shows the unit with a 1-based number for people: `CO₂ scrubber unit 2`.
impl fmt::Display for UnitRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} {}",
            self.subsystem,
            self.subsystem.unit_noun(),
            self.index + 1
        )
    }
}

/// Whether the crew can repair a unit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Service {
    /// The crew can repair a failed unit with this much hands-on work at full performance.
    Repairable {
        /// Work needed to repair one failed unit.
        work: Hours,
    },
    /// The crew cannot reach the unit, so a failure is permanent.
    Sealed,
}

/// The design of a bank's units.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct UnitSpec {
    /// Mean time between failures. Infinity means the unit never fails.
    pub mtbf: Hours,
    /// Whether and how units are repaired.
    pub service: Service,
}

/// One replaceable unit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    /// Running normally.
    Working,
    /// Out of service.
    Failed {
        /// Repair work completed so far.
        repair_done: Hours,
    },
}

impl Unit {
    /// Whether the unit is running.
    pub fn is_working(self) -> bool {
        self == Self::Working
    }

    /// Takes the unit out of service with no repair work done.
    pub fn fail(&mut self) {
        *self = Self::Failed {
            repair_done: Hours::ZERO,
        };
    }

    /// Adds `work` toward repairing a failed unit that needs `required` in total.
    /// Returns true if this work completed the repair.
    ///
    /// A tolerance of a few microseconds absorbs floating-point rounding, so that
    /// 24 × (1/3 hour) completes an 8-hour repair instead of falling short by 10⁻¹⁵ h.
    pub fn add_repair_work(&mut self, work: Hours, required: Hours) -> bool {
        const ROUNDING_TOLERANCE: Hours = Hours(1e-9);
        let Self::Failed { repair_done } = self else {
            return false;
        };
        *repair_done += work;
        if *repair_done + ROUNDING_TOLERANCE >= required {
            *self = Self::Working;
            true
        } else {
            false
        }
    }
}

/// A subsystem's identical units.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UnitBank {
    /// The design every unit in the bank shares.
    pub spec: UnitSpec,
    /// The units, in a fixed order.
    pub units: Vec<Unit>,
}

impl UnitBank {
    /// A bank of `count` working units.
    pub fn new(count: u32, spec: UnitSpec) -> Self {
        Self {
            spec,
            units: vec![Unit::Working; count as usize],
        }
    }

    /// How many units are running.
    pub fn working(&self) -> usize {
        self.units.iter().filter(|unit| unit.is_working()).count()
    }

    /// How many units the bank has in total.
    pub fn len(&self) -> usize {
        self.units.len()
    }

    /// Whether the bank has no units at all.
    pub fn is_empty(&self) -> bool {
        self.units.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_unit_returns_to_service_once_enough_work_is_done() {
        let mut unit = Unit::Working;
        unit.fail();
        assert!(!unit.add_repair_work(Hours(5.0), Hours(8.0)));
        assert!(unit.add_repair_work(Hours(3.0), Hours(8.0)));
        assert!(unit.is_working());
    }
}
