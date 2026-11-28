# Slice 1: one sealed cabin

Six crew in a sealed 1,000 m³ cabin with a fission reactor, a CO₂ scrubber and O₂
recovery. Units fail at random; assigned crew repair them at a speed set by their
proficiency and capacity. After launch nothing else happens.

**Result:** the ship suffocates in about 196 days. It recovers oxygen from exhaled CO₂
but not from the water the body makes, and that is the correct physics for this ship.
Slice 2 (water recovery) is what keeps it alive.

## Hardware (all built and tested today)

| Subsystem | Basis | Model |
|---|---|---|
| Reactor | NASA Kilopower 10 kWe: U-235 core, 8 Stirling convertors × 1.25 kW | Output = working convertors × 1.25 kW. Convertors are sealed next to the core, so failures are permanent. |
| CO₂ scrubber | ISS Four Bed CO₂ Scrubber (zeolite beds) | Each unit strips all CO₂ from 36.4 m³ of air per hour. Exact capture over a tick: n·(1 − e^(−Qt/V)). |
| O₂ recovery | Bosch reactor (ground-tested) + PEM electrolyzer (ISS OGA) | Net CO₂ → C + O₂, up to 4 mol/h per unit; any excess is vented. Energy 4·F·1.9 V ≈ 733 kJ per mol O₂. |

## Body

- **Breathing (BVAD Rev 2, Table 3-31):** 0.895 kg O₂ in and 1.085 kg CO₂ out per
  person per day, for an RQ of 0.88.
- **Blood:** inspired O₂ = cabin O₂ × (P − 6.3)/P; lung O₂ = inspired − 5.3/RQ;
  arterial O₂ = lung − 1.0 kPa; saturation from the Severinghaus equation.
- **Capacity** = saturation factor × CO₂ factor, each a linear ramp:

| Measure | Full | Falls to 0 | Death |
|---|---|---|---|
| Saturation | ≥ 90% | 90% → 50% | < 50% for 1 h |
| Cabin CO₂ | ≤ 0.5 kPa | 0.5 → 7 kPa | ≥ 10 kPa for 1 h |

## Crew and repairs

- **Proficiency** (per person, per subsystem) × **capacity** = **performance**.
- Assigned, able crew pair one-to-one with failed units. Each pair adds 1 h × (8/24) ×
  performance of work per tick, and a repair needs 8 h of work.
- Units fail with hourly probability 1 − e^(−1 h / MTBF).

## Prediction, checked by `crates/sim/tests/prediction.rs`

The tests run the test ship, `crates/sim/tests/scenarios/no_failures.toml`: this ship with
hardware that never fails. With no failures:

1. The O₂ leak is 6 × (27.97 − 24.65) = 19.9 mol/day, or 0.049 kPa/day.
2. Another 0.16 kPa of oxygen sits in the cabin as CO₂ once the scrubber reaches
   equilibrium (CO₂ rises from 0.04 to 0.20 kPa).
3. Saturation reaches 90% at a cabin O₂ of 15.86 kPa, so the crew is impaired after
   (21.2 − 15.86 − 0.16)/0.049 ≈ **day 105**.
4. Saturation reaches 50% at 11.4 kPa, so the crew dies after (21.2 − 11.4 − 0.16)/0.049
   ≈ **day 196**.

The original estimate (day 108 and day 199) left out step 2. The first simulation run
caught the 3-day gap.

## Placeholders to source

- Scrubber power per unit (700 W).
- MTBF of scrubber and O₂ recovery units (1 year).
- Repair work per unit (8 h).
- Time that lethal blood oxygen or CO₂ takes to kill (1 h).

## Known gaps

The crew have identical bodies, so they die in the same hour. Slice 1 ignores
acclimatization, the breathing response to CO₂, heat, water, food, spare parts, Bosch
catalyst fouling, reactor fuel and waste heat, and accidents.

## Sources

- NASA, *Life Support Baseline Values and Assumptions Document*, NASA/TP-2015-218570 Rev 2 (2022).
- NASA/LANL Kilopower and KRUSTY results (NTRS 20205009351).
- NASA Glenn Stirling convertor extended operation (103,000 h without degradation, 2016).
- NASA Series-Bosch papers (NTRS 20140002615) and ICES-2026-114 (Four Bed CO₂ Scrubber design point).
- US OSHA permissible exposure limit for CO₂ (0.5%, 29 CFR 1910.1000); US EPA CO₂ appendix;
  Langford (2005), *Carbon dioxide poisoning*.
- Ernsting (1963), on loss of consciousness as blood O₂ saturation falls below 50%.
- Severinghaus (1979), simple accurate equations for the human blood O₂ dissociation curve.
- West and Luks, *West's Respiratory Physiology: The Essentials*, for normal lung and blood
  gas values; MedlinePlus, "Blood gases", for the normal arterial ranges the tests check.
