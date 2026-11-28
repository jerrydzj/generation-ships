//! Elements, substances and balanced reactions.
//!
//! Chemistry is defined at the level of atoms so the audit can prove that nothing is
//! created or destroyed: every [`Substance`] declares its atomic composition, and every
//! [`Reaction`] is checked to have the same atoms on both sides.

use std::ops::{Add, Mul};

use serde::Serialize;

use crate::foundation::quantities::{GramsPerMole, Kilograms, Moles};

/// Electrons that water electrolysis pushes through the cell per O₂ molecule released:
/// 2 H₂O → O₂ + 4 H⁺ + 4 e⁻.
pub const ELECTRONS_PER_O2: f64 = 4.0;

/// A chemical element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    /// Carbon.
    C,
    /// Nitrogen.
    N,
    /// Oxygen.
    O,
}

impl Element {
    /// Every element, in a fixed order.
    pub const ALL: [Self; 3] = [Self::C, Self::N, Self::O];
    /// How many elements there are.
    pub const COUNT: usize = Self::ALL.len();

    /// Standard atomic weight in grams per mole (IUPAC conventional values).
    pub fn atomic_weight(self) -> f64 {
        match self {
            Self::C => 12.011,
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Substance {
    /// Oxygen gas.
    O2,
    /// Carbon dioxide gas.
    CO2,
    /// Nitrogen gas. Inert in slice 1; it makes up most of the pressure of breathable air.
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

/// A balanced chemical equation: reactants become products in fixed molar ratios.
///
/// Coefficients are moles per unit of reaction extent. Applying the equation with
/// extent ξ consumes `coefficient × ξ` of each reactant and produces `coefficient × ξ`
/// of each product.
#[derive(Debug)]
pub struct Equation {
    /// Substances consumed, with their coefficients.
    pub reactants: &'static [(Substance, f64)],
    /// Substances produced, with their coefficients.
    pub products: &'static [(Substance, f64)],
}

impl Equation {
    /// Atoms of the products minus atoms of the reactants, per unit of extent.
    /// A balanced equation gives zero for every element.
    pub fn atom_imbalance(&self) -> Atoms {
        let side = |terms: &[(Substance, f64)]| {
            terms
                .iter()
                .map(|&(substance, coefficient)| Atoms::of(substance, Moles(coefficient)))
                .fold(Atoms::default(), |sum, atoms| sum + atoms)
        };
        side(self.products) + side(self.reactants) * -1.0
    }

    /// The change in moles of `substance` per unit of extent: positive for a product,
    /// negative for a reactant, and zero if the equation does not involve it.
    pub fn net_coefficient(&self, substance: Substance) -> f64 {
        let total = |terms: &[(Substance, f64)]| -> f64 {
            terms
                .iter()
                .filter(|&&(term, _)| term == substance)
                .map(|&(_, coefficient)| coefficient)
                .sum()
        };
        total(self.products) - total(self.reactants)
    }
}

/// Every reaction the model knows, as a name the journal and trace can record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reaction {
    /// The net effect of a Bosch reactor plus water electrolysis: CO₂ → C + O₂.
    ///
    /// Inside the machine, the Bosch reactor runs CO₂ + 2 H₂ → C + 2 H₂O over an iron
    /// catalyst at about 600 °C, and an electrolyzer splits 2 H₂O → 2 H₂ + O₂ and sends
    /// the hydrogen back. Hydrogen and water circulate internally, so slice 1 records only
    /// the net reaction.
    BoschNet,
}

impl Reaction {
    /// Every reaction, in a fixed order.
    pub const ALL: [Self; 1] = [Self::BoschNet];

    /// The balanced equation for this reaction.
    pub fn equation(self) -> &'static Equation {
        match self {
            Self::BoschNet => &BOSCH_NET,
        }
    }
}

/// CO₂ → C + O₂.
static BOSCH_NET: Equation = Equation {
    reactants: &[(Substance::CO2, 1.0)],
    products: &[(Substance::C, 1.0), (Substance::O2, 1.0)],
};

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;

    use super::*;

    #[test]
    fn molar_masses_match_reference_values() {
        assert_abs_diff_eq!(Substance::O2.molar_mass().0, 31.998, epsilon = 1e-9);
        assert_abs_diff_eq!(Substance::CO2.molar_mass().0, 44.009, epsilon = 1e-9);
        assert_abs_diff_eq!(Substance::N2.molar_mass().0, 28.014, epsilon = 1e-9);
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
        assert_abs_diff_eq!(atoms.get(Element::C), 2.0);
        assert_abs_diff_eq!(atoms.get(Element::O), 4.0);
        assert_abs_diff_eq!(atoms.get(Element::N), 0.0);
    }

    #[test]
    fn every_reaction_is_balanced() {
        for reaction in Reaction::ALL {
            let imbalance = reaction.equation().atom_imbalance();
            for element in Element::ALL {
                assert!(
                    imbalance.get(element).abs() < 1e-12,
                    "{reaction:?} is unbalanced in {element:?}"
                );
            }
        }
    }

    #[test]
    fn net_coefficients_count_products_up_and_reactants_down() {
        let bosch = Reaction::BoschNet.equation();
        assert_abs_diff_eq!(bosch.net_coefficient(Substance::CO2), -1.0);
        assert_abs_diff_eq!(bosch.net_coefficient(Substance::C), 1.0);
        assert_abs_diff_eq!(bosch.net_coefficient(Substance::O2), 1.0);
        assert_abs_diff_eq!(bosch.net_coefficient(Substance::N2), 0.0);
    }
}
