//! What happens each hour.
//!
//! The simulation runs these processes once per tick, in this order:
//!
//! 1. [`failures`]: units break at random.
//! 2. [`breathing`]: each person takes O₂ from the cabin and gives back CO₂.
//! 3. [`power`]: the reactor's output is shared among the machines.
//! 4. [`scrubbing`]: the scrubber captures CO₂ from the cabin.
//! 5. [`oxygen_recovery`]: captured CO₂ becomes O₂; any excess is vented.
//! 6. [`physiology`]: bodies respond to the air.
//! 7. [`repairs`]: assigned crew work on failed units.
//!
//! Each process is a pure function: its arguments are exactly the parts of the state it
//! reads, and it returns the changes it makes. The scrubber and O₂ recovery also return the
//! power they drew, and [`power`] returns only a budget, because slice 1 stores no
//! electricity. The signature therefore documents the process's dependencies, and a test
//! can check its output for a hand-built input.

pub mod breathing;
pub mod failures;
pub mod oxygen_recovery;
pub mod physiology;
pub mod power;
pub mod repairs;
pub mod scrubbing;
