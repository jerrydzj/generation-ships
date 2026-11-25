//! The complete state of the simulation at one moment.
//!
//! The world is plain data: no random generator, no file handles, no callbacks. That keeps
//! it easy to inspect, compare and, later, save and restore exactly.

use serde::Serialize;

use crate::crew::Crew;
use crate::ledger::Ledger;
use crate::ship::{Atmosphere, Ship};
use crate::time::Tick;

/// Everything that exists, at the start of tick `now`.
#[derive(Clone, Debug, Serialize)]
pub struct World {
    /// The tick about to run.
    pub now: Tick,
    /// The ship and its machines.
    pub ship: Ship,
    /// The people aboard.
    pub crew: Crew,
    /// Where every mole of matter is.
    pub ledger: Ledger,
}

impl World {
    /// The cabin air right now.
    pub fn air(&self) -> Atmosphere {
        self.ship.cabin.atmosphere(&self.ledger)
    }

    /// Whether everyone aboard has died.
    pub fn is_lost(&self) -> bool {
        self.crew.living_count() == 0
    }
}
