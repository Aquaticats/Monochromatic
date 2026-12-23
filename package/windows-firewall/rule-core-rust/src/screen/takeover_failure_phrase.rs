//! What:
//!     The person's words for the take-over step whose progress line came last.
//! Why:
//!     A failed run names what failed from the service's machine word without showing it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function takeoverFailurePhrase(last: TakeoverProgressLine | undefined): string
//! ```

/// What:
///     `TakeoverProgressLine` is one parsed progress line from the service.
/// Why:
///     The phrase reads its `what` word to choose the step name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverProgressLine } from '../takeover_progress.ts';
/// ```
use crate::takeover_progress::TakeoverProgressLine;

/// What:
///     `takeover_failure_phrase` names in the person's words the step whose progress line came last.
/// Why:
///     A failed run reports what failed using the service's machine words without showing them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverFailurePhrase(last: TakeoverProgressLine | undefined): string
/// ```
pub fn takeover_failure_phrase(last: Option<&TakeoverProgressLine>) -> String {
    // `match` picks the person's phrase for the last progress word or a safe general one.
    let phrase: &str = match last.map(|line| return line.what.as_str()) {
        Some("prepared") => "getting everything ready",
        Some("staged") => "copying the new programs beside the old ones",
        Some("stopped") => "stopping the older wfwc",
        Some("rules_applied") | Some("adding") | Some("added") => "moving your rules",
        Some("removing") | Some("removed") => "taking away the old rules",
        Some("binaries_swapped") => "putting the new programs in place",
        Some("service_configured") => "setting up the new background service",
        Some("files_kept") | Some("done") | Some("service_start_pending") => {
            "starting the new background service"
        }
        Some("rolling_back") | Some("rolled_back") => "putting the older version back",
        _ => "taking the older version's place",
    };
    // `.to_string()` copies the static phrase into the owned detail the report carries.
    return phrase.to_string();
}
