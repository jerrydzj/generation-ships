//! The simulation loop.

use crate::foundation::random::Randomness;
use crate::laws::biology;
use crate::processes::{
    breathing, failures, oxygen_recovery, physiology, power, repairs, scrubbing,
};
use crate::simulation::report::{Entry, Process, TickReport};
use crate::simulation::scenario::{Scenario, ScenarioError};
use crate::state::change::{Change, Event};
use crate::state::world::World;

/// A running simulation: the world plus the randomness of this run.
///
/// [`Sim::step`] is deterministic. The next world and the report depend only on the
/// current world and the seed, so the same scenario and seed always produce the same
/// voyage.
#[derive(Clone, Debug)]
pub struct Sim {
    world: World,
    randomness: Randomness,
}

impl Sim {
    /// A simulation of `scenario` at launch, with every random outcome determined by `seed`.
    ///
    /// # Errors
    /// If the scenario cannot describe a real voyage.
    pub fn new(scenario: &Scenario, seed: u64) -> Result<Self, ScenarioError> {
        Ok(Self {
            world: scenario.build()?,
            randomness: Randomness::new(seed),
        })
    }

    /// The current state. Frontends read it; only [`Sim::step`] changes it.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Advances the world by one tick and reports what happened.
    ///
    /// Each process reads the world and returns changes, which are applied before the
    /// next process runs.
    ///
    /// # Panics
    /// In debug builds, if the conservation audit fails, which would mean a bug.
    pub fn step(&mut self) -> TickReport {
        let world = &mut self.world;
        let now = world.now;
        let mut record = Record::for_crew_of(world.crew.members.len());
        let co2_band_before = biology::co2_band(world.ship.cabin.atmosphere().co2);

        let changes = failures::run(&world.ship, &self.randomness, now);
        record.apply(world, Process::Failures, changes);

        let changes = breathing::run(&world.crew, &world.ship.cabin);
        record.apply(world, Process::Breathing, changes);

        let budget = power::allocate(&world.ship);
        let (changes, scrubber_power) =
            scrubbing::run(&world.ship.scrubber, &world.ship.cabin, budget.share);
        record.apply(world, Process::Scrubbing, changes);

        let (changes, recovery_power) = oxygen_recovery::run(
            &world.ship.oxygen_recovery,
            &world.ship.accumulator,
            budget.share,
        );
        record.apply(world, Process::OxygenRecovery, changes);

        let air = world.ship.cabin.atmosphere();
        let co2_band_after = biology::co2_band(air.co2);
        if co2_band_after != co2_band_before {
            record.events.push(Event::Co2BandChanged {
                from: co2_band_before,
                to: co2_band_after,
                co2: air.co2,
            });
        }

        let living_before = world.crew.living_count();
        let changes = physiology::run(&world.crew, &air, now);
        record.apply(world, Process::Physiology, changes);
        if living_before > 0 && world.crew.living_count() == 0 {
            record.events.push(Event::ShipLost);
        }

        let changes = repairs::run(&world.ship, &world.crew);
        record.apply(world, Process::Repairs, changes);

        debug_assert_eq!(world.audit(), Ok(()));
        world.now = now.next();
        TickReport {
            tick: now,
            events: record.events,
            power: budget,
            power_used: scrubber_power + recovery_power,
            journal: record.journal,
        }
    }
}

/// The journal and events of the tick in progress.
struct Record {
    journal: Vec<Entry>,
    events: Vec<Event>,
}

impl Record {
    /// An empty record with room for a typical tick of a crew of `size`: two breaths and
    /// one bodily response per person, plus a few changes from the machines. Reserving
    /// this once avoids growing the journal several times every tick.
    fn for_crew_of(size: usize) -> Self {
        const MACHINE_CHANGES: usize = 8;
        Self {
            journal: Vec::with_capacity(3 * size + MACHINE_CHANGES),
            events: Vec::new(),
        }
    }

    /// Applies `changes`, made by `process`, to `world`, journaling each change and
    /// keeping each event they cause.
    fn apply(&mut self, world: &mut World, process: Process, changes: Vec<Change>) {
        for change in changes {
            self.events.extend(world.apply(&change));
            self.journal.push(Entry { process, change });
        }
    }
}
