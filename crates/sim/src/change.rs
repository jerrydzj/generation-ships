//! Every way the world can change, and the one function that makes changes.
//!
//! Processes never modify the world. Each returns a list of [`Change`]s, and
//! [`crate::Sim::step`] passes them one at a time to [`World::apply`]. Matter therefore
//! moves only through [`Change::Transfer`] and [`Change::React`], which conserve atoms.

use serde::Serialize;

use crate::body::{Blood, Body, Exposure, Vital};
use crate::chemistry::{Reaction, Substance};
use crate::crew::PersonId;
use crate::event::Event;
use crate::ledger::Account;
use crate::quantity::{Fraction, Hours, Moles};
use crate::ship::{Service, UnitRef};
use crate::world::World;

/// One change to the world.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Change {
    /// `amount` of `substance` moves from one account to another.
    Transfer {
        /// What moves.
        substance: Substance,
        /// Where it comes from.
        from: Account,
        /// Where it goes.
        to: Account,
        /// How much moves. Always positive.
        amount: Moles,
    },
    /// A balanced reaction runs inside one account.
    React {
        /// Which reaction.
        reaction: Reaction,
        /// Where it happens.
        account: Account,
        /// How much reacts, in moles per unit coefficient of the equation.
        extent: Moles,
    },
    /// A working unit stops working.
    Fail {
        /// The unit that fails.
        unit: UnitRef,
    },
    /// A person adds repair work to a failed unit.
    Repair {
        /// The unit being repaired.
        unit: UnitRef,
        /// Who does the work.
        by: PersonId,
        /// Work done, measured at full performance.
        work: Hours,
    },
    /// A living person's body responds to the air.
    Respond {
        /// Whose body.
        person: PersonId,
        /// Alive, or dead with the cause and the tick of death.
        vital: Vital,
        /// Blood oxygen after breathing the air.
        blood: Blood,
        /// The share of normal performance now available.
        capacity: Fraction,
        /// Running exposure to lethal conditions.
        exposure: Exposure,
    },
}

impl Change {
    /// A transfer of `amount`, or `None` if `amount` is zero.
    pub fn transfer(
        substance: Substance,
        from: Account,
        to: Account,
        amount: Moles,
    ) -> Option<Self> {
        (amount != Moles::ZERO).then_some(Self::Transfer {
            substance,
            from,
            to,
            amount,
        })
    }

    /// A reaction with extent `extent`, or `None` if `extent` is zero.
    pub fn react(reaction: Reaction, account: Account, extent: Moles) -> Option<Self> {
        (extent != Moles::ZERO).then_some(Self::React {
            reaction,
            account,
            extent,
        })
    }

    /// Whether this change moves or transforms matter.
    pub fn moves_matter(&self) -> bool {
        matches!(self, Self::Transfer { .. } | Self::React { .. })
    }
}

impl World {
    /// Makes `change` and returns the event it causes, if it is worth telling.
    ///
    /// # Panics
    /// If a transfer or reaction has a negative or non-finite amount, or if a repair
    /// targets a sealed unit. In debug builds, also if a transfer or reaction overdraws
    /// a closed account.
    pub fn apply(&mut self, change: &Change) -> Option<Event> {
        match *change {
            Change::Transfer {
                substance,
                from,
                to,
                amount,
            } => {
                self.ledger.transfer(substance, from, to, amount);
                None
            }
            Change::React {
                reaction,
                account,
                extent,
            } => {
                self.ledger.react(reaction, account, extent);
                None
            }
            Change::Fail { unit } => {
                self.ship.units_mut(unit.subsystem).units[unit.index as usize].fail();
                Some(Event::UnitFailed { unit })
            }
            Change::Repair { unit, by, work } => {
                let bank = self.ship.units_mut(unit.subsystem);
                let Service::Repairable { work: required } = bank.spec.service else {
                    panic!("{unit} is sealed and cannot be repaired");
                };
                bank.units[unit.index as usize]
                    .add_repair_work(work, required)
                    .then_some(Event::UnitRepaired { unit, by })
            }
            Change::Respond {
                person,
                vital,
                blood,
                capacity,
                exposure,
            } => {
                let body = &mut self.crew.get_mut(person).body;
                let before = body.status();
                debug_assert!(body.is_alive(), "{person} responded after death");
                *body = Body {
                    vital,
                    blood,
                    capacity,
                    exposure,
                };
                let after = body.status();
                match vital {
                    Vital::Dead { cause, .. } => Some(Event::Died { person, cause }),
                    Vital::Alive => (after != before).then_some(Event::StatusChanged {
                        person,
                        from: before,
                        to: after,
                    }),
                }
            }
        }
    }
}
