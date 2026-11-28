//! The ship: its cabin and the subsystems that keep the cabin habitable.
//!
//! Each subsystem is a bank of identical replaceable units ([`UnitBank`]). This module
//! holds each subsystem's design and the properties that follow from it, such as the power
//! it needs; what the machines do each hour is up to the processes.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::foundation::quantities::{
    CubicMeters, CubicMetersPerHour, Fraction, Hours, JoulesPerMole, Kelvin, Moles, MolesPerHour,
    Volts, Watts,
};
use crate::laws::chemistry::{ELECTRONS_PER_O2, Substance};
use crate::laws::physics::{self, Atmosphere};
use crate::state::matter::Inventory;

/// The ship's subsystems.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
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
    /// The bank of units of `subsystem`.
    pub fn bank(&self, subsystem: Subsystem) -> &UnitBank {
        match subsystem {
            Subsystem::Reactor => &self.reactor.bank,
            Subsystem::Scrubber => &self.scrubber.bank,
            Subsystem::OxygenRecovery => &self.oxygen_recovery.bank,
        }
    }

    /// The bank of units of `subsystem`, for changing their state.
    pub(super) fn bank_mut(&mut self, subsystem: Subsystem) -> &mut UnitBank {
        match subsystem {
            Subsystem::Reactor => &mut self.reactor.bank,
            Subsystem::Scrubber => &mut self.scrubber.bank,
            Subsystem::OxygenRecovery => &mut self.oxygen_recovery.bank,
        }
    }
}

/// The pressurized living space: one sealed, well-mixed volume of air.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Cabin {
    /// Air volume.
    pub volume: CubicMeters,
    /// Air temperature. Fixed in slice 1; the heat slice will make it change.
    pub temperature: Kelvin,
    /// The air: the amount of each gas.
    pub air: Inventory,
}

impl Cabin {
    /// A cabin of `volume` at `temperature`, holding air with the partial pressures `air`.
    pub fn new(volume: CubicMeters, temperature: Kelvin, air: &Atmosphere) -> Self {
        let amount = |pressure| physics::amount(pressure, temperature, volume);
        Self {
            volume,
            temperature,
            air: Inventory::new(&[
                (Substance::O2, amount(air.o2)),
                (Substance::CO2, amount(air.co2)),
                (Substance::N2, amount(air.n2)),
            ]),
        }
    }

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

/// The reactor, modeled on NASA's Kilopower 10 kWe design.
///
/// A uranium-235 core produces about 43 kW of heat. Sodium heat pipes carry it to eight
/// Stirling convertors, heat engines that drive linear alternators, each making 1.25 kW of
/// electricity. The core regulates itself: as it heats up it expands, more neutrons
/// escape, and power drops, so it follows demand without active control.
///
/// The design runs 12–15 years without maintenance, and its convertors sit next to the
/// radioactive core, so the crew cannot repair them: a failed convertor stays failed.
/// Fuel use (about 17 g of U-235 a year) and waste heat are not modeled yet.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Reactor {
    /// The Stirling convertors.
    pub bank: UnitBank,
    /// Electricity from one working convertor.
    pub output_per_convertor: Watts,
}

impl Reactor {
    /// Electricity the reactor can supply right now.
    pub fn available_power(&self) -> Watts {
        self.output_per_convertor * self.bank.working() as f64
    }
}

/// The CO₂ scrubber, modeled on the ISS Four Bed CO₂ Scrubber.
///
/// Fans push cabin air through beds of zeolite, a mineral that traps CO₂; heating a bed
/// releases the trapped CO₂ for O₂ recovery. Each unit processes a fixed airflow and
/// captures all the CO₂ in it, so the amount captured each hour rises with the cabin's
/// CO₂ level (see [`physics::well_mixed_removal`]). That makes CO₂ settle where capture
/// equals what the crew exhales.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Scrubber {
    /// The scrubber units.
    pub bank: UnitBank,
    /// Cabin air processed per hour by one working unit at full power.
    pub airflow_per_unit: CubicMetersPerHour,
    /// Electricity one working unit draws at full power.
    pub power_per_unit: Watts,
}

impl Scrubber {
    /// Power the scrubber needs to run all working units at full airflow.
    pub fn power_demand(&self) -> Watts {
        self.power_per_unit * self.bank.working() as f64
    }

    /// Power drawn when given `power_share` of its demand.
    pub fn power_draw(&self, power_share: Fraction) -> Watts {
        self.power_demand() * power_share.value()
    }

    /// Cabin air processed per hour when given `power_share` of its demand.
    pub fn airflow(&self, power_share: Fraction) -> CubicMetersPerHour {
        self.airflow_per_unit * (self.bank.working() as f64 * power_share.value())
    }
}

