//! The trace: every tick's complete record, as JSON Lines.
//!
//! Each line is one JSON object for one tick: what happened during it (events, power,
//! and every journal entry) and the state at its end (air, crew, units). JSON Lines loads
//! directly into pandas with `pd.read_json(path, lines=True)` and filters well with `jq`.
//!
//! Runs are deterministic, so a trace never needs to be kept: rerunning the same scenario
//! and seed with `--trace` recreates it exactly.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use anyhow::Context;
use serde::Serialize;
use sim::TickReport;
use sim::foundation::quantities::{Fraction, Kilopascals, Watts};
use sim::foundation::time::Tick;
use sim::laws::physics::Atmosphere;
use sim::processes::power::PowerBudget;
use sim::simulation::report::Entry;
use sim::state::change::Event;
use sim::state::crew::{PersonId, Status};
use sim::state::ship::Subsystem;
use sim::state::world::World;

/// Writes one JSON line per tick.
pub struct TraceWriter {
    path: PathBuf,
    out: BufWriter<File>,
}

#[derive(Serialize)]
struct Line<'a> {
    tick: Tick,
    day: u64,
    hour: u64,
    events: &'a [Event],
    power: PowerBudget,
    power_used: Watts,
    journal: &'a [Entry],
    air: Atmosphere,
    crew: Vec<CrewState<'a>>,
    working_units: WorkingUnits,
}

#[derive(Serialize)]
struct CrewState<'a> {
    id: PersonId,
    name: &'a str,
    status: Status,
    arterial_o2: Kilopascals,
    saturation: Fraction,
    capacity: Fraction,
}

#[derive(Serialize)]
struct WorkingUnits {
    reactor: usize,
    scrubber: usize,
    oxygen_recovery: usize,
}

impl TraceWriter {
    /// Creates (or overwrites) the trace file at `path`.
    pub fn create(path: &Path) -> anyhow::Result<Self> {
        let file =
            File::create(path).with_context(|| format!("could not create {}", path.display()))?;
        Ok(Self {
            path: path.to_owned(),
            out: BufWriter::new(file),
        })
    }

    /// Writes the line for the tick `report` describes; `world` is the state at its end.
    pub fn write(&mut self, report: &TickReport, world: &World) -> anyhow::Result<()> {
        let line = Line {
            tick: report.tick,
            day: report.tick.day(),
            hour: report.tick.hour_of_day(),
            events: &report.events,
            power: report.power,
            power_used: report.power_used,
            journal: &report.journal,
            air: world.ship.cabin.atmosphere(),
            crew: world
                .crew
                .members
                .iter()
                .map(|person| CrewState {
                    id: person.id,
                    name: &person.name,
                    status: person.body.status(),
                    arterial_o2: person.body.blood.arterial_o2,
                    saturation: person.body.blood.saturation,
                    capacity: person.body.capacity,
                })
                .collect(),
            working_units: WorkingUnits {
                reactor: world.ship.bank(Subsystem::Reactor).working(),
                scrubber: world.ship.bank(Subsystem::Scrubber).working(),
                oxygen_recovery: world.ship.bank(Subsystem::OxygenRecovery).working(),
            },
        };
        serde_json::to_writer(&mut self.out, &line)?;
        self.out.write_all(b"\n")?;
        Ok(())
    }

    /// Flushes the file and returns its path.
    pub fn finish(mut self) -> anyhow::Result<PathBuf> {
        self.out.flush()?;
        Ok(self.path)
    }
}
