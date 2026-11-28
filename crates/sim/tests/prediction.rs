//! The simulation must reproduce the hand calculation in `docs/design/slice-01.md`.
//!
//! These tests run the test ship (`tests/scenarios/no_failures.toml`), whose hardware never
//! fails, so no seed matters and its voyage can be worked out by hand:
//!
//! 1. **CO₂ settles.** Six people exhale P = 6 × 1.0273 = 6.164 mol of CO₂ an hour. Each
//!    hour the scrubber strips the CO₂ from 72.8 m³ of the 1,000 m³ cabin, removing the
//!    share k = 1 − e^(−0.0728) = 0.0702 of what the cabin holds after the crew exhales. At
//!    equilibrium the amount at the end of each hour, n, satisfies n = (n + P)(1 − k), so
//!    n = P(1 − k)/k = 81.6 mol, or 0.2017 kPa.
//! 2. **O₂ leaks.** O₂ recovery returns one O₂ for every CO₂ the crew exhales, but each
//!    person breathes in 27.97 mol of O₂ a day and breathes out only 24.65 mol of CO₂. The
//!    other 3.32 mol leaves the air bound into body water, so the cabin loses
//!    6 × 3.32 = 19.90 mol of O₂ a day (0.049 kPa).
//! 3. **The crew is impaired, then dies.** Blood saturation falls below 90% at a cabin O₂
//!    of 15.86 kPa and below 50% at 11.4 kPa. Another 0.16 kPa of the launch O₂ sits in the
//!    cabin as CO₂ once it settles, so the crew is impaired after
//!    (21.2 − 15.86 − 0.16) / 0.049 ≈ 105 days and dies after
//!    (21.2 − 11.4 − 0.16) / 0.049 ≈ 196 days.

mod common;

use approx::assert_abs_diff_eq;
use sim::Sim;
use sim::foundation::time::Tick;
use sim::laws::biology::CauseOfDeath;
use sim::laws::chemistry::Substance;
use sim::state::change::Event;
use sim::state::crew::{Status, Vital};

/// The test ship, run until the start of day `day`.
fn test_ship_at(day: u64) -> Sim {
    let mut sim = Sim::new(&common::no_failures(), 1).expect("the test ship is valid");
    while sim.world().now < Tick(day * 24) {
        sim.step();
    }
    sim
}

#[test]
fn cabin_co2_settles_where_capture_equals_exhalation() {
    let co2 = test_ship_at(20).world().ship.cabin.atmosphere().co2;
    assert_abs_diff_eq!(co2.0, 0.2017, epsilon = 0.0005);
}

#[test]
fn the_cabin_loses_19_9_moles_of_oxygen_a_day_once_co2_settles() {
    let o2_on = |day| {
        let sim = test_ship_at(day);
        sim.world().ship.cabin.air.get(Substance::O2).0
    };
    let daily_loss = (o2_on(20) - o2_on(30)) / 10.0;
    assert_abs_diff_eq!(daily_loss, 19.90, epsilon = 0.01);
}

#[test]
fn the_crew_is_impaired_on_day_105_and_dies_on_day_196() {
    let (sim, reports) = common::run_voyage(&common::no_failures(), 1, 400);

    let first_day_of = |wanted: fn(&Event) -> bool| {
        reports
            .iter()
            .find(|report| report.events.iter().any(wanted))
            .map(|report| report.tick.day())
    };
    let impaired = first_day_of(|event| {
        matches!(
            event,
            Event::StatusChanged {
                to: Status::Impaired,
                ..
            }
        )
    })
    .expect("the crew becomes impaired");
    let lost = first_day_of(|event| matches!(event, Event::ShipLost)).expect("the ship is lost");

    assert!(
        (104..=106).contains(&impaired),
        "impaired on day {impaired}"
    );
    assert!((195..=197).contains(&lost), "lost on day {lost}");
    assert!(sim.world().crew.members.iter().all(|person| matches!(
        person.body.vital,
        Vital::Dead {
            cause: CauseOfDeath::Hypoxemia,
            ..
        }
    )));
}
