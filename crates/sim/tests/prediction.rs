//! The simulation must reproduce the hand calculation in `docs/design/slice-01.md`.
//!
//! With no failures, the cabin loses 19.9 mol of O₂ a day (0.049 kPa a day): the oxygen
//! the crew breathes in but does not breathe out as CO₂. Another 0.16 kPa of oxygen sits
//! in the cabin as CO₂ once the scrubber reaches equilibrium (CO₂ rises from 0.04 to
//! 0.20 kPa). Blood saturation falls below 90% at a cabin O₂ of 15.86 kPa, and below 50%
//! at 11.4 kPa. So by hand:
//!
//! - impaired after (21.2 − 15.86 − 0.16) / 0.049 ≈ 105 days, and
//! - dead after (21.2 − 11.4 − 0.16) / 0.049 ≈ 196 days.

mod common;

use sim::laws::biology::CauseOfDeath;
use sim::state::change::Event;
use sim::state::crew::{Status, Vital};

#[test]
fn without_failures_the_crew_is_impaired_on_day_105_and_dies_on_day_196() {
    let scenario = common::first_launch_without_failures();
    let (sim, reports) = common::run_voyage(&scenario, 1, 400);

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
