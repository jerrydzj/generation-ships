//! # Generation ship simulation core
//!
//! This crate is the simulation and nothing else: it reads no files, no clock and no
//! keyboard, and it prints nothing. A frontend (the `gs` CLI today; a web page, a Swift
//! app or an agent benchmark later) builds a [`Sim`] from a [`Scenario`] and a seed,
//! calls [`Sim::step`] once per simulated hour, and reads the world and the
//! [`TickReport`] it gets back.
//!
//! ## Layers
//!
//! The crate has five layers, one folder each. A layer uses only the layers listed before
//! it, and `tests/layers.rs` checks this.
//!
//! | Layer | Holds |
//! |---|---|
//! | [`foundation`] | Units, time and randomness |
//! | [`laws`] | Physics, chemistry and biology: constants and pure formulas |
//! | [`state`] | The world as plain data, and the only ways it can change |
//! | [`processes`] | What happens each hour: pure functions from state to changes |
//! | [`simulation`] | The tick loop, the scenario it starts from and the report it returns |

pub mod foundation;
pub mod laws;
pub mod processes;
pub mod simulation;
pub mod state;

#[cfg(test)]
mod test_support;

pub use simulation::report::TickReport;
pub use simulation::scenario::{Scenario, ScenarioError};
pub use simulation::sim::Sim;
