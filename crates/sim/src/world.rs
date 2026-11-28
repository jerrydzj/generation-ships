//! The complete state of the simulation at one moment.
//!
//! The world is plain data: no random generator, no file handles, no callbacks. That keeps
//! it easy to inspect, compare and, later, save and restore exactly.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::chemistry::{Atoms, Element, Substance};
use crate::crew::{Crew, PersonId};
use crate::matter::Inventory;
use crate::quantity::Moles;
use crate::ship::{Atmosphere, Ship};
use crate::time::Tick;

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
    /// The atoms of each element at launch. Conservation keeps every later total equal.
    pub launch_atoms: Atoms,
}

/// A place where matter can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    /// The cabin air.
    Cabin,
    /// CO₂ captured by the scrubber and waiting for O₂ recovery. It has no storage
    /// capacity in slice 1: whatever O₂ recovery cannot process in the same hour is vented.
    Accumulator,
    /// The inside of the O₂ recovery machine. Solid carbon from the Bosch reaction builds
    /// up here.
    OxygenRecovery,
    /// One person's body.
    ///
    /// This place is *open*: the gas the body exchanges with the cabin is recorded, but the
    /// food and water that balance it chemically are not modeled yet. Its CO₂ amount
    /// therefore goes negative (the body gives off CO₂ made from food carbon), and its O₂
    /// amount shows oxygen that left the air for good, mostly bound into water.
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

/// Amounts in a closed place below zero by more than this mean a bug.
pub(crate) const OVERDRAFT_TOLERANCE: Moles = Moles(1e-9);

/// Relative error the conservation audit accepts, to absorb floating-point rounding.
const AUDIT_RELATIVE_TOLERANCE: f64 = 1e-9;

impl World {
    /// The cabin air right now.
    pub fn air(&self) -> Atmosphere {
        self.ship.cabin.atmosphere()
    }

    /// Whether everyone aboard has died.
    pub fn is_lost(&self) -> bool {
        self.crew.living_count() == 0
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

    /// The inventory of `place`.
    ///
    /// # Panics
    /// If `place` is the body of a person who does not exist.
    pub fn contents(&self, place: Place) -> &Inventory {
        match place {
            Place::Cabin => &self.ship.cabin.air,
            Place::Accumulator => &self.ship.accumulator,
            Place::OxygenRecovery => &self.ship.oxygen_recovery.contents,
            Place::Body(person) => &self.crew.get(person).body.contents,
            Place::Space => &self.space,
        }
    }

    /// The inventory of `place`, for changing it.
    pub(crate) fn contents_mut(&mut self, place: Place) -> &mut Inventory {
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
