//! Every way the world can change, the one function that makes changes, and the events
//! worth telling.
//!
//! Processes never modify the world. Each returns a list of [`Change`]s, and the
//! simulation passes them one at a time to [`World::apply`]. Matter therefore moves only
//! through [`Change::Transfer`] and [`Change::React`], which conserve atoms.
//!
//! Events are the sparse, human-meaningful record of what happened. The complete record
//! of a tick is its changes; events mark the moments worth telling. [`World::apply`]
//! returns the events a change causes, and the simulation adds the two that span a whole
//! tick: [`Event::Co2BandChanged`] and [`Event::ShipLost`].

use serde::Serialize;

use crate::foundation::quantities::{Fraction, Hours, Kilopascals, Moles};
use crate::laws::biology::{Blood, CauseOfDeath, Co2Band};
use crate::laws::chemistry::{Reaction, Substance};
use crate::state::crew::{Exposure, PersonId, Status, Vital};
use crate::state::matter::assert_valid_amount;
use crate::state::ship::{Service, UnitRef};
use crate::state::world::{OVERDRAFT_TOLERANCE, Place, World};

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
}

/// Something worth telling that happened during a tick.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    /// A unit stopped working.
    UnitFailed {
        /// The unit that failed.
        unit: UnitRef,
    },
    /// A failed unit was returned to service.
    UnitRepaired {
        /// The unit that was repaired.
        unit: UnitRef,
        /// Who finished the repair.
        by: PersonId,
    },
    /// Cabin CO₂ moved into a different band.
    Co2BandChanged {
        /// The previous band.
        from: Co2Band,
        /// The new band.
        to: Co2Band,
        /// Cabin CO₂ at the end of the tick.
        co2: Kilopascals,
    },
    /// A living person's condition changed.
    StatusChanged {
        /// Who.
        person: PersonId,
        /// The previous condition.
        from: Status,
        /// The new condition.
        to: Status,
    },
    /// A person died.
    Died {
        /// Who.
        person: PersonId,
        /// Why.
        cause: CauseOfDeath,
    },
    /// The last person aboard died.
    ShipLost,
}

