//! What:
//!  The round's housekeeping bound carried as a named type.
//! Why:
//!  `MayStartTheNextGroup` is implemented by this type rather than by a closure this crate cannot keep.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class HousekeepingMayStart { mayStart() { return mayStartHousekeeping(this.slice, this.started); } }
//! ```

use crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::HousekeepingOfOneRound;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_items_side_by_side::MayStartTheNextGroup;

use super::service_work_drain_housekeeping_and_upkeep::may_start_housekeeping;

/// What:
///  The round's housekeeping bound carried as a named type.
/// Why:
///  `MayStartTheNextGroup` is implemented by this type rather than by a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HousekeepingMayStart { mayStart() { return mayStartHousekeeping(this.slice, this.started); } }
/// ```
pub(super) struct HousekeepingMayStart<'lifetime> {
    /// The slice of housekeeping this round has to spend.
    pub(super) slice: &'lifetime HousekeepingOfOneRound,
    /// Whether the round has started any housekeeping yet.
    pub(super) started: &'lifetime mut bool,
}

impl MayStartTheNextGroup for HousekeepingMayStart<'_> {
    fn may_start(&mut self) -> bool {
        return may_start_housekeeping(self.slice, self.started);
    }
}

/// What:
///  The housekeeping check of one round over its slice and whether it started any.
/// Why:
///  One construction keeps both call sites in the drain reading as one check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mayStartNow(slice, started) // HousekeepingMayStart
/// ```
pub(super) fn may_start_now<'lifetime>(
    slice: &'lifetime HousekeepingOfOneRound,
    started: &'lifetime mut bool,
) -> HousekeepingMayStart<'lifetime> {
    return HousekeepingMayStart {
        slice,
        started,
    };
}
