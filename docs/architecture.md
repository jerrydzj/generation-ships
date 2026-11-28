# Architecture

The simulation is a deterministic function from one hour's world to the next. Everything
else (terminals, browsers, phones, Steam, agent benchmarks) is a shell around it.

## Principles

1. **The core is pure.** `crates/sim` reads no files, clock or input and prints nothing.
   A frontend builds a `Sim` from a `Scenario` and a seed, calls `step()` once per
   simulated hour, and reads the `World` and the `TickReport` it returns.
2. **The core is deterministic.** The next world depends only on the current world and
   the seed. The same scenario and seed always produce the same voyage.
3. **The world is plain data.** It holds no random-generator state, file handles, trait
   objects or callbacks, so it can be inspected, compared and serialized.
4. **Processes read; one function writes.** Each process is a pure function from the
   parts of the world it reads to the changes it makes. `World::apply` is the only code
   that changes the world.
5. **Matter is conserved by construction.** Every mole sits in one place's inventory and
   moves only through transfers and balanced reactions.
6. **Nature lives in code; choices live in data.** Physics, chemistry and biology are
   constants and functions with cited sources. Ship designs and crews are scenario files.
7. **Every number has a basis.** A constant cites its source or is marked `PLACEHOLDER`.

## Crates

| Crate | Role | Depends on |
|---|---|---|
| `sim` | The simulation. Compiles to native code, and later to WebAssembly and Swift bindings. | `serde`, `rand_chacha` |
| `cli` | The `gs` binary: argument parsing, scenario files, log, trace, batch runs. | `sim`, `clap`, `serde`, `toml`, `serde_json`, `anyhow` |

Future shells become sibling crates (`web`, `ffi`, `bench`). None of them may contain
simulation rules.

## Layers of `sim`

Each layer is one folder of `crates/sim/src` and one Rust module; each file in the folder
is one submodule. A layer uses only itself and the layers before it in this table, so
every dependency points up the table. Rust allows modules of one crate to refer to each
other in any direction, so `crates/sim/tests/layers.rs` fails if a file names a later
layer.

| Layer | Modules | Holds |
|---|---|---|
| `foundation` | `quantities`, `time`, `random` | The vocabulary: typed quantities, the clock, seeded randomness |
| `laws` | `physics`, `chemistry`, `biology` | Constants and pure formulas that hold for every ship and every person |
| `state` | `matter`, `ship`, `crew`, `world`, `change` | The world as plain data, and the only ways it can change |
| `processes` | one module per process | What happens each hour: pure functions from state to changes |
| `simulation` | `sim`, `scenario`, `report` | The tick loop, the scenario it starts from and the report it returns |

Three rules decide where code goes:

- **A formula true of nature goes in `laws`**, such as the ideal gas law or the oxygen
  saturation of blood.
- **A property of a design goes with its type in `state`**, if it reads only that type's
  own data, such as a scrubber's power demand.
- **What happens during an hour goes in a process**, such as capturing CO₂.

Each folder's `mod.rs` only lists its modules and says what the layer holds. One module
holds one entity: the ship, the crew, matter, the world, or the kinds of change.

## One tick

`Sim::step` runs seven processes in a fixed order. Each reads the parts of the world it
needs and returns a list of changes, which `World::apply` makes before the next process
runs. The scrubber and O₂ recovery also return the power they drew:

```rust
failures::run(&ship, &randomness, now)                    // units break
breathing::run(&crew, &ship.cabin)                        // O₂ → bodies → CO₂
power::allocate(&ship)                                    // share the reactor
scrubbing::run(&ship.scrubber, &ship.cabin, share)        // cabin CO₂ → accumulator
oxygen_recovery::run(&ship.oxygen_recovery, &ship.accumulator, share)
physiology::run(&crew, &air, now)                         // bodies respond
repairs::run(&ship, &crew)                                // crew fix units
```

The arguments are the dependency graph: a process that does not take `crew` cannot see
the crew. Processes receive only shared references (`&`), which Rust does not let them
modify, so the compiler guarantees that they change nothing. Power allocation is the one
process that returns no changes: slice 1 stores no electricity, so its budget goes
straight to the scrubber and O₂ recovery.

## Changes and matter

Every change to the world is a `Change`:

| Change | What `World::apply` does |
|---|---|
| `Transfer` | Moves an amount of one substance from one place to another |
| `React` | Runs a balanced reaction inside one place |
| `Fail` | Takes a working unit out of service |
| `Repair` | Adds repair work to a failed unit, returning it to service when the work is done |
| `Respond` | Sets a body's blood oxygen, capacity, exposure and, if it died, its death |

