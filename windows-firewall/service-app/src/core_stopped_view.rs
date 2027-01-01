//! What:
//!     The stopped-view read reply built from the service core.
//! Why:
//!     A sibling implementation block keeps the main core file under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // `coreStoppedView.ts` adds `stoppedView()` to `ServiceCore`.
//! ```

/// What:
///     `crate::core::ServiceCore` is the service decision state this method reads.
/// Why:
///     The stopped list comes straight from the core's persisted data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::refusals_questions::what_blocks` says who blocked a stopped program.
/// Why:
///     The list says under a program when nobody did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { whatBlocks } from './refusals_questions.ts';
/// ```
use crate::refusals_questions::what_blocks;
/// What:
///     `wfwc_service_messages::{ DecidedBy, StoppedEntry, StoppedView }` are who made an answer,
///     one stopped program and the reply with all of them.
/// Why:
///     The service sends this view to the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DecidedBy, StoppedEntry, StoppedView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    DecidedBy,
    StoppedEntry,
    StoppedView,
};

/// What:
///     `impl ServiceCore` for the stopped list reply.
/// Why:
///     Keeping the stopped view method beside the core keeps one owner of the data.
impl ServiceCore {
    /// What:
    ///     `stopped_view` builds today's stopped list and recording state reply value,
    ///     and marks the programs whose question nobody answered.
    /// Why:
    ///     A reader shows today's refusals without touching Windows.
    ///     Such a block ends with a restart or with a decision,
    ///     so whether it holds is worked out each time and not stored.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stoppedView(now: number, boot: number): StoppedView
    /// ```
    pub fn stopped_view(
        &self,
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> StoppedView {
        let mut entries: Vec<StoppedEntry> = self.data.stopped.entries.clone();
        for entry in &mut entries {
            entry.nobody_answered = what_blocks(self, entry, now_unix_seconds, current_boot_id)
                == Some(DecidedBy::Countdown);
        }
        return StoppedView {
            left_out_count: self.data.stopped.left_out_count,
            recording: self.data.recording,
            today: self.data.stopped.day.clone(),
            entries,
        };
    }
}
