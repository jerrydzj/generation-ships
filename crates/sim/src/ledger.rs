//! Double-entry bookkeeping for matter.
//!
//! Every mole in the simulation sits in exactly one [`Account`]. Balances change only
//! through two operations, and both are written to the journal:
//!
//! - a **transfer** moves an amount of one substance from one account to another, and
//! - a **reaction** applies a balanced chemical equation inside one account.
//!
//! Transfers conserve every substance and balanced equations conserve every element, so
//! the total number of atoms of each element across all accounts never changes.
//! [`Ledger::audit`] checks this, the way a trial balance checks a company's books.
//! The balances are private, so no code can change them without leaving a journal entry.

use std::collections::BTreeMap;
use std::fmt;

use serde::ser::{SerializeMap, Serializer};
use serde::{Deserialize, Serialize};

use crate::chemistry::{Atoms, Element, Reaction, Substance};
use crate::crew::PersonId;
use crate::processes::Process;
use crate::quantity::Moles;

/// A place where matter can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Account {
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
    /// This is an *open* account: the gas the body exchanges with the cabin is recorded,
    /// but the food and water that balance it chemically are not modeled yet. Its CO₂
    /// balance therefore goes negative (the body gives off CO₂ made from food carbon), and
    /// its O₂ balance shows oxygen that left the air for good, mostly bound into water.
    Body(PersonId),
    /// Outside the hull. Vented gas ends up here.
    Space,
}

impl Account {
    /// Whether the balance may go negative because the account's other side is unmodeled.
    pub fn is_open(self) -> bool {
        matches!(self, Self::Body(_))
    }
}

impl fmt::Display for Account {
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

/// The amount of every substance held in one account.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Inventory([Moles; Substance::COUNT]);

impl Inventory {
    /// The amount of `substance` held.
    pub fn get(&self, substance: Substance) -> Moles {
        self.0[substance.index()]
    }

    fn get_mut(&mut self, substance: Substance) -> &mut Moles {
        &mut self.0[substance.index()]
    }

    /// The atoms of each element in this inventory.
    pub fn atoms(&self) -> Atoms {
        Substance::ALL
            .iter()
            .map(|&substance| Atoms::of(substance, self.get(substance)))
            .fold(Atoms::default(), |sum, atoms| sum + atoms)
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

/// One line in the journal.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Entry {
    /// `amount` of `substance` moved from one account to another.
    Transfer {
        /// The process that made the move.
        process: Process,
        /// What moved.
        substance: Substance,
        /// Where it came from.
        from: Account,
        /// Where it went.
        to: Account,
        /// How much moved. Always positive.
        amount: Moles,
    },
    /// A balanced reaction ran inside `account` with extent `extent`.
    Reaction {
        /// The process that ran the reaction.
        process: Process,
        /// Which reaction.
        reaction: Reaction,
        /// Where it happened.
        account: Account,
        /// How much reacted, in moles per unit coefficient of the equation.
        extent: Moles,
    },
}

/// Balances below zero by more than this, in a closed account, mean a bug.
const OVERDRAFT_TOLERANCE: Moles = Moles(1e-9);

/// Relative error the conservation audit accepts, to absorb floating-point rounding.
const AUDIT_RELATIVE_TOLERANCE: f64 = 1e-9;

/// The books: balances for every account, opening balances, and this tick's journal.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Ledger {
    #[serde(serialize_with = "as_pairs")]
    balances: BTreeMap<Account, Inventory>,
    #[serde(serialize_with = "as_pairs")]
    opening: BTreeMap<Account, Inventory>,
    /// Entries recorded since the last [`Ledger::take_journal`]. Empty between ticks.
    #[serde(skip)]
    journal: Vec<Entry>,
}

impl Ledger {
    /// An empty ledger.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records an opening balance. Used only while building the world from a scenario, and
    /// by tests that need matter placed somewhere.
    ///
    /// # Panics
    /// If `amount` is negative or not finite.
    pub fn open(&mut self, account: Account, substance: Substance, amount: Moles) {
        assert_valid_amount(amount);
        *self.balances.entry(account).or_default().get_mut(substance) += amount;
        *self.opening.entry(account).or_default().get_mut(substance) += amount;
    }

    /// The amount of `substance` in `account` now.
    pub fn balance(&self, account: Account, substance: Substance) -> Moles {
        self.balances
            .get(&account)
            .map_or(Moles::ZERO, |inventory| inventory.get(substance))
    }

    /// The amount of `substance` that `account` held at launch.
    pub fn opening_balance(&self, account: Account, substance: Substance) -> Moles {
        self.opening
            .get(&account)
            .map_or(Moles::ZERO, |inventory| inventory.get(substance))
    }

    /// Every account that has ever held anything, with its inventory, in a fixed order.
    pub fn accounts(&self) -> impl Iterator<Item = (Account, &Inventory)> {
        self.balances
            .iter()
            .map(|(&account, inventory)| (account, inventory))
    }

    /// Moves `amount` of `substance` from `from` to `to` and records it.
    ///
    /// # Panics
    /// If `amount` is negative or not finite. In debug builds, also if the move overdraws
    /// a closed account.
    pub fn transfer(
        &mut self,
        process: Process,
        substance: Substance,
        from: Account,
        to: Account,
        amount: Moles,
    ) {
        assert_valid_amount(amount);
        if amount == Moles::ZERO {
            return;
        }
        self.adjust(from, substance, -amount);
        self.adjust(to, substance, amount);
        self.journal.push(Entry::Transfer {
            process,
            substance,
            from,
            to,
            amount,
        });
    }

