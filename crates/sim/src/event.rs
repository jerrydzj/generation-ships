//! Events: the sparse, human-meaningful record of what happened.
//!
//! Events are for reading. The complete numeric record of a tick is its journal (see
//! [`crate::ledger`]) plus the world state; events mark the moments worth telling.

use serde::Serialize;

use crate::body::tolerance::Co2Band;
use crate::body::{CauseOfDeath, Status};
use crate::crew::PersonId;
use crate::quantity::Kilopascals;
use crate::ship::UnitRef;

/// Something worth telling that happened during a tick.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    /// A unit stopped working.
    UnitFailed {
        /// The unit that failed.
        unit: UnitRef,
    },
    /// A failed unit was returned to service.
    UnitRepaired {
        /// The unit that was repaired.
        unit: UnitRef,
        /// Who finished the repair.
        by: PersonId,
    },
    /// Cabin CO₂ moved into a different band.
    Co2BandChanged {
        /// The previous band.
        from: Co2Band,
        /// The new band.
        to: Co2Band,
        /// Cabin CO₂ at the end of the tick.
        co2: Kilopascals,
    },
    /// A living person's condition changed.
    StatusChanged {
        /// Who.
        person: PersonId,
        /// The previous condition.
        from: Status,
        /// The new condition.
        to: Status,
    },
    /// A person died.
    Died {
        /// Who.
        person: PersonId,
        /// Why.
        cause: CauseOfDeath,
    },
    /// The last person aboard died.
    ShipLost,
}
