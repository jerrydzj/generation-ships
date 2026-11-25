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
   objects or callbacks, so it can be inspected, compared, serialized and restored.
4. **Matter is conserved by construction.** Every mole lives in a ledger account and
   moves only through journaled transfers and balanced reactions.
5. **Nature lives in code; choices live in data.** Physics, chemistry and physiology are
   constants and functions with cited sources. Ship designs and crews are scenario files.
6. **Every number has a basis.** A constant cites its source or is marked `PLACEHOLDER`.

## Crates

| Crate | Role | Depends on |
|---|---|---|
| `sim` | The simulation. Compiles to native code, and later to WebAssembly and Swift bindings. | `serde`, `rand_chacha` |
| `cli` | The `gs` binary: argument parsing, scenario files, log, trace, batch runs. | `sim`, `clap`, `toml`, `serde_json`, `anyhow` |

Future shells become sibling crates (`web`, `ffi`, `bench`). None of them may contain
simulation rules.

## Modules of `sim`, by layer

Each layer may use the layers above it, never the ones below.

| Layer | Modules | Question it answers |
|---|---|---|
| Foundations | `quantity`, `time`, `physics`, `chemistry`, `random` | What units, laws and randomness exist? |
| Things | `ship` (cabin, reactor, scrubber, O₂ recovery, units), `crew`, `body` | What exists, and what are its properties? |
| Bookkeeping | `ledger` | Where is every mole? |
| Dynamics | `processes` | What happens in one hour? |
| Interface | `scenario`, `world`, `report`, `event`, `Sim` | What goes in and comes out? |

Domain modules (`ship`, `body`) hold data and pure formulas, such as "how much CO₂ does
this scrubber capture from this air". Processes hold the hourly state changes, such as
"capture it and move it to the accumulator".

## One tick

`Sim::step` runs seven processes in a fixed order. Each is a plain function whose
arguments are exactly what it reads (`&`) and writes (`&mut`):

```rust
failures::run(ship, &randomness, now, &mut events);          // units break
breathing::run(crew, ledger);                                // O₂ → bodies → CO₂
let budget = power::allocate(ship);                          // share the reactor
scrubbing::run(&ship.scrubber, &ship.cabin, budget.share, ledger);
oxygen_recovery::run(&ship.oxygen_recovery, budget.share, ledger);
physiology::run(crew, &air, now, &mut events);               // bodies respond
repairs::run(ship, crew, &mut events);                       // crew fix units
```

The signatures are the dependency graph. A process that does not take `crew` cannot
touch the crew, and a test can run any process on a hand-built miniature world.

## The ledger

Accounts: `Cabin`, `Accumulator` (captured CO₂), `OxygenRecovery` (where Bosch carbon
builds up), `Body(person)` and `Space`. Balances change only through:

- `transfer(process, substance, from, to, amount)`, and
- `react(process, reaction, account, extent)`, which applies a balanced equation.

Each call appends a journal entry tagged with the process that made it, and the balances
are private, so nothing can change them silently. `Ledger::audit` checks that atoms of
every element are conserved and that no closed account is overdrawn. Debug builds run it
after every tick. `Body` accounts are *open*: the food and water that balance a body's
gas exchange are not modeled yet, so their balances may go negative.

## Randomness

Randomness is counter-based. A draw is a pure function of (seed, decision, tick): the
decision picks a ChaCha8 stream and the tick picks the position in it. So:

- the world needs no random-generator state;
- adding a random process never changes the outcomes of existing ones; and
- two scenarios with the same seed face the same luck, so a batch comparing designs
  measures the design, not the dice ("common random numbers").

New kinds of random decisions get a new `random::Draw` variant with its own stream tag.

## Observability

| Output | Density | Use |
|---|---|---|
| Events | Sparse: failures, repairs, CO₂ bands, status changes, deaths | Reading the story |
| Journal | Every transfer and reaction, every tick | Auditing exactly where matter went |
| Trace (`--trace file.jsonl`) | One JSON line per tick: events, power, journal, air, crew, units | Debugging and analysis with `jq` or pandas |

The seed and scenario are the source of truth. A trace never needs to be stored, because
rerunning with `--trace` recreates it exactly.

## Testing

| Kind | Where | Checks |
|---|---|---|
| Unit | next to the code (`#[cfg(test)]`) | Formulas against textbook values: ideal gas, Severinghaus P50, BVAD conversions, repair times |
| Process | each `processes/*.rs` | One process on a launch world: equilibrium CO₂, venting, failure rate vs. MTBF |
| Integration | `crates/sim/tests/` | Determinism, conservation over full voyages, scenario validation, serializability |
| Prediction | `tests/prediction.rs` | The run matches the hand calculation in the design doc to within a day |

## How to extend

- **A new substance:** add a `Substance` variant with its composition. Molar mass,
  atom counting and audits follow automatically.
- **A new reaction:** add a `Reaction` variant and its `Equation`. The balance test
  covers it automatically.
- **A new subsystem:** add a module under `ship/`, a `Subsystem` variant, a scenario
  section, a process, and one line in `Sim::step`.
- **A new random decision:** add a `Draw` variant. Existing outcomes do not change.
- **A new body mechanism:** extend `Body` and `body::*`. Callers use `capacity` and
  `respond_to`, so they do not change.
- **Derived proficiency (aptitude, skill):** change `Person::proficiency`. Callers do
  not change.
- **Player or agent input:** add a `Command` enum and `Sim::apply(command)`. Commands are
  data, so an agent's tool calls map onto them directly.
- **Partial observability (the agent bench):** add an observation layer that turns the
  `World` into what sensors report, which may be noisy, delayed or broken. Events then
  split into ground truth (for scoring) and perceptions (for the agent).

## Known limits of this design

- `f64` results can differ in the last bits across CPU architectures, so replays are
  exact on the same platform, not guaranteed across platforms.
- One tick is one hour for every process. Fast physiology or slow social dynamics may
  later need sub-steps or longer periods inside their own process.