Matter lives in places: the cabin air, the accumulator, the inside of the O₂ recovery
machine, each body, and space. Each place owns an `Inventory`, the amount of each
substance it holds. Rust enforces privacy per module, and an inventory's amounts can be
changed only from inside the `state` layer, so matter moves only through `Transfer`, which
conserves every substance, and `React`, which conserves every element.

`World::audit` checks that the atoms of every element still equal the launch total and
that no closed place holds a negative amount. Debug builds run it after every tick. Bodies
are *open* places: the food and water that balance a body's gas exchange are not modeled
yet, so their amounts may go negative.

`World::apply` also returns an event when a change is worth telling: a unit fails, a
repair finishes, a person's status changes or a person dies. `Sim::step` adds the events
that span a whole tick: cabin CO₂ entering a new band, and the ship being lost.

## Randomness

Randomness is counter-based. A draw is a pure function of (seed, decision, subject,
tick): the decision and its subject, such as "does scrubber unit 2 fail?", pick a ChaCha8
stream, and the tick picks the position in it. So:

- the world needs no random-generator state;
- adding a random process never changes the outcomes of existing ones; and
- two scenarios with the same seed face the same luck, so a batch comparing designs
  measures the design, not the dice ("common random numbers").

A new kind of random decision gets a new `random::Decision` variant with its own tag.

## Observability

| Output | Density | Use |
|---|---|---|
| Events | Sparse: failures, repairs, CO₂ bands, status changes, deaths | Reading the story |
| Journal | Every change, every tick, with the process that made it | Seeing exactly what happened and why |
| Trace (`--trace file.jsonl`) | One JSON line per tick: events, power, journal, air, crew, units | Debugging and analysis with `jq` or pandas |

The journal is a complete record: applying a tick's changes in order to the world before
it gives the world after it, apart from the clock. The seed and scenario are the source
of truth, so a trace never needs to be stored; rerunning with `--trace` recreates it
exactly.

## Testing

Every expected value in a test comes from outside the code: a published source, a hand
calculation, or an invariant such as conservation. Scientific computing calls the first
kind *validation* (is the model right?) and the other two *verification* (does the code
compute the model right?). Each fact is tested once, at its own level:

| Level | Where | Checks | Example |
|---|---|---|---|
| Laws | next to the code (`#[cfg(test)]`) | Formulas against published values | Sea-level blood saturation is about 97.5% |
| State | next to the code | Changes keep their invariants | A transfer conserves atoms |
| Processes | next to the code | The process's own logic, taking law outputs as inputs | The dead do not breathe |
| Simulation | `crates/sim/tests/` | Hand-calculated voyages, invariants every tick, determinism, the layer order | The test ship's crew dies on day 196 |

Unit tests build small states by hand with `state::fixtures`, which follow the slice 1
design. Simulation tests with hand-calculated answers run the test ship,
`crates/sim/tests/scenarios/no_failures.toml`, so tuning the game's scenario cannot break
them. Tests of invariants run the shipped scenario, because invariants must hold for the
ship people actually fly.

## How to extend

- **A new substance:** add a `Substance` variant with its composition. Molar mass, atom
  counting and audits follow automatically.
- **A new reaction:** add a `Reaction` variant and its `Equation`. The balance test covers
  it automatically.
- **A new place for matter:** add a `Place` variant, its inventory and a line in
  `World::places` and `World::contents_mut`.
- **A new subsystem:** add its type to `state/ship.rs`, a `Subsystem` variant and its arms
  in `Ship::bank` and `Ship::bank_mut`, its power demand in `power::allocate`, a scenario
  section, a process with its `Process` name, two lines in `Sim::step`, and its count in
  the CLI trace's `WorkingUnits`.
- **A new kind of change:** add a `Change` variant and its arm in `World::apply`.
- **A new random decision:** add a `Decision` variant with its own tag. Existing outcomes
  do not change.
- **A new body mechanism:** put its physiology in `laws/biology.rs`, its state in `Body`,
  and its hourly response in the physiology process.
- **Derived proficiency (aptitude, skill):** change `Person::proficiency`. Callers do
  not change.
- **Player or agent input:** add a `Command` enum and a process that turns commands into
  changes. Commands are data, so an agent's tool calls map onto them directly, and
  `World::apply` checks them like every other change.
- **Partial observability (the agent bench):** add an observation module to the
  simulation layer that turns the `World` into what sensors report, which may be noisy,
  delayed or broken. Events then split into ground truth (for scoring) and perceptions
  (for the agent).

## Known limits of this design

- `f64` results can differ in the last bits across CPU architectures, so replays are
  exact on the same platform, not guaranteed across platforms.
- One tick is one hour for every process. Fast physiology or slow social dynamics may
  later need sub-steps or longer periods inside their own process.
- Processes run one after another within a tick, so their order is part of the model:
  the crew breathes before the scrubber runs.
