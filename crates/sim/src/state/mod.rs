//! The state: everything that exists at one moment, and the only ways it can change.
//!
//! - [`matter`]: the amount of each substance held in one place.
//! - [`ship`]: the cabin and the machines that keep it habitable.
//! - [`crew`]: the people aboard and their bodies.
//! - [`world`]: the whole state, and the audit that proves matter is conserved.
//! - [`change`]: every kind of change, and [`world::World::apply`], the one function that
//!   makes them.
//!
//! The state is plain data: no random generator, no file handles, no callbacks. That keeps
//! it easy to inspect, compare and, later, save and restore exactly.

pub mod change;
pub mod crew;
pub mod matter;
pub mod ship;
pub mod world;
