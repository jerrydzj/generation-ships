# 0004: A double-entry ledger for all matter

**Status:** Superseded by [0007](0007-matter-held-by-places.md).

**Decision:** Every mole of every substance sits in a ledger account. Balances are private
and change only through `transfer` and `react` (balanced equations), each journaled with
the process that made it. `audit` checks atom conservation per element.

**Why:** Realism depends on conservation. With balances that can change only through
journaled operations, a leak in the physics shows up as a failed audit instead of a
silently wrong ship. The journal doubles as the finest-grained trace: it says exactly
where every mole went and which process moved it.

**Consequences:** Unmodeled sides of a flow get explicit *open* accounts (`Body` today)
whose balances may go negative and show what the model does not cover yet. Energy will
get its own ledger when heat is modeled.
