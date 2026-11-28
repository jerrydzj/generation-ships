//! Amounts of matter held in one place.
//!
//! Every place that can hold matter (the cabin air, the accumulator, the inside of the O₂
//! recovery machine, each body, and space) owns an [`Inventory`]. An inventory's amounts
//! change only through [`World::apply`](crate::state::world::World::apply), by a transfer
//! between two places or a balanced reaction inside one, so atoms are never created or
//! destroyed.

use serde::Serialize;
use serde::ser::{SerializeMap, Serializer};

use crate::foundation::units::Moles;
use crate::laws::chemistry::{Atoms, Substance};

/// The amount of every substance held in one place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Inventory([Moles; Substance::COUNT]);

impl Inventory {
    /// An inventory holding `amounts`, such as a cabin's air at launch.
    ///
    /// # Panics
    /// If an amount is negative or not finite.
    pub fn new(amounts: &[(Substance, Moles)]) -> Self {
        let mut inventory = Self::default();
        for &(substance, amount) in amounts {
            assert_valid_amount(amount);
            inventory.adjust(substance, amount);
        }
        inventory
    }

    /// The amount of `substance` held.
    pub fn get(&self, substance: Substance) -> Moles {
        self.0[substance.index()]
    }

    /// The atoms of each element in this inventory.
    pub fn atoms(&self) -> Atoms {
        Substance::ALL
            .iter()
            .map(|&substance| Atoms::of(substance, self.get(substance)))
            .fold(Atoms::default(), |sum, atoms| sum + atoms)
    }

    /// Adds `change` (negative to remove) to the amount of `substance`.
    pub(super) fn adjust(&mut self, substance: Substance, change: Moles) {
        self.0[substance.index()] += change;
    }
}

/// Serializes as `{"O2": …, "CO2": …}` so traces are readable.
impl Serialize for Inventory {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(Substance::COUNT))?;
        for substance in Substance::ALL {
            map.serialize_entry(&substance, &self.get(substance))?;
        }
        map.end()
    }
}

/// Panics unless `amount` is finite and not negative.
pub(super) fn assert_valid_amount(amount: Moles) {
    assert!(
        amount.0.is_finite() && amount.0 >= 0.0,
        "amounts of matter must be finite and non-negative, got {amount}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::laws::chemistry::Element;
    use crate::test_support::assert_close;

    #[test]
    fn an_inventory_holds_what_it_is_given() {
        let inventory =
            Inventory::new(&[(Substance::CO2, Moles(2.0)), (Substance::O2, Moles(1.0))]);
        assert_eq!(inventory.get(Substance::CO2), Moles(2.0));
        assert_eq!(inventory.get(Substance::N2), Moles::ZERO);
        assert_close(inventory.atoms().get(Element::O), 6.0, 0.0);
        assert_close(inventory.atoms().get(Element::C), 2.0, 0.0);
    }

    #[test]
    #[should_panic(expected = "non-negative")]
    fn negative_amounts_are_rejected() {
        Inventory::new(&[(Substance::O2, Moles(-1.0))]);
    }
}
