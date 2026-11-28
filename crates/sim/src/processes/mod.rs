//! What happens each hour.
//!
//! [`crate::Sim::step`] runs these processes once per tick, in this order:
//!
//! 1. [`failures`]: units break at random.
//! 2. [`breathing`]: each person takes O₂ from the cabin and gives back CO₂.
//! 3. [`power`]: the reactor's output is shared among the machines.
//! 4. [`scrubbing`]: the scrubber captures CO₂ from the cabin.
//! 5. [`oxygen_recovery`]: captured CO₂ becomes O₂; any excess is vented.
//! 6. [`physiology`]: bodies respond to the air.
//! 7. [`repairs`]: assigned crew work on failed units.
//!
//! Each process is a pure function: its arguments are exactly the parts of the world it
//! reads, and it returns the changes it makes, which [`crate::Sim::step`] applies. The
//! signature therefore documents the process's dependencies, and a test can check its
//! output for a hand-built input.

pub mod breathing;
pub mod failures;
pub mod oxygen_recovery;
pub mod physiology;
pub mod power;
pub mod repairs;
pub mod scrubbing;

use serde::{Deserialize, Serialize};

/// Names a process, so journal entries can say which process made them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Process {
    /// See [`failures`].
    Failures,
    /// See [`breathing`].
    Breathing,
    /// See [`power`].
    Power,
    /// See [`scrubbing`].
    Scrubbing,
    /// See [`oxygen_recovery`].
    OxygenRecovery,
    /// See [`physiology`].
    Physiology,
    /// See [`repairs`].
    Repairs,
}
