//! What one tick returns to the frontend.

use serde::Serialize;

use crate::change::Change;
use crate::event::Event;
use crate::processes::Process;
use crate::processes::power::PowerBudget;
use crate::quantity::Watts;
use crate::time::Tick;

/// One line of the journal: a change and the process that made it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Entry {
    /// The process that made the change.
    pub process: Process,
    /// The change.
    #[serde(flatten)]
    pub change: Change,
}

/// Everything that happened during one tick.
///
/// The journal is a complete record of the tick: applying its changes in order to the
/// world before the tick gives the world after it, apart from the clock.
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
    /// Every change, in the order it was made.
    pub journal: Vec<Entry>,
}
