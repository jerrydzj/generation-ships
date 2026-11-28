# 0007: Matter held by its places

**Decision:** Every place that can hold matter (the cabin air, the accumulator, the inside
of the O₂ recovery machine, each body, and space) owns an `Inventory`. Inventories change
only through `World::apply`, by transfers and balanced reactions. `World::audit` checks
that the atoms of every element still equal the launch total.

**Why:** The central ledger of [0004](0004-matter-ledger.md) kept conservation by
construction, but it had to know every account, person and process, and every module that
read the air had to import it. Keeping each place's matter in the place keeps the
guarantee: Rust enforces privacy per module, so only the `state` layer can change an
inventory, and only through the two conserving operations. Each tick's journal, now the
list of every change, still says where every mole went and which process moved it.

**Consequences:** `World` maps each `Place` to its inventory, so a new place needs a
`Place` variant and a line in `World::places` and `World::contents_mut`. Unmodeled sides of
a flow stay *open* places (bodies today) whose amounts may go negative. Energy will be
conserved and audited the same way when heat is modeled. Supersedes
[0004](0004-matter-ledger.md).