/// O₂ recovery: a Bosch reactor plus a water electrolyzer.
///
/// The Bosch reactor turns captured CO₂ and hydrogen into solid carbon and water; the
/// electrolyzer splits the water into hydrogen (sent back) and O₂ (sent to the cabin).
/// The net effect is CO₂ → C + O₂ (see [`crate::laws::chemistry::Reaction::BoschNet`]).
///
/// The electrolyzer, a flight-proven design (the ISS Oxygen Generation Assembly), uses
/// nearly all the electricity. Each O₂ molecule takes four electrons, so by Faraday's law
/// a cell at 1.9 V uses 4 × F × 1.9 V ≈ 733 kJ per mole of O₂. The Bosch step releases
/// heat that the machine cannot turn back into electricity, so slice 1 ignores it.
/// The Bosch reactor has only been ground-tested; carbon fouling its catalyst is its main
/// unsolved problem, and slice 1 does not model that either.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OxygenRecovery {
    /// The O₂ recovery units.
    pub bank: UnitBank,
    /// CO₂ one working unit can process per hour at full power.
    pub throughput_per_unit: MolesPerHour,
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
    pub fn throughput(&self, power_share: Fraction) -> MolesPerHour {
        self.throughput_per_unit * (self.bank.working() as f64 * power_share.value())
    }

    /// Power needed to run all working units at full throughput.
    pub fn power_demand(&self) -> Watts {
        self.energy_per_mole() * self.throughput(Fraction::ONE)
    }

    /// Power drawn while processing `processed` CO₂ over `duration`.
    pub fn power_draw(&self, processed: Moles, duration: Hours) -> Watts {
        self.energy_per_mole() * processed / duration
    }
}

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
        repair_work: Hours,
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
    pub(super) fn fail(&mut self) {
        *self = Self::Failed {
            repair_done: Hours::ZERO,
        };
    }

    /// Adds `work` toward repairing a failed unit that needs `required` in total.
    /// Returns true if this work completed the repair.
    ///
    /// A tolerance of a few microseconds absorbs floating-point rounding, so that
    /// 24 × (1/3 hour) completes an 8-hour repair instead of falling short by 10⁻¹⁵ h.
    pub(super) fn add_repair_work(&mut self, work: Hours, required: Hours) -> bool {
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
///
/// Each unit is working or failed. A failed unit returns to service after a fixed amount
/// of hands-on repair work, which crew deliver at a speed set by their performance.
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
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::state::fixtures;

    #[test]
    fn a_unit_returns_to_service_once_enough_work_is_done() {
        let mut unit = Unit::Working;
        unit.fail();
        assert!(!unit.add_repair_work(Hours(5.0), Hours(8.0)));
        assert!(unit.add_repair_work(Hours(3.0), Hours(8.0)));
        assert!(unit.is_working());
    }

    #[test]
    fn twenty_four_thirds_of_an_hour_finish_an_eight_hour_repair() {
        // 24 × (8/24 h) falls short of 8 h by about 10⁻¹⁵ h in floating point.
        let mut unit = Unit::Working;
        unit.fail();
        let finished_on = (1..=24).find(|_| unit.add_repair_work(Hours(8.0 / 24.0), Hours(8.0)));
        assert_eq!(finished_on, Some(24));
    }

    #[test]
    fn throughput_and_power_follow_working_units_and_power_share() {
        let mut ship = fixtures::ship();
        let half = Fraction::clamped(0.5);
        assert_abs_diff_eq!(ship.scrubber.airflow(half).0, 36.4, epsilon = 1e-12);
        assert_abs_diff_eq!(ship.scrubber.power_draw(half).0, 700.0, epsilon = 1e-12);

        ship.oxygen_recovery.bank.units[0].fail();
        let throughput = ship.oxygen_recovery.throughput(Fraction::ONE);
        assert_abs_diff_eq!(throughput.0, 4.0, epsilon = 1e-12);

        for convertor in ship.reactor.bank.units.iter_mut().take(6) {
            convertor.fail();
        }
        assert_abs_diff_eq!(ship.reactor.available_power().0, 2500.0, epsilon = 1e-12);
    }

    #[test]
    fn power_demand_follows_the_design() {
        let ship = fixtures::ship();
        // Two scrubber units at 700 W each.
        assert_abs_diff_eq!(ship.scrubber.power_demand().0, 1400.0, epsilon = 1e-9);
        // Two O₂ recovery units at 4 mol/h: 8 mol/h × 4 × 96,485 C/mol × 1.9 V ÷ 3,600 s.
        assert_abs_diff_eq!(ship.oxygen_recovery.power_demand().0, 1629.5, epsilon = 0.1);
    }

    #[test]
    fn the_cabin_reports_the_pressures_of_its_air() {
        let air = fixtures::cabin().atmosphere();
        let expected = fixtures::sea_level_air();
        assert_abs_diff_eq!(air.o2.0, expected.o2.0, epsilon = 1e-12);
        assert_abs_diff_eq!(air.co2.0, expected.co2.0, epsilon = 1e-12);
        assert_abs_diff_eq!(air.n2.0, expected.n2.0, epsilon = 1e-12);
    }
}