impl World {
    /// Makes `change` and returns the event it causes, if it is worth telling.
    ///
    /// # Panics
    /// If a transfer or reaction has a negative or non-finite amount, or if a repair
    /// targets a sealed unit. In debug builds, also if a transfer or reaction overdraws
    /// a closed place, or if a unit that has already failed fails again.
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
                let failing = &mut self.ship.bank_mut(unit.subsystem).units[unit.index as usize];
                debug_assert!(failing.is_working(), "{unit} failed while already failed");
                failing.fail();
                Some(Event::UnitFailed { unit })
            }
            Change::Repair { unit, by, work } => {
                let bank = self.ship.bank_mut(unit.subsystem);
                let Service::Repairable { repair_work } = bank.spec.service else {
                    panic!("{unit} is sealed and cannot be repaired");
                };
                bank.units[unit.index as usize]
                    .add_repair_work(work, repair_work)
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

    /// Adds `delta` (negative to remove) to the amount of `substance` in `place`.
    fn adjust(&mut self, place: Place, substance: Substance, delta: Moles) {
        let inventory = self.contents_mut(place);
        inventory.adjust(substance, delta);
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
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::laws::chemistry::Element;
    use crate::state::fixtures;
    use crate::state::ship::Subsystem;

    const SCRUBBER_UNIT: UnitRef = UnitRef {
        subsystem: Subsystem::Scrubber,
        index: 0,
    };

    #[test]
    fn transfers_move_matter() {
        let mut world = fixtures::world(1);
        let cabin_co2 = world.ship.cabin.air.get(Substance::CO2);
        let move_four = fixtures::transfer(Substance::CO2, Place::Cabin, Place::Accumulator, 4.0);
        assert_eq!(world.apply(&move_four), None);
        let now = world.ship.cabin.air.get(Substance::CO2);
        assert_abs_diff_eq!(now.0, cabin_co2.0 - 4.0, epsilon = 1e-12);
        assert_eq!(world.ship.accumulator.get(Substance::CO2), Moles(4.0));
        assert_eq!(world.audit(), Ok(()));
    }

    #[test]
    fn reactions_conserve_atoms() {
        let mut world = fixtures::world(1);
        let oxygen_atoms = world.atoms().get(Element::O);
        let reaction = Change::react(Reaction::BoschNet, Place::Cabin, Moles(3.0));
        world.apply(&reaction.expect("a nonzero extent"));
        assert_eq!(world.ship.cabin.air.get(Substance::C), Moles(3.0));
        assert_abs_diff_eq!(world.atoms().get(Element::O), oxygen_atoms, epsilon = 1e-9);
        assert_eq!(world.audit(), Ok(()));
    }

    #[test]
    fn open_places_may_go_negative() {
        let mut world = fixtures::world(1);
        let body = Place::Body(PersonId(0));
        world.apply(&fixtures::transfer(Substance::CO2, body, Place::Cabin, 1.0));
        let body_co2 = world.crew.members[0].body.contents.get(Substance::CO2);
        assert_eq!(body_co2, Moles(-1.0));
        assert_eq!(world.audit(), Ok(()));
    }

    #[test]
    #[should_panic(expected = "overdrawn")]
    #[cfg(debug_assertions)]
    fn overdrawing_a_closed_place_is_a_bug() {
        let mut world = fixtures::world(1);
        world.apply(&fixtures::transfer(
            Substance::CO2,
            Place::Accumulator,
            Place::Cabin,
            1.0,
        ));
    }

    #[test]
    fn zero_amounts_make_no_change() {
        let none = Change::transfer(Substance::O2, Place::Cabin, Place::Space, Moles::ZERO);
        assert_eq!(none, None);
        assert_eq!(
            Change::react(Reaction::BoschNet, Place::Cabin, Moles::ZERO),
            None
        );
    }

    #[test]
    fn a_failure_stops_a_unit_and_is_told() {
        let mut world = fixtures::world(1);
        let event = world.apply(&Change::Fail {
            unit: SCRUBBER_UNIT,
        });
        assert_eq!(
            event,
            Some(Event::UnitFailed {
                unit: SCRUBBER_UNIT
            })
        );
        assert_eq!(world.ship.scrubber.bank.working(), 1);
    }

    #[test]
    fn a_repair_is_told_only_when_it_finishes() {
        let mut world = fixtures::world(1);
        world.apply(&Change::Fail {
            unit: SCRUBBER_UNIT,
        });
        let repair = |work| Change::Repair {
            unit: SCRUBBER_UNIT,
            by: PersonId(0),
            work: Hours(work),
        };
        assert_eq!(world.apply(&repair(1.0)), None);
        assert_eq!(world.ship.scrubber.bank.working(), 1);
        assert_eq!(
            world.apply(&repair(8.0)),
            Some(Event::UnitRepaired {
                unit: SCRUBBER_UNIT,
                by: PersonId(0),
            })
        );
        assert_eq!(world.ship.scrubber.bank.working(), 2);
    }

    #[test]
    #[should_panic(expected = "sealed")]
    fn repairing_a_sealed_unit_is_a_bug() {
        let mut world = fixtures::world(1);
        let convertor = UnitRef {
            subsystem: Subsystem::Reactor,
            index: 0,
        };
        world.apply(&Change::Fail { unit: convertor });
        world.apply(&Change::Repair {
            unit: convertor,
            by: PersonId(0),
            work: Hours(8.0),
        });
    }

    #[test]
    fn a_response_tells_a_change_of_status_or_a_death() {
        let mut world = fixtures::world(1);
        let person = PersonId(0);
        let body = world.crew.members[0].body;
        let respond = |vital, capacity| Change::Respond {
            person,
            vital,
            blood: body.blood,
            capacity,
            exposure: body.exposure,
        };
        assert_eq!(world.apply(&respond(Vital::Alive, Fraction::ONE)), None);
        assert_eq!(
            world.apply(&respond(Vital::Alive, Fraction::clamped(0.5))),
            Some(Event::StatusChanged {
                person,
                from: Status::Unimpaired,
                to: Status::Impaired,
            })
        );
        let dead = Vital::Dead {
            cause: CauseOfDeath::Hypoxemia,
            at: world.now,
        };
        assert_eq!(
            world.apply(&respond(dead, Fraction::ZERO)),
            Some(Event::Died {
                person,
                cause: CauseOfDeath::Hypoxemia,
            })
        );
    }
}
