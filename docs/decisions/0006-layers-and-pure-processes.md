# 0006: Five layers and pure processes

**Decision:** The `sim` crate has five layers, one folder each: `foundation`, `laws`,
`state`, `processes` and `simulation`. A layer uses only itself and the layers before it,
and `crates/sim/tests/layers.rs` enforces this. Each process is a pure function that reads
parts of the state and returns the changes it makes; `World::apply` is the only code that
changes the world.

**Why:** The first layout grouped modules by topic, and their imports formed cycles
(`ledger` ↔ `processes`, `ship` → `ledger` → `crew` → `ship`), which Rust allows inside one
crate. Ordering the layers by what depends on what makes each folder readable on its own,
from the vocabulary up to the loop. A pure process can be tested by comparing its output
with an expectation worked out by hand. Routing every change through one function means
the same checks will guard an agent's commands.

**Consequences:** Rust's `&mut` parameters already kept processes from interfering, so the
gain is clarity and simpler tests, not safety. Each `mod.rs` only lists its modules. Amends
[0002](0002-plain-data-and-process-functions.md).
