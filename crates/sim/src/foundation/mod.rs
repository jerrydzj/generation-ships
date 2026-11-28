//! The foundation: the vocabulary every other layer is written in.
//!
//! - [`quantities`]: physical quantities as distinct types, so the compiler rejects
//!   adding moles to watts.
//! - [`time`]: the simulation clock.
//! - [`random`]: randomness as a pure function of the seed, the decision and the tick.
//!
//! Nothing here knows that a law of nature, a ship or a person exists.

pub mod quantities;
pub mod random;
pub mod time;
