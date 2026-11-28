//! What one tick returns to the frontend.

use serde::Serialize;

use crate::foundation::quantities::Watts;
use crate::foundation::time::Tick;
use crate::processes::power::PowerBudget;
use crate::state::change::{Change, Event};

/// Names each process that changes the world, so journal entries can say which one made
/// them. Power allocation changes nothing (see [`crate::processes::power`]), so it has
/// no name here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Process {
    /// See [`crate::processes::failures`].
    Failures,
    /// See [`crate::processes::breathing`].
    Breathing,
    /// See [`crate::processes::scrubbing`].
    Scrubbing,
    /// See [`crate::processes::oxygen_recovery`].
    OxygenRecovery,
    /// See [`crate::processes::physiology`].
    Physiology,
    /// See [`crate::processes::repairs`].
    Repairs,
}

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