    /// Runs `reaction` inside `account` with extent `extent` and records it.
    ///
    /// # Panics
    /// If `extent` is negative or not finite. In debug builds, also if the reaction
    /// consumes more of a reactant than a closed account holds.
    pub fn react(&mut self, process: Process, reaction: Reaction, account: Account, extent: Moles) {
        assert_valid_amount(extent);
        if extent == Moles::ZERO {
            return;
        }
        let equation = reaction.equation();
        for &(substance, coefficient) in equation.reactants {
            self.adjust(account, substance, -(extent * coefficient));
        }
        for &(substance, coefficient) in equation.products {
            self.adjust(account, substance, extent * coefficient);
        }
        self.journal.push(Entry::Reaction {
            process,
            reaction,
            account,
            extent,
        });
    }

    /// Removes and returns the entries recorded since the last call.
    pub fn take_journal(&mut self) -> Vec<Entry> {
        std::mem::take(&mut self.journal)
    }

    /// Atoms of each element across every account now.
    pub fn atoms(&self) -> Atoms {
        total_atoms(&self.balances)
    }

    /// Atoms of each element across every account at launch.
    pub fn opening_atoms(&self) -> Atoms {
        total_atoms(&self.opening)
    }

    /// Checks that no element has been created or destroyed and no closed account is
    /// overdrawn.
    ///
    /// # Errors
    /// Describes the first violation found.
    pub fn audit(&self) -> Result<(), AuditError> {
        let (now, opening) = (self.atoms(), self.opening_atoms());
        for element in Element::ALL {
            let drift = now.get(element) - opening.get(element);
            let allowed = AUDIT_RELATIVE_TOLERANCE * opening.get(element).abs().max(1.0);
            if drift.abs() > allowed {
                return Err(AuditError(format!(
                    "{element:?} atoms drifted by {drift:e} mol since launch"
                )));
            }
        }
        for (account, inventory) in self.accounts().filter(|(account, _)| !account.is_open()) {
            for substance in Substance::ALL {
                let balance = inventory.get(substance);
                if balance < -OVERDRAFT_TOLERANCE {
                    return Err(AuditError(format!(
                        "{account} holds {balance} of {}",
                        substance.formula()
                    )));
                }
            }
        }
        Ok(())
    }

    fn adjust(&mut self, account: Account, substance: Substance, change: Moles) {
        let balance = self.balances.entry(account).or_default().get_mut(substance);
        *balance += change;
        debug_assert!(
            account.is_open() || *balance >= -OVERDRAFT_TOLERANCE,
            "{account} overdrawn: {balance} of {}",
            substance.formula()
        );
    }
}

/// A failed conservation audit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditError(String);

impl fmt::Display for AuditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ledger audit failed: {}", self.0)
    }
}

impl std::error::Error for AuditError {}

fn assert_valid_amount(amount: Moles) {
    assert!(
        amount.0.is_finite() && amount.0 >= 0.0,
        "ledger amounts must be finite and non-negative, got {amount}"
    );
}

fn total_atoms(balances: &BTreeMap<Account, Inventory>) -> Atoms {
    balances
        .values()
        .map(Inventory::atoms)
        .fold(Atoms::default(), |sum, atoms| sum + atoms)
}

/// Serializes a map with non-string keys as a list of `[key, value]` pairs.
fn as_pairs<S: Serializer>(
    map: &BTreeMap<Account, Inventory>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::assert_close;

    fn ledger_with_cabin_co2(amount: f64) -> Ledger {
        let mut ledger = Ledger::new();
        ledger.open(Account::Cabin, Substance::CO2, Moles(amount));
        ledger
    }

    #[test]
    fn transfers_move_matter_and_are_journaled() {
        let mut ledger = ledger_with_cabin_co2(10.0);
        ledger.transfer(
            Process::Scrubbing,
            Substance::CO2,
            Account::Cabin,
            Account::Accumulator,
            Moles(4.0),
        );
        assert_eq!(ledger.balance(Account::Cabin, Substance::CO2), Moles(6.0));
        assert_eq!(
            ledger.balance(Account::Accumulator, Substance::CO2),
            Moles(4.0)
        );
        assert_eq!(ledger.take_journal().len(), 1);
        assert_eq!(ledger.take_journal(), Vec::new());
        assert_eq!(ledger.audit(), Ok(()));
    }

    #[test]
    fn reactions_conserve_atoms() {
        let mut ledger = ledger_with_cabin_co2(10.0);
        ledger.react(
            Process::OxygenRecovery,
            Reaction::BoschNet,
            Account::Cabin,
            Moles(3.0),
        );
        assert_eq!(ledger.balance(Account::Cabin, Substance::CO2), Moles(7.0));
        assert_eq!(ledger.balance(Account::Cabin, Substance::O2), Moles(3.0));
        assert_eq!(ledger.balance(Account::Cabin, Substance::C), Moles(3.0));
        assert_close(ledger.atoms().get(Element::O), 20.0, 1e-12);
        assert_eq!(ledger.audit(), Ok(()));
    }

    #[test]
    fn open_accounts_may_go_negative() {
        let mut ledger = Ledger::new();
        let body = Account::Body(PersonId(0));
        ledger.transfer(
            Process::Breathing,
            Substance::CO2,
            body,
            Account::Cabin,
            Moles(1.0),
        );
        assert_eq!(ledger.balance(body, Substance::CO2), Moles(-1.0));
        assert_eq!(ledger.audit(), Ok(()));
    }

    #[test]
    #[should_panic(expected = "overdrawn")]
    #[cfg(debug_assertions)]
    fn overdrawing_a_closed_account_is_a_bug() {
        let mut ledger = ledger_with_cabin_co2(1.0);
        ledger.transfer(
            Process::Scrubbing,
            Substance::CO2,
            Account::Cabin,
            Account::Accumulator,
            Moles(2.0),
        );
    }
}
