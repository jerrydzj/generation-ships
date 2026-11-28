//! Every way the world can change, and the one function that makes changes.
//!
//! Processes never modify the world. Each returns a list of [`Change`]s, and
//! [`crate::Sim::step`] passes them one at a time to [`World::apply`]. Matter therefore
//! moves only through [`Change::Transfer`] and [`Change::React`], which conserve atoms.

use serde::Serialize;

use crate::body::{Blood, Exposure, Vital};
use crate::chemistry::{Reaction, Substance};
use crate::crew::PersonId;
use crate::event::Event;
use crate::matter::assert_valid_amount;
use crate::quantity::{Fraction, Hours, Moles};
use crate::ship::{Service, UnitRef};
use crate::world::{OVERDRAFT_TOLERANCE, Place, World};

/// One change to the world.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Change {
    /// `amount` of `substance` moves from one place to another.
    Transfer {
        /// What moves.
        substance: Substance,
        /// Where it comes from.
        from: Place,
        /// Where it goes.
        to: Place,
        /// How much moves. Always positive.
        amount: Moles,
    },
    /// A balanced reaction runs inside one place.
    React {
        /// Which reaction.
        reaction: Reaction,
        /// Where it happens.
        place: Place,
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
    pub fn transfer(substance: Substance, from: Place, to: Place, amount: Moles) -> Option<Self> {
        (amount != Moles::ZERO).then_some(Self::Transfer {
            substance,
            from,
            to,
            amount,
        })
    }

    /// A reaction with extent `extent`, or `None` if `extent` is zero.
    pub fn react(reaction: Reaction, place: Place, extent: Moles) -> Option<Self> {
        (extent != Moles::ZERO).then_some(Self::React {
            reaction,
            place,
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
    /// a closed place.
    pub fn apply(&mut self, change: &Change) -> Option<Event> {
        match *change {
            Change::Transfer {
                substance,
                from,
                to,
                amount,
            } => {
                assert_valid_amount(amount);
                self.adjust(from, substance, -amount);
                self.adjust(to, substance, amount);
                None
            }
            Change::React {
                reaction,
                place,
                extent,
            } => {
                assert_valid_amount(extent);
                let equation = reaction.equation();
                for &(substance, coefficient) in equation.reactants {
                    self.adjust(place, substance, -(extent * coefficient));
                }
                for &(substance, coefficient) in equation.products {
                    self.adjust(place, substance, extent * coefficient);
                }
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
                body.vital = vital;
                body.blood = blood;
                body.capacity = capacity;
                body.exposure = exposure;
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

    /// Adds `change` (negative to remove) to the amount of `substance` in `place`.
    fn adjust(&mut self, place: Place, substance: Substance, change: Moles) {
        let inventory = self.contents_mut(place);
        inventory.adjust(substance, change);
        let amount = inventory.get(substance);
        debug_assert!(
            place.is_open() || amount >= -OVERDRAFT_TOLERANCE,
            "{place} overdrawn: {amount} of {}",
            substance.formula()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chemistry::Element;
    use crate::crew::PersonId;
    use crate::test_support::{assert_close, launch_world};

    fn transfer(substance: Substance, from: Place, to: Place, amount: f64) -> Change {
        Change::transfer(substance, from, to, Moles(amount)).expect("a nonzero amount")
    }

    #[test]
    fn transfers_move_matter() {
        let mut world = launch_world();
        let cabin_co2 = world.contents(Place::Cabin).get(Substance::CO2);
        world.apply(&transfer(
            Substance::CO2,
            Place::Cabin,
            Place::Accumulator,
            4.0,
        ));
        let co2 = |place| world.contents(place).get(Substance::CO2);
        assert_close(co2(Place::Cabin).0, cabin_co2.0 - 4.0, 1e-12);
        assert_eq!(co2(Place::Accumulator), Moles(4.0));
        assert_eq!(world.audit(), Ok(()));
    }

    #[test]
    fn reactions_conserve_atoms() {
        let mut world = launch_world();
        let oxygen_atoms = world.atoms().get(Element::O);
        let reaction = Change::react(Reaction::BoschNet, Place::Cabin, Moles(3.0));
        world.apply(&reaction.expect("a nonzero extent"));
        assert_eq!(world.contents(Place::Cabin).get(Substance::C), Moles(3.0));
        assert_close(world.atoms().get(Element::O), oxygen_atoms, 1e-9);
        assert_eq!(world.audit(), Ok(()));
    }

    #[test]
    fn open_places_may_go_negative() {
        let mut world = launch_world();
        let body = Place::Body(PersonId(0));
        world.apply(&transfer(Substance::CO2, body, Place::Cabin, 1.0));
        assert_eq!(world.contents(body).get(Substance::CO2), Moles(-1.0));
        assert_eq!(world.audit(), Ok(()));
    }

    #[test]
    #[should_panic(expected = "overdrawn")]
    #[cfg(debug_assertions)]
    fn overdrawing_a_closed_place_is_a_bug() {
        let mut world = launch_world();
        world.apply(&transfer(
            Substance::CO2,
            Place::Accumulator,
            Place::Cabin,
            1.0,
        ));
    }
}
