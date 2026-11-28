//! Small hand-built states for unit tests.
//!
//! The values follow the slice 1 design in `docs/design/slice-01.md`, so every expected
//! number in a test can be worked out by hand from that document. A test changes what it
//! needs on top of these.

use std::collections::BTreeMap;

use crate::foundation::quantities::{
    CubicMeters, CubicMetersPerHour, Hours, Kelvin, Kilopascals, MolesPerHour, Volts, Watts,
};
use crate::foundation::time::Tick;
use crate::laws::chemistry::{Atoms, Substance};
use crate::laws::physics::{self, Atmosphere};
use crate::state::crew::{Body, Crew, Person, PersonId};
use crate::state::matter::Inventory;
use crate::state::ship::{
    Cabin, OxygenRecovery, Reactor, Scrubber, Service, Ship, UnitBank, UnitSpec,
};
use crate::state::world::World;

/// Sea-level Earth air.
pub fn sea_level_air() -> Atmosphere {
    Atmosphere {
        o2: Kilopascals(21.2),
        co2: Kilopascals(0.04),
        n2: Kilopascals(80.06),
    }
}

/// A 1,000 m³ cabin at 24 °C holding sea-level air.
pub fn cabin() -> Cabin {
    let (volume, temperature) = (CubicMeters(1000.0), Kelvin(297.2));
    let air = sea_level_air();
    let amount = |pressure| physics::amount(pressure, temperature, volume);
    Cabin {
        volume,
        temperature,
        air: Inventory::new(&[
            (Substance::O2, amount(air.o2)),
            (Substance::CO2, amount(air.co2)),
            (Substance::N2, amount(air.n2)),
        ]),
    }
}

/// The slice 1 ship: a Kilopower reactor (8 × 1.25 kW), two scrubber units (36.4 m³/h,
/// 700 W) and two O₂ recovery units (4 mol/h at 1.9 V), with an empty accumulator.
pub fn ship() -> Ship {
    let repairable = UnitSpec {
        mtbf: Hours(8760.0),
        service: Service::Repairable {
            repair_work: Hours(8.0),
        },
    };
    Ship {
        cabin: cabin(),
        reactor: Reactor {
            bank: UnitBank::new(
                8,
                UnitSpec {
                    mtbf: Hours(70_000.0),
                    service: Service::Sealed,
                },
            ),
            output_per_convertor: Watts(1250.0),
        },
        scrubber: Scrubber {
            bank: UnitBank::new(2, repairable),
            airflow_per_unit: CubicMetersPerHour(36.4),
            power_per_unit: Watts(700.0),
        },
        oxygen_recovery: OxygenRecovery {
            bank: UnitBank::new(2, repairable),
            throughput_per_unit: MolesPerHour(4.0),
            cell_voltage: Volts(1.9),
            contents: Inventory::default(),
        },
        accumulator: Inventory::default(),
    }
}

/// A living, unassigned person with id `id` who has been breathing sea-level air.
pub fn person(id: u32) -> Person {
    Person {
        id: PersonId(id),
        name: format!("Person {id}"),
        assignment: None,
        proficiencies: BTreeMap::new(),
        body: Body::new(&sea_level_air()),
    }
}

/// `size` people working 8 hours a day.
pub fn crew(size: u32) -> Crew {
    Crew {
        members: (0..size).map(person).collect(),
        work_hours_per_day: Hours(8.0),
    }
}

/// The slice 1 ship and `size` crew at launch.
pub fn world(size: u32) -> World {
    let mut world = World {
        now: Tick::LAUNCH,
        ship: ship(),
        crew: crew(size),
        space: Inventory::default(),
        launch_atoms: Atoms::default(),
    };
    world.launch_atoms = world.atoms();
    world
}
