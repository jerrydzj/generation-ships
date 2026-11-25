# 0001: A pure, deterministic simulation core

**Decision:** All simulation rules live in `crates/sim`, which does no I/O and depends
only on its inputs: the scenario, the seed and the current world. Frontends are separate
crates.

**Why:** The same rules must eventually run in a terminal, a browser (WebAssembly), an iOS
app (Swift bindings), a Steam build and an agent benchmark. Determinism makes every bug
replayable from a scenario and a seed, and makes benchmark episodes reproducible.

**Consequences:** The core never reads a clock or calls an OS random-number source.
Replays are exact on one platform; across CPU architectures, `f64` results may differ
in the last bits.
