//! Elements, substances and balanced reactions.
//!
//! Chemistry is defined at the level of atoms so the ledger can prove that nothing is
//! created or destroyed: every [`Substance`] declares its atomic composition, and every
//! [`Reaction`] is checked to have the same atoms on both sides.

mod reaction;
mod substance;

pub use reaction::{Equation, Reaction};
pub use substance::{Atoms, Element, Substance};
