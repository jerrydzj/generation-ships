//! The whole state at one moment, the places where matter can be, and the audit that
//! proves no matter was created or destroyed.

use std::fmt;

use serde::Serialize;

use crate::foundation::quantities::Moles;
use crate::foundation::time::Tick;
use crate::laws::chemistry::{Atoms, Element, Substance};
use crate::state::crew::{Crew, PersonId};
use crate::state::matter::Inventory;
use crate::state::ship::Ship;

/// Amounts in a closed place below zero by more than this mean a bug.
pub(super) const OVERDRAFT_TOLERANCE: Moles = Moles(1e-9);

/// Relative error the conservation audit accepts, to absorb floating-point rounding.
const AUDIT_RELATIVE_TOLERANCE: f64 = 1e-9;

/// Everything that exists, at the start of tick `now`.
#[derive(Clone, Debug, Serialize)]
pub struct World {
    /// The tick about to run.
    pub now: Tick,
    /// The ship and its machines.
    pub ship: Ship,
    /// The people aboard.
    pub crew: Crew,
    /// Outside the hull, where vented gas ends up.
    pub space: Inventory,
    /// The atoms of each element at launch, set once by [`World::new`].
    launch_atoms: Atoms,
}

/// A place where matter can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    /// The cabin air.
    Cabin,
    /// CO₂ captured by the scrubber and waiting for O₂ recovery. It stores nothing in
    /// slice 1: whatever O₂ recovery cannot process in the same hour is vented.
    Accumulator,
    /// The inside of the O₂ recovery machine. Solid carbon from the Bosch reaction builds
    /// up here.
    OxygenRecovery,
    /// One person's body.
    ///
    /// This place is *open*: the gas the body exchanges with the cabin is recorded, but the
    /// food and water that balance it chemically are not modeled yet. Its O₂ amount is all
    /// the oxygen breathed in, and its CO₂ amount goes negative by all the CO₂ breathed out,
    /// made with carbon from food. The difference is oxygen that left the air for good,
    /// mostly bound into water.
    Body(PersonId),
    /// Outside the hull.
    Space,
}

impl Place {
    /// Whether amounts here may go negative because the place's other side is unmodeled.
    pub fn is_open(self) -> bool {
        matches!(self, Self::Body(_))
    }
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cabin => f.write_str("cabin"),
            Self::Accumulator => f.write_str("accumulator"),
            Self::OxygenRecovery => f.write_str("O₂ recovery"),
            Self::Body(person) => write!(f, "body of {person}"),
            Self::Space => f.write_str("space"),
        }
    }
}

impl World {
    /// The world at launch: `ship` and `crew`, with nothing vented yet.
    pub fn new(ship: Ship, crew: Crew) -> Self {
        let mut world = Self {
            now: Tick::LAUNCH,
            ship,
            crew,
            space: Inventory::default(),
            launch_atoms: Atoms::default(),
        };
        world.launch_atoms = world.atoms();
        world
    }

    /// The atoms of each element at launch. Conservation keeps every later total equal to
    /// these.
    pub fn launch_atoms(&self) -> Atoms {
        self.launch_atoms
    }

    /// Every place that can hold matter, with its inventory, in a fixed order.
    pub fn places(&self) -> impl Iterator<Item = (Place, &Inventory)> {
        [
            (Place::Cabin, &self.ship.cabin.air),
            (Place::Accumulator, &self.ship.accumulator),
            (Place::OxygenRecovery, &self.ship.oxygen_recovery.contents),
        ]
        .into_iter()
        .chain(
            self.crew
                .members
                .iter()
                .map(|person| (Place::Body(person.id), &person.body.contents)),
        )
        .chain([(Place::Space, &self.space)])
    }

    /// The inventory of `place`, for changing it.
    pub(super) fn contents_mut(&mut self, place: Place) -> &mut Inventory {
        match place {
            Place::Cabin => &mut self.ship.cabin.air,
            Place::Accumulator => &mut self.ship.accumulator,
            Place::OxygenRecovery => &mut self.ship.oxygen_recovery.contents,
            Place::Body(person) => &mut self.crew.get_mut(person).body.contents,
            Place::Space => &mut self.space,
        }
    }

    /// Atoms of each element across every place now.
    pub fn atoms(&self) -> Atoms {
        self.places()
            .map(|(_, inventory)| inventory.atoms())
            .fold(Atoms::default(), |sum, atoms| sum + atoms)
    }

    /// Checks that no element has been created or destroyed since launch and that no
    /// closed place holds a negative amount.
    ///
    /// # Errors
    /// Describes the first violation found.
    pub fn audit(&self) -> Result<(), AuditError> {
        let (now, launch) = (self.atoms(), self.launch_atoms);
        for element in Element::ALL {
            let drift = now.get(element) - launch.get(element);
            let allowed = AUDIT_RELATIVE_TOLERANCE * launch.get(element).abs().max(1.0);
            if drift.abs() > allowed {
                return Err(AuditError(format!(
                    "{element:?} atoms drifted by {drift:e} mol since launch"
                )));
            }
        }
        for (place, inventory) in self.places().filter(|(place, _)| !place.is_open()) {
            for substance in Substance::ALL {
                let amount = inventory.get(substance);
                if amount < -OVERDRAFT_TOLERANCE {
                    return Err(AuditError(format!(
                        "{place} holds {amount} of {}",
                        substance.formula()
                    )));
                }
            }
        }
        Ok(())
    }
}

/// A failed conservation audit, describing the first violation found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditError(String);

impl fmt::Display for AuditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AuditError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::fixtures;

    #[test]
    fn a_world_at_launch_passes_the_audit() {
        assert_eq!(fixtures::world(6).audit(), Ok(()));
    }

    #[test]
    fn the_audit_catches_matter_created_from_nothing() {
        let mut world = fixtures::world(6);
        world.ship.accumulator.adjust(Substance::CO2, Moles(1.0));
        let error = world.audit().expect_err("one mole of CO₂ appeared");
        assert!(error.to_string().starts_with("C atoms drifted"), "{error}");
    }

    #[test]
    fn the_audit_catches_a_closed_place_holding_a_negative_amount() {
        let mut world = fixtures::world(6);
        world.ship.accumulator.adjust(Substance::CO2, Moles(-1.0));
        world.ship.cabin.air.adjust(Substance::CO2, Moles(1.0));
        let error = world.audit().expect_err("the accumulator is overdrawn");
        assert_eq!(error.to_string(), "accumulator holds -1 mol of CO₂");
    }
}
