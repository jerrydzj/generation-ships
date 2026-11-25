//! What one tick returns to the frontend.

use serde::Serialize;

use crate::event::Event;
use crate::ledger::Entry;
use crate::processes::power::PowerBudget;
use crate::quantity::Watts;
use crate::time::Tick;

/// Everything that happened during one tick.
///
/// Together with the world state, the journal is a complete record of the tick: every
/// mole that moved or reacted, and which process did it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TickReport {
    /// The tick that just ran, covering the hour from `tick` to `tick + 1`.
    pub tick: Tick,
    /// Moments worth telling, in the order they happened.
    pub events: Vec<Event>,
    /// Power supply, demand and the share granted.
    pub power: PowerBudget,
    /// Power the machines actually drew.
    pub power_used: Watts,
    /// Every transfer and reaction, in the order they happened.
    pub journal: Vec<Entry>,
}
