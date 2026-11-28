//! Scenarios: the design choices and starting conditions for one voyage.
//!
//! A scenario holds everything a player or experimenter may choose: the ship's design,
//! its starting air and its crew. Laws of nature (physics, chemistry, physiology) live in
//! code instead, so no scenario can change them.
//!
//! The format is deliberately separate from [`World`]: the file can evolve (new fields,
//! friendlier units) without touching the simulation's state types. Field names carry
//! their units, as in `volume_m3`, because the file format has no notion of units.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::Deserialize;

use crate::foundation::time::{DAY, Tick};
use crate::foundation::units::{
    CubicMeters, CubicMetersPerHour, Fraction, Hours, Kelvin, Kilopascals, MolesPerHour, Volts,
    Watts,
};
use crate::laws::chemistry::{Atoms, Substance};
use crate::laws::physics;
use crate::state::crew::{Body, Crew, Person, PersonId};
use crate::state::matter::Inventory;
use crate::state::ship::{
    Cabin, OxygenRecovery, Reactor, Scrubber, Service, Ship, Subsystem, UnitBank, UnitSpec,
};
use crate::state::world::World;

/// The design choices and starting conditions for one voyage.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    /// A short name for the scenario.
    pub name: String,
    /// The pressurized living space.
    pub cabin: CabinDesign,
    /// The power source.
    pub reactor: ReactorDesign,
    /// CO₂ removal.
    pub scrubber: ScrubberDesign,
    /// O₂ recovery.
    pub oxygen_recovery: OxygenRecoveryDesign,
    /// The people aboard.
    pub crew: CrewPlan,
}

/// The cabin and its starting air.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CabinDesign {
    /// Air volume.
    pub volume_m3: CubicMeters,
    /// Air temperature.
    pub temperature_k: Kelvin,
    /// Starting partial pressure of each gas.
    pub air_kpa: AirComposition,
}

/// Partial pressure of each gas.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AirComposition {
    /// Oxygen.
    pub o2: Kilopascals,
    /// Carbon dioxide.
    pub co2: Kilopascals,
    /// Nitrogen.
    pub n2: Kilopascals,
}

/// The reactor design.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReactorDesign {
    /// How many Stirling convertors.
    pub convertors: u32,
    /// Electricity from one convertor.
    pub output_per_convertor_w: Watts,
    /// Mean time between failures of one convertor.
    pub convertor_mtbf_h: Hours,
}

/// The CO₂ scrubber design.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScrubberDesign {
    /// How many scrubber units.
    pub units: u32,
    /// Cabin air one unit processes per hour.
    pub airflow_per_unit_m3_per_h: CubicMetersPerHour,
    /// Electricity one unit draws.
    pub power_per_unit_w: Watts,
    /// Mean time between failures of one unit.
    pub mtbf_h: Hours,
    /// Hands-on work to repair one unit at full performance.
    pub repair_work_h: Hours,
}

/// The O₂ recovery design.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OxygenRecoveryDesign {
    /// How many O₂ recovery units.
    pub units: u32,
    /// CO₂ one unit can process per hour.
    pub throughput_per_unit_mol_per_h: MolesPerHour,
    /// Electrolysis cell voltage.
    pub cell_voltage_v: Volts,
    /// Mean time between failures of one unit.
    pub mtbf_h: Hours,
    /// Hands-on work to repair one unit at full performance.
    pub repair_work_h: Hours,
}

/// The crew and how they work.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewPlan {
    /// Hours of assigned work per day.
    pub work_hours_per_day: Hours,
    /// The people aboard.
    pub members: Vec<CrewMember>,
}

/// One person in the starting crew.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrewMember {
    /// Their name.
    pub name: String,
    /// The subsystem they maintain, if any.
    #[serde(default)]
    pub assignment: Option<Subsystem>,
    /// Proficiency at each subsystem's work, from 0 to 1.
    pub proficiency: BTreeMap<Subsystem, Fraction>,
}

/// A scenario value that cannot describe a real voyage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScenarioError {
    /// The offending field, as a path such as `scrubber.units`.
    pub field: String,
    /// What is wrong with it.
    pub problem: String,
}

impl fmt::Display for ScenarioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid scenario: `{}` {}", self.field, self.problem)
    }
}

impl std::error::Error for ScenarioError {}

