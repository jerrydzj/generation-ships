//! The reactor's output is shared among the machines.
//!
//! Slice 1 has no batteries and no wiring: each hour, the machines ask for the power they
//! need, and if the reactor cannot supply it all, every machine gets the same share of
//! its request. Later slices add load priorities (life support first), batteries and heat.

use serde::Serialize;

use crate::foundation::units::{Fraction, Watts};
use crate::state::ship::Ship;

/// This hour's power: what is available, what is asked for, and the share granted.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct PowerBudget {
    /// What the reactor can supply.
    pub available: Watts,
    /// What the machines ask for.
    pub demand: Watts,
    /// The share of its demand each machine receives.
    pub share: Fraction,
}

/// Compares supply with demand and sets the share every machine receives.
pub fn allocate(ship: &Ship) -> PowerBudget {
    let available = ship.reactor.available_power();
    let demand = ship.scrubber.power_demand() + ship.oxygen_recovery.power_demand();
    let share = if demand <= available {
        Fraction::ONE
    } else {
        Fraction::clamped(available / demand)
    };
    PowerBudget {
        available,
        demand,
        share,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{assert_close, launch_world};

    #[test]
    fn a_healthy_reactor_covers_the_whole_demand() {
        let budget = allocate(&launch_world().ship);
        assert_close(budget.available.0, 10_000.0, 1e-9);
        // Scrubbers 2 × 700 W, plus O₂ recovery at full capacity 2 × 815 W.
        assert_close(budget.demand.0, 3029.6, 0.5);
        assert_eq!(budget.share, Fraction::ONE);
    }

    #[test]
    fn a_shortfall_gives_every_machine_the_same_share() {
        let mut ship = launch_world().ship;
        for convertor in ship.reactor.convertors.units.iter_mut().take(6) {
            convertor.fail();
        }
        let budget = allocate(&ship);
        assert_close(budget.share.value(), 2500.0 / 3029.6, 1e-3);
    }
}
