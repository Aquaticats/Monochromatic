//! What:
//!     The counting line shown while Windows reports the wfwc service as starting.
//! Why:
//!     A wait that can pass twenty seconds must say on the one moving line what it waits for and how long.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function serviceStartText(count: number, of: number, rollingBack: boolean): string
//! ```

/// What:
///     `TAKEOVER_DONE_STEP` is take-over step eight,
///     where the service is started and checked.
/// Why:
///     Waiting for the new service to start is the last take-over step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAKEOVER_DONE_STEP = 8;
/// ```
const TAKEOVER_DONE_STEP: usize = 8;
/// What:
///     `TAKEOVER_STEP_TOTAL` is how many take-over steps the service reports.
/// Why:
///     The waiting line counts the same steps as every other forward progress line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAKEOVER_STEP_TOTAL = 8;
/// ```
const TAKEOVER_STEP_TOTAL: usize = 8;

/// What:
///     `service_start_text` writes the waiting line for the new service or the older one.
/// Why:
///     A person waiting after a restart sees what the wait is about and how many seconds are left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceStartText(count: number, of: number, rollingBack: boolean): string {
///   const wait = rollingBack
///     ? `Waiting for the older service to start: ${count} of ${of} seconds`
///     : `Waiting for the new background service to start: ${count} of ${of} seconds`;
///   return rollingBack ? wait : `Step 8 of 8: ${wait}`;
/// }
/// ```
pub(crate) fn service_start_text(
    count: usize,
    of: usize,
    rolling_back: bool,
) -> String {
    if rolling_back {
        // A put-back is one step, so its waiting line carries no step number.
        return format!("Waiting for the older service to start: {count} of {of} seconds");
    }
    // The forward wait is take-over step eight, so the line names that step first.
    return format!(
        "Step {TAKEOVER_DONE_STEP} of {TAKEOVER_STEP_TOTAL}: Waiting for the new background service to start: {count} of {of} seconds"
    );
}
