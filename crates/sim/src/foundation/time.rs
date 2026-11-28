//! Simulated time.
//!
//! The simulation advances in fixed steps called ticks. Every process advances the world
//! by exactly [`TICK`], so the outcome never depends on how fast a computer runs.
//! Rules that depend on duration (for example "lethal after one hour") are written in
//! [`Hours`], not in ticks, so they stay correct if the tick length ever changes.

use std::fmt;

use serde::Serialize;

use crate::foundation::quantities::Hours;

/// One day.
pub const DAY: Hours = Hours(24.0);

/// Ticks in one day.
const TICKS_PER_DAY: u64 = 24;

/// The simulated time one tick covers: one hour, the day divided into 24 ticks.
pub const TICK: Hours = Hours(DAY.0 / TICKS_PER_DAY as f64);

/// A moment in simulated time: the number of ticks (hours) since launch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct Tick(pub u64);

impl Tick {
    /// The moment of launch.
    pub const LAUNCH: Self = Self(0);

    /// The tick after this one.
    #[must_use]
    pub fn next(self) -> Self {
        Self(self.0 + 1)
    }

    /// Whole days since launch.
    pub fn day(self) -> u64 {
        self.0 / TICKS_PER_DAY
    }

    /// The hour within the current day, from 0 to 23.
    pub fn hour_of_day(self) -> u64 {
        self.0 % TICKS_PER_DAY
    }
}

/// Shows the tick as a day and clock time: `day 12, 07:00`.
impl fmt::Display for Tick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "day {:>3}, {:02}:00", self.day(), self.hour_of_day())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_split_into_days_and_hours() {
        let tick = Tick(24 * 12 + 7);
        assert_eq!(tick.day(), 12);
        assert_eq!(tick.hour_of_day(), 7);
        assert_eq!(tick.to_string(), "day  12, 07:00");
    }
}
