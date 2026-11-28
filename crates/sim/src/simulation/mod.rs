//! The simulation: the tick loop, and what crosses its boundary.
//!
//! - [`sim`]: [`sim::Sim`], which runs the processes in order and applies their changes.
//! - [`scenario`]: the input, a ship design and crew that build the world at launch.
//! - [`report`]: the output of each tick: events, power and the journal of changes.

pub mod report;
pub mod scenario;
pub mod sim;
