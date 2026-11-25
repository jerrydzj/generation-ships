//! The simulation loop.

use crate::body::tolerance;
use crate::event::Event;
use crate::processes::{
    breathing, failures, oxygen_recovery, physiology, power, repairs, scrubbing,
};
use crate::random::Randomness;
use crate::report::TickReport;
use crate::scenario::{Scenario, ScenarioError};
use crate::world::World;

/// A running simulation: the world plus the randomness of this run.
///
/// [`Sim::step`] is deterministic. The next world and the report depend only on the
/// current world and the seed, so the same scenario and seed always produce the same
/// voyage.
#[derive(Clone, Debug)]
pub struct Sim {
    world: World,
    seed: u64,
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
            seed,
            randomness: Randomness::new(seed),
        })
    }

    /// The current state. Frontends read it; only [`Sim::step`] changes it.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// The seed this run was started with.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Advances the world by one tick and reports what happened.
    ///
    /// # Panics
    /// In debug builds, if the ledger's conservation audit fails, which would mean a bug.
    pub fn step(&mut self) -> TickReport {
        let now = self.world.now;
        let World {
            ship, crew, ledger, ..
        } = &mut self.world;
        let mut events = Vec::new();
        let co2_band_before = tolerance::co2_band(ship.cabin.atmosphere(ledger).co2);

        failures::run(ship, &self.randomness, now, &mut events);
        breathing::run(crew, ledger);
        let budget = power::allocate(ship);
        let scrubber_power = scrubbing::run(&ship.scrubber, &ship.cabin, budget.share, ledger);
        let recovery_power = oxygen_recovery::run(&ship.oxygen_recovery, budget.share, ledger);

        let air = ship.cabin.atmosphere(ledger);
        let co2_band_after = tolerance::co2_band(air.co2);
        if co2_band_after != co2_band_before {
            events.push(Event::Co2BandChanged {
                from: co2_band_before,
                to: co2_band_after,
                co2: air.co2,
            });
        }

        let living_before = crew.living_count();
        physiology::run(crew, &air, now, &mut events);
        if living_before > 0 && crew.living_count() == 0 {
            events.push(Event::ShipLost);
        }
        repairs::run(ship, crew, &mut events);

        debug_assert_eq!(ledger.audit(), Ok(()));
        let journal = ledger.take_journal();
        self.world.now = now.next();
        TickReport {
            tick: now,
            events,
            power: budget,
            power_used: scrubber_power + recovery_power,
            journal,
        }
    }
}
