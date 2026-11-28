//! Laws of nature: constants and pure functions that hold for every ship and every person.
//!
//! - [`physics`]: the ideal gas law, Faraday's law and removal from well-mixed air.
//! - [`chemistry`]: elements, substances and balanced reactions.
//! - [`biology`]: how much a person breathes, how air becomes blood oxygen, and what the
//!   body tolerates.
//!
//! Every constant cites its source or is marked `PLACEHOLDER`. No scenario can change a
//! law: changing one takes a code change, a source and a test.

pub mod biology;
pub mod chemistry;
pub mod physics;
