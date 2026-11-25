# 0002: Plain data and process functions, not an ECS

**Decision:** The world is a tree of plain structs (`Ship`, `Crew`, `Ledger`). Each hourly
process is a free function whose parameters are exactly the parts of the world it reads
and writes. `Sim::step` calls them in a fixed, visible order.

**Why:** An entity-component-system (ECS) stores state as tables of components so that
games with thousands of entities run fast. With 6 to 20 people and a few machines, it would
add indirection without speed we need. Explicit parameters make each process's
dependencies visible in its signature and easy to test on a miniature world.

**Revisit if:** entity counts grow by orders of magnitude, or processes need to run in
parallel.
