//! Randomness as a pure function of (seed, what is being decided, when).
//!
//! A typical simulation keeps one random generator and consumes its numbers in sequence,
//! so every outcome depends on how many numbers were drawn before it. This module instead
//! uses *counter-based* random numbers: each decision reads its own fixed position in a
//! `ChaCha8` keystream (a well-studied cryptographic generator). The stream number says
//! *what* is being decided, such as "does scrubber unit 2 fail?", and the position says
//! *when*, the tick.
//!
//! Consequences:
//! - The world holds no generator state, so it stays plain data that can be saved and
//!   restored exactly.
//! - Adding a new random process never changes the outcomes of existing ones.
//! - Two scenarios run with the same seed face the same luck (a technique called common
//!   random numbers), so differences between them come from the design, not the dice.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{Rng, SeedableRng};

use crate::foundation::time::Tick;

/// A kind of random decision.
///
/// Each kind owns the streams whose top 16 bits equal its tag, so two different kinds of
/// decision can never read the same random value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Whether a unit fails during a tick.
    UnitFailure = 1,
}

/// Subjects must fit below the decision's tag, in the low 48 bits of the stream number.
const SUBJECT_BITS: u32 = 48;

/// The source of every random number in one simulation run.
#[derive(Clone, Debug)]
pub struct Randomness {
    generator: ChaCha8Rng,
}

/// Each draw consumes one 64-bit output, which is two 32-bit `ChaCha` words.
const WORDS_PER_DRAW: u128 = 2;

impl Randomness {
    /// The randomness for the run with this seed.
    pub fn new(seed: u64) -> Self {
        Self {
            generator: ChaCha8Rng::seed_from_u64(seed),
        }
    }

    /// A number drawn uniformly from [0, 1) for `decision` about `subject` at `tick`.
    /// `subject` identifies what the decision is about, such as one unit. The same seed,
    /// decision, subject and tick always give the same number.
    ///
    /// # Panics
    /// In debug builds, if `subject` does not fit in 48 bits.
    pub fn uniform(&self, decision: Decision, subject: u64, tick: Tick) -> f64 {
        debug_assert!(
            subject < 1 << SUBJECT_BITS,
            "subject {subject} is too large"
        );
        let mut generator = self.generator.clone();
        generator.set_stream(((decision as u64) << SUBJECT_BITS) | subject);
        generator.set_word_pos(u128::from(tick.0) * WORDS_PER_DRAW);
        unit_interval(generator.next_u64())
    }
}

/// Maps 64 random bits to [0, 1) using the top 53 bits, the precision of an `f64`.
fn unit_interval(bits: u64) -> f64 {
    const SCALE: f64 = 1.0 / (1u64 << 53) as f64;
    (bits >> 11) as f64 * SCALE
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAILURE: Decision = Decision::UnitFailure;

    #[test]
    fn same_inputs_give_the_same_number() {
        let a = Randomness::new(42);
        let b = Randomness::new(42);
        assert_eq!(
            a.uniform(FAILURE, 0, Tick(100)),
            b.uniform(FAILURE, 0, Tick(100))
        );
    }

    #[test]
    fn different_seeds_subjects_or_ticks_give_different_numbers() {
        let randomness = Randomness::new(42);
        let base = randomness.uniform(FAILURE, 0, Tick(100));
        assert_ne!(base, Randomness::new(43).uniform(FAILURE, 0, Tick(100)));
        assert_ne!(base, randomness.uniform(FAILURE, 1, Tick(100)));
        assert_ne!(base, randomness.uniform(FAILURE, 0, Tick(101)));
    }

    #[test]
    fn draws_are_uniform_on_the_unit_interval() {
        let randomness = Randomness::new(7);
        let draws: Vec<f64> = (0..10_000)
            .map(|tick| randomness.uniform(FAILURE, 0, Tick(tick)))
            .collect();
        assert!(draws.iter().all(|x| (0.0..1.0).contains(x)));
        let mean = draws.iter().sum::<f64>() / draws.len() as f64;
        // The mean of 10,000 uniform draws has a standard deviation of about 0.003.
        assert!((mean - 0.5).abs() < 0.015, "mean was {mean}");
    }
}