impl Scenario {
    /// Checks the scenario and builds the world at launch.
    ///
    /// # Errors
    /// Describes the first value that cannot describe a real voyage.
    pub fn build(&self) -> Result<World, ScenarioError> {
        self.validate()?;

        let (volume, temperature) = (self.cabin.volume_m3, self.cabin.temperature_k);
        let air = &self.cabin.air_kpa;
        let amount = |pressure| physics::amount(pressure, temperature, volume);
        let cabin = Cabin {
            volume,
            temperature,
            air: Inventory::new(&[
                (Substance::O2, amount(air.o2)),
                (Substance::CO2, amount(air.co2)),
                (Substance::N2, amount(air.n2)),
            ]),
        };
        let launch_air = cabin.atmosphere();

        let ship = Ship {
            cabin,
            reactor: Reactor {
                convertors: UnitBank::new(
                    self.reactor.convertors,
                    UnitSpec {
                        mtbf: self.reactor.convertor_mtbf_h,
                        service: Service::Sealed,
                    },
                ),
                output_per_convertor: self.reactor.output_per_convertor_w,
            },
            scrubber: Scrubber {
                units: repairable_bank(
                    self.scrubber.units,
                    self.scrubber.mtbf_h,
                    self.scrubber.repair_work_h,
                ),
                airflow_per_unit: self.scrubber.airflow_per_unit_m3_per_h,
                power_per_unit: self.scrubber.power_per_unit_w,
            },
            oxygen_recovery: OxygenRecovery {
                units: repairable_bank(
                    self.oxygen_recovery.units,
                    self.oxygen_recovery.mtbf_h,
                    self.oxygen_recovery.repair_work_h,
                ),
                throughput_per_unit: self.oxygen_recovery.throughput_per_unit_mol_per_h,
                cell_voltage: self.oxygen_recovery.cell_voltage_v,
                contents: Inventory::default(),
            },
            accumulator: Inventory::default(),
        };

        let members = (0_u32..)
            .zip(&self.crew.members)
            .map(|(id, member)| Person {
                id: PersonId(id),
                name: member.name.clone(),
                assignment: member.assignment,
                proficiencies: member.proficiency.clone(),
                body: Body::new(&launch_air),
            })
            .collect();
        let crew = Crew {
            members,
            work_hours_per_day: self.crew.work_hours_per_day,
        };

        let mut world = World {
            now: Tick::LAUNCH,
            ship,
            crew,
            space: Inventory::default(),
            launch_atoms: Atoms::default(),
        };
        world.launch_atoms = world.atoms();
        Ok(world)
    }

    fn validate(&self) -> Result<(), ScenarioError> {
        require(!self.name.trim().is_empty(), "name", "must not be empty")?;

        let cabin = &self.cabin;
        positive("cabin.volume_m3", cabin.volume_m3.0)?;
        positive("cabin.temperature_k", cabin.temperature_k.0)?;
        non_negative("cabin.air_kpa.o2", cabin.air_kpa.o2.0)?;
        non_negative("cabin.air_kpa.co2", cabin.air_kpa.co2.0)?;
        non_negative("cabin.air_kpa.n2", cabin.air_kpa.n2.0)?;

        non_negative(
            "reactor.output_per_convertor_w",
            self.reactor.output_per_convertor_w.0,
        )?;
        mtbf("reactor.convertor_mtbf_h", self.reactor.convertor_mtbf_h.0)?;

        let scrubber = &self.scrubber;
        non_negative(
            "scrubber.airflow_per_unit_m3_per_h",
            scrubber.airflow_per_unit_m3_per_h.0,
        )?;
        non_negative("scrubber.power_per_unit_w", scrubber.power_per_unit_w.0)?;
        mtbf("scrubber.mtbf_h", scrubber.mtbf_h.0)?;
        positive("scrubber.repair_work_h", scrubber.repair_work_h.0)?;

        let recovery = &self.oxygen_recovery;
        non_negative(
            "oxygen_recovery.throughput_per_unit_mol_per_h",
            recovery.throughput_per_unit_mol_per_h.0,
        )?;
        positive("oxygen_recovery.cell_voltage_v", recovery.cell_voltage_v.0)?;
        mtbf("oxygen_recovery.mtbf_h", recovery.mtbf_h.0)?;
        positive("oxygen_recovery.repair_work_h", recovery.repair_work_h.0)?;

        let hours = self.crew.work_hours_per_day;
        require(
            hours >= Hours::ZERO && hours <= DAY,
            "crew.work_hours_per_day",
            "must be between 0 and 24",
        )?;
        require(
            !self.crew.members.is_empty(),
            "crew.members",
            "must list at least one person",
        )?;
        let mut names = BTreeSet::new();
        for (position, member) in self.crew.members.iter().enumerate() {
            let field = |name: &str| format!("crew.members[{position}].{name}");
            require(
                !member.name.trim().is_empty(),
                &field("name"),
                "must not be empty",
            )?;
            require(
                names.insert(member.name.as_str()),
                &field("name"),
                "must be unique",
            )?;
            if let Some(subsystem) = member.assignment {
                require(
                    subsystem != Subsystem::Reactor,
                    &field("assignment"),
                    "cannot be the reactor, whose convertors are sealed",
                )?;
                require(
                    member.proficiency.contains_key(&subsystem),
                    &field("proficiency"),
                    "must include the assigned subsystem",
                )?;
            }
        }
        Ok(())
    }
}

fn repairable_bank(units: u32, mtbf: Hours, repair_work: Hours) -> UnitBank {
    UnitBank::new(
        units,
        UnitSpec {
            mtbf,
            service: Service::Repairable { work: repair_work },
        },
    )
}

fn require(condition: bool, field: &str, problem: &str) -> Result<(), ScenarioError> {
    if condition {
        Ok(())
    } else {
        Err(ScenarioError {
            field: field.to_owned(),
            problem: problem.to_owned(),
        })
    }
}

/// Requires `value > 0` and finite.
fn positive(field: &str, value: f64) -> Result<(), ScenarioError> {
    require(
        value > 0.0 && value.is_finite(),
        field,
        "must be a finite number greater than zero",
    )
}

/// Requires a mean time between failures `value > 0`. Infinity is allowed: it means the
/// unit never fails.
fn mtbf(field: &str, value: f64) -> Result<(), ScenarioError> {
    require(
        value > 0.0,
        field,
        "must be greater than zero, or inf for a unit that never fails",
    )
}

/// Requires `value ≥ 0` and finite.
fn non_negative(field: &str, value: f64) -> Result<(), ScenarioError> {
    require(
        value >= 0.0 && value.is_finite(),
        field,
        "must be zero or more",
    )
}
