//! The elements and substances the simulation tracks.

use std::ops::{Add, Mul};

use serde::{Deserialize, Serialize};

use crate::quantity::{GramsPerMole, Kilograms, Moles};

/// A chemical element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Element {
    /// Carbon.
    C,
    /// Hydrogen. No slice 1 substance contains it yet; water will.
    H,
    /// Nitrogen.
    N,
    /// Oxygen.
    O,
}

impl Element {
    /// Every element, in a fixed order.
    pub const ALL: [Self; 4] = [Self::C, Self::H, Self::N, Self::O];
    /// How many elements there are.
    pub const COUNT: usize = Self::ALL.len();

    /// Standard atomic weight in grams per mole (IUPAC conventional values).
    pub fn atomic_weight(self) -> f64 {
        match self {
            Self::C => 12.011,
            Self::H => 1.008,
            Self::N => 14.007,
            Self::O => 15.999,
        }
    }

    /// Position of this element in [`Element::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }
}

/// A substance the simulation tracks, named by its chemical formula.
#[allow(clippy::upper_case_acronyms)] // Chemical formulas read better than spelled-out names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Substance {
    /// Oxygen gas.
    O2,
    /// Carbon dioxide gas.
    CO2,
    /// Nitrogen gas. Inert in slice 1; it sets most of the cabin's total pressure.
    N2,
    /// Solid carbon, the waste product of the Bosch reaction.
    C,
}

impl Substance {
    /// Every substance, in a fixed order.
    pub const ALL: [Self; 4] = [Self::O2, Self::CO2, Self::N2, Self::C];
    /// How many substances there are.
    pub const COUNT: usize = Self::ALL.len();

    /// The chemical formula with subscripts, for display.
    pub fn formula(self) -> &'static str {
        match self {
            Self::O2 => "O₂",
            Self::CO2 => "CO₂",
            Self::N2 => "N₂",
            Self::C => "C",
        }
    }

    /// Atoms of each element in one molecule (or formula unit, for solid carbon).
    pub fn composition(self) -> &'static [(Element, u32)] {
        match self {
            Self::O2 => &[(Element::O, 2)],
            Self::CO2 => &[(Element::C, 1), (Element::O, 2)],
            Self::N2 => &[(Element::N, 2)],
            Self::C => &[(Element::C, 1)],
        }
    }

    /// Mass of one mole, computed from the composition and atomic weights.
    pub fn molar_mass(self) -> GramsPerMole {
        let grams = self
            .composition()
            .iter()
            .map(|&(element, count)| element.atomic_weight() * f64::from(count))
            .sum();
        GramsPerMole(grams)
    }

    /// The amount of this substance in `mass` of it.
    pub fn amount_in(self, mass: Kilograms) -> Moles {
        mass / self.molar_mass()
    }

    /// Position of this substance in [`Substance::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Moles of atoms of each element. Used to check that matter is conserved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Atoms(pub [f64; Element::COUNT]);

impl Atoms {
    /// The atoms in `amount` of `substance`.
    pub fn of(substance: Substance, amount: Moles) -> Self {
        let mut atoms = Self::default();
        for &(element, count) in substance.composition() {
            atoms.0[element.index()] += amount.0 * f64::from(count);
        }
        atoms
    }

    /// Moles of atoms of `element`.
    pub fn get(&self, element: Element) -> f64 {
        self.0[element.index()]
    }
}

impl Add for Atoms {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        let mut sum = self;
        for (total, extra) in sum.0.iter_mut().zip(rhs.0) {
            *total += extra;
        }
        sum
    }
}

impl Mul<f64> for Atoms {
    type Output = Self;
    fn mul(self, rhs: f64) -> Self {
        Self(self.0.map(|count| count * rhs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::assert_close;

    #[test]
    fn molar_masses_match_reference_values() {
        assert_close(Substance::O2.molar_mass().0, 31.998, 1e-9);
        assert_close(Substance::CO2.molar_mass().0, 44.009, 1e-9);
        assert_close(Substance::N2.molar_mass().0, 28.014, 1e-9);
    }

    #[test]
    fn enum_order_matches_index() {
        for (position, substance) in Substance::ALL.iter().enumerate() {
            assert_eq!(substance.index(), position);
        }
        for (position, element) in Element::ALL.iter().enumerate() {
            assert_eq!(element.index(), position);
        }
    }

    #[test]
    fn atoms_count_each_element() {
        let atoms = Atoms::of(Substance::CO2, Moles(2.0));
        assert_close(atoms.get(Element::C), 2.0, 0.0);
        assert_close(atoms.get(Element::O), 4.0, 0.0);
    }
}
