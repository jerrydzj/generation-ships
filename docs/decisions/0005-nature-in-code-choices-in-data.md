# 0005: Nature in code, choices in data

**Decision:** Physical constants, chemistry and physiology are code, with cited sources.
Ship designs, starting air and crews are scenario files (TOML) whose field names carry
units. The scenario format is separate from the world's state types.

**Why:** A scenario should be able to describe any ship someone could build, but no
scenario should be able to change how oxygen binds to hemoglobin. Keeping the file format
separate lets it evolve (new fields, friendlier units) without touching simulation state.

**Consequences:** Experimenting with designs needs no recompiling; changing a law of
nature needs a code change, a source and a test.
