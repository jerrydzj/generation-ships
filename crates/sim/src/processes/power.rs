//! The reactor's output is shared among the machines.
//!
//! Slice 1 has no batteries and no wiring: each hour, the machines ask for the power they
//! need, and if the reactor cannot supply it all, every machine gets the same share of
//! its request. Later slices add load priorities (life support first), batteries and heat.
//!
//! This is the one process that changes nothing. Slice 1 stores no electricity, so the
//! result, a [`PowerBudget`], goes straight to the machines that draw power this hour.

use serde::Serialize;

use crate::foundation::quantities::{Fraction, Watts};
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
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::state::fixtures;

    #[test]
    fn a_healthy_reactor_covers_the_whole_demand() {
        let ship = fixtures::ship();
        let budget = allocate(&ship);
        assert_eq!(budget.available, ship.reactor.available_power());
        let demand = ship.scrubber.power_demand() + ship.oxygen_recovery.power_demand();
        assert_eq!(budget.demand, demand);
        assert_eq!(budget.share, Fraction::ONE);
    }

    #[test]
    fn a_shortfall_gives_every_machine_the_same_share() {
        // One convertor supplies 1,250 W of the 1,400 W that two scrubbers demand.
        let mut ship = fixtures::ship();
        ship.reactor.bank.units.truncate(1);
        ship.oxygen_recovery.bank.units.clear();
        assert_abs_diff_eq!(
            allocate(&ship).share.value(),
            1250.0 / 1400.0,
            epsilon = 1e-12
        );
    }
}
