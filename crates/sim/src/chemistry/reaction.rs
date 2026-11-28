//! Balanced chemical equations.

use serde::{Deserialize, Serialize};

use super::substance::{Atoms, Substance};
use crate::quantity::Moles;

/// A balanced chemical equation: reactants become products in fixed molar ratios.
///
/// Coefficients are moles per unit of reaction extent. Applying the equation with
/// extent ξ consumes `coefficient × ξ` of each reactant and produces `coefficient × ξ`
/// of each product.
#[derive(Debug)]
pub struct Equation {
    /// A human-readable form of the equation.
    pub text: &'static str,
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

/// Electrons that water electrolysis pushes through the cell per O₂ molecule released:
/// 2 H₂O → O₂ + 4 H⁺ + 4 e⁻.
pub const ELECTRONS_PER_O2: f64 = 4.0;

/// Every reaction the model knows, as a name the journal and trace can record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

static BOSCH_NET: Equation = Equation {
    text: "CO₂ → C + O₂",
    reactants: &[(Substance::CO2, 1.0)],
    products: &[(Substance::C, 1.0), (Substance::O2, 1.0)],
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chemistry::Element;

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
}
