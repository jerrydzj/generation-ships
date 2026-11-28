//! # Generation ship simulation core
//!
//! This crate is the simulation and nothing else: it reads no files, no clock and no
//! keyboard, and it prints nothing. A frontend (the `gs` CLI today; a web page, a Swift
//! app or an agent benchmark later) builds a [`Sim`] from a [`Scenario`] and a seed,
//! calls [`Sim::step`] once per simulated hour, and reads the [`World`] and the
//! [`TickReport`] it gets back.
//!
//! ## How a tick works
//!
//! [`Sim::step`] runs the [`processes`] in a fixed order. Each process is a pure function:
//! it reads the parts of the world it needs and returns a list of [`change::Change`]s,
//! which [`World::apply`] makes before the next process runs. Matter moves only through
//! transfers and balanced reactions. Every tick's journal lists every change, so it is a
//! complete account of where every mole went and why everything else changed.
//!
//! ## Module map
//!
//! | Layer | Modules |
//! |---|---|
//! | Foundations | [`quantity`], [`time`], [`physics`], [`chemistry`], [`random`] |
//! | What exists | [`ship`] (cabin and machines), [`crew`] (people), [`body`] (physiology) |
//! | Bookkeeping | [`matter`], [`change`] |
//! | What happens each hour | [`processes`] |
//! | Inputs and outputs | [`scenario`], [`world`], [`report`], [`event`] |

pub mod body;
pub mod change;
pub mod chemistry;
pub mod crew;
pub mod event;
pub mod matter;
pub mod physics;
pub mod processes;
pub mod quantity;
pub mod random;
pub mod report;
pub mod scenario;
pub mod ship;
mod simulation;
pub mod time;
pub mod world;

#[cfg(test)]
mod test_support;

pub use event::Event;
pub use report::TickReport;
pub use scenario::{Scenario, ScenarioError};
pub use simulation::Sim;
pub use world::World;
