//! What:
//!  The held commit service's start state,
//!  its growing pause between looks,
//!  and the mark of a look that follows a pause.
//! Why:
//!  A start recovery already tried its held records,
//!  so the service starts with those skipped;
//!  a host without a working watch doubles the pause up to the bound its watch state allows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const service = HeldService.atStart(reports); service.grow(watched); service.pauseDue();
//! ```

use crate::the_background_commit_helper::landing_commits::service_journal::Recovery;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::{
    Handled,
    RecoveryReport,
};
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_settling::HeldService;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::held_commit_service_watch_and_push::{
    HELD_LOCK_POLL_FIRST,
    HELD_LOCK_POLL_LARGEST_WITHOUT_WATCH,
    HELD_LOCK_POLL_LARGEST_WITH_WATCH,
};
use std::collections::HashMap;
use std::collections::HashSet;
use std::time::Duration;

impl HeldService {
    /// What:
    ///  A service whose start recovery reported these batches held.
    /// Why:
    ///  That recovery already tried each of them and wrote the one line about it,
    ///  so the first look records their state without trying and saying them twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// HeldService.atStart(reports) // held = new Set(reports.filter(isHeld).map(r => r.seq))
    /// ```
    pub(crate) fn at_start(reports: &[RecoveryReport]) -> Self {
        let mut skip: HashSet<u64> = HashSet::new();
        for report in reports {
            if report.decision == Recovery::Hold && report.handled == Handled::Held {
                skip.insert(report.seq);
            }
        }
        return Self {
            last: HashMap::new(),
            waiting_seen: HashMap::new(),
            waiting: HashSet::new(),
            fallback: HELD_LOCK_POLL_FIRST,
            skip,
            pause: false,
        };
    }

    /// What:
    ///  Grows the pause after a look where no watch could be set.
    /// Why:
    ///  Doubling thins the looks out and the upper bound keeps a release noticed within a fixed time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.grow() // fallback = min(fallback * 2, LARGEST)
    /// ```
    pub(crate) fn grow(
        &mut self,
        watched: bool,
    ) {
        let largest: Duration = if watched {
            HELD_LOCK_POLL_LARGEST_WITH_WATCH
        } else {
            HELD_LOCK_POLL_LARGEST_WITHOUT_WATCH
        };
        self.fallback = self.fallback.saturating_mul(2).min(largest);
    }

    /// What:
    ///  Marks the next look as one that follows a pause.
    /// Why:
    ///  Only a pause tries a waiting record whose branch and locks are unchanged,
    ///  for a Git that ended without touching its lock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.pause_due()
    /// ```
    pub(crate) fn pause_due(&mut self) {
        self.pause = true;
    }
}
