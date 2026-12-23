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
///     `wfwc_service_messages::StoppedView` is the plain stopped list reply shape.
/// Why:
///     The service sends this view to the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoppedView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::StoppedView;

/// What:
///     `impl ServiceCore` for the stopped list reply.
/// Why:
///     Keeping the stopped view method beside the core keeps one owner of the data.
impl ServiceCore {
    /// What:
    ///     `stopped_view` builds today's stopped list and recording state reply value.
    /// Why:
    ///     A reader shows today's refusals without touching Windows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stoppedView(): StoppedView
    /// ```
    pub fn stopped_view(&self) -> StoppedView {
        return StoppedView {
            left_out_count: self.data.stopped.left_out_count,
            recording: self.data.recording,
            today: self.data.stopped.day.clone(),
            entries: self.data.stopped.entries.clone(),
        };
    }
}
