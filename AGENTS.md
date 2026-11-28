# Agent instructions

## Code

Follow `docs/architecture.md`. In particular:

- A module of `crates/sim/src` uses only its own layer and the layers before it
  (`foundation`, `laws`, `state`, `processes`, `simulation`). `crates/sim/tests/layers.rs`
  checks this.
- Processes return changes; only `World::apply` changes the world.
- Every constant cites its source or is marked `PLACEHOLDER`.
- Every expected value in a test comes from a published source, a hand calculation or an
  invariant, never from copying the code's own output.

## Commits

Use Conventional Commits without a scope: `type: subject`.

**Types.** Use only these. Tests and docs that ship with a change take that change's type.

| Type | Use for |
|---|---|
| `feat` | A new capability or simulation behavior: a mechanic, subsystem, command or output |
| `fix` | Wrong behavior, a crash, or a wrong or newly sourced number |
| `refactor` | Restructuring with no change in behavior or output |
| `perf` | Speed or memory gains with no change in output |
| `test` | Tests only |
| `docs` | Documentation or comments only |
| `build` | Dependencies, toolchain or Cargo configuration |
| `chore` | Other maintenance that fits no type above |
| `revert` | Undoing an earlier commit: `revert: <original subject>` |

`refactor` and `perf` must leave every run identical for the same scenario and seed. If
output changes, the commit is `feat` or `fix`.

**Subject**

- At most 72 characters, including the type.
- Imperative mood: "add", not "added" or "adds".
- Lowercase, except proper nouns (NASA, Bosch) and code identifiers (`Sim::step`).
- No trailing period.
- Say what changes for the project, not which files changed.
- Mark breaking changes to the scenario format or public API with `!`: `feat!: rename
  scrubber airflow fields`.

Examples: `feat: add water recovery to close the oxygen loop`,
`fix: stop repairs from stalling just short of completion`,
`refactor: move unit reliability into its own module`.

**Body.** None unless asked. A trailer added by a tool, such as `Co-Authored-By:`, is not
a body.

**Rules**

- Commit only when asked, straight to `main` unless asked to branch. Never push unless asked.
- Make one logical change per commit. Split unrelated changes, however small.
- Every commit must pass `cargo fmt --all --check`, `cargo clippy --workspace --all-targets`
  with no warnings, and `cargo test --workspace`, so any commit can be checked out and
  bisected.
- Stage files by name and check `git status` first. Never commit `target/`, traces
  (`*.jsonl`) or scratch files.
- Never amend, rebase or force-push commits that exist on a remote, and never skip hooks
  with `--no-verify`.
