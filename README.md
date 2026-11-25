# Generation Ships

A simulation of a self-contained ship carrying people between stars, built from physics,
chemistry and physiology up. Nothing above that level is scripted: if people die, a body
failed, and the log shows why.

Right now it is slice 1: six crew in a sealed cabin with a fission reactor, a CO₂
scrubber and an O₂ recovery machine, all modeled on hardware that exists today.

## Run it

```sh
cargo gs run --seed 9          # one voyage, printed as a log
cargo gs run --seed 9 --trace run.jsonl   # plus every tick's complete record
cargo gs batch --seeds 1000    # many voyages, summarized
cargo test                     # every check, including the hand-calculated prediction
```

`cargo gs` is an alias (see `.cargo/config.toml`) for a release build of the `gs` binary.
Edit `scenarios/first_launch.toml` to change the ship or the crew assignments.

If your shell cannot find `cargo`, add `. "$HOME/.cargo/env"` to `~/.zshenv`.

## Layout

```
crates/sim/   the simulation core: pure, deterministic, no I/O
crates/cli/   the `gs` command: arguments, files, printing
scenarios/    starting conditions and ship designs, as TOML
docs/         architecture, design notes, decisions and the ideas parking lot
```

Start with [`docs/architecture.md`](docs/architecture.md), then
[`docs/design/slice-01.md`](docs/design/slice-01.md).
