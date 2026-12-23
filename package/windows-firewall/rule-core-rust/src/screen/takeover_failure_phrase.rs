//! What:
//!     The person's words for the take-over step whose progress line came last.
//! Why:
//!     A failed run names what failed from the service's machine word without showing it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function takeoverFailurePhrase(last: TakeoverProgressLine | undefined, puttingBack: boolean): string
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
    // `false` names a forward step when the caller does not say the direction.
    return takeover_failure_phrase_with_direction(last, false);
}

/// What:
///     `takeover_failure_phrase_with_direction` names the step with the direction it ran in.
/// Why:
///     Rolling back has its own words for rule and service steps,
///     so the named step is the one that was being done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverFailurePhraseWithDirection(last: TakeoverProgressLine | undefined, puttingBack: boolean): string
/// ```
pub fn takeover_failure_phrase_with_direction(
    last: Option<&TakeoverProgressLine>,
    putting_back: bool,
) -> String {
    // `what` is the machine word of the last progress line or none.
    let what: Option<&str> = last.map(|line| return line.what.as_str());
    // `match` picks the person's phrase for the last progress word or a safe general one.
    let phrase: &str = match what {
        Some("prepared") => "getting everything ready",
        Some("staged") => "copying the new programs beside the old ones",
        Some("stopped") => "stopping the older wfwc",
        Some("rules_applied") => "putting your rules in place",
        Some("adding") | Some("added") => {
            if putting_back {
                "putting your old rules back"
            } else {
                "moving your rules"
            }
        }
        Some("removing") | Some("removed") => {
            if putting_back {
                "taking back the new rules"
            } else {
                "taking away the old rules"
            }
        }
        Some("binaries_swapped") => "putting the new programs in place",
        Some("service_configured") => "setting up the new background service",
        Some("files_kept") => "setting the older wfwc's files aside",
        Some("done") => "finishing the take-over",
        Some("service_start_pending") => {
            if putting_back {
                "starting the older background service"
            } else {
                "starting the new background service"
            }
        }
        Some("rolling_back") | Some("rolled_back") => "putting the older version back",
        _ => "taking the older version's place",
    };
    // `.to_string()` copies the static phrase into the owned detail the report carries.
    return phrase.to_string();
}

/// What:
///     `takeover_other_build_phrase` says the take-over went on with another build than the one that began it.
/// Why:
///     A person who downloaded a newer wfwc in between learns why the service program differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverOtherBuildPhrase(): string { return "another build of wfwc began this"; }
/// ```
pub fn takeover_other_build_phrase() -> String {
    // `.to_string()` owns the plain phrase rule-core hands to the screen.
    return "another build of wfwc began this".to_string();
}
