//! Controls for keeping the failed forward step when rollback prints its own lines.

/// What:
///     `crate::takeover_run_tracking::TakeoverRunTracking` remembers the forward and last lines.
/// Why:
///     The controls feed service lines and check which step the failure screen names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverRunTracking } from './takeover_run_tracking.ts';
/// ```
use crate::takeover_run_tracking::TakeoverRunTracking;
/// What:
///     `wfwc_rule_core::{ TakeoverProgressLine, screen::takeover_failure_phrase }` build a line and name its step.
/// Why:
///     The controls compare the named step with the person's phrase for the failing action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverProgressLine, takeoverFailurePhrase } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    TakeoverProgressLine,
    screen::takeover_failure_phrase,
};

fn line(
    what: &str,
    count: usize,
    of: usize,
) -> TakeoverProgressLine {
    return TakeoverProgressLine {
        what: what.to_string(),
        count,
        of,
    };
}

/// Rollback rule counts after the rollback line never replace the forward step that failed.
#[test]
fn rollback_lines_keep_the_forward_step_that_failed() {
    let mut tracking: TakeoverRunTracking = TakeoverRunTracking::new();
    tracking.observe(line("rules_applied", 4, 8));
    tracking.observe(line("binaries_swapped", 5, 8));
    tracking.observe(line("rolling_back", 1, 1));
    tracking.observe(line("added", 40, 153));
    tracking.observe(line("removed", 100, 1906));
    tracking.observe(line("rolled_back", 1, 1));
    assert_eq!(
        takeover_failure_phrase(tracking.failure_line()),
        "putting the new programs in place"
    );
    assert_eq!(
        tracking.last_line().map(|line| return line.what.as_str()),
        Some("rolled_back")
    );
}

/// Each later step has its own line and names that step when it fails.
#[test]
fn later_steps_have_their_own_named_phrases() {
    for (what, phrase) in [
        ("binaries_swapped", "putting the new programs in place"),
        (
            "service_configured",
            "setting up the new background service",
        ),
        ("files_kept", "starting the new background service"),
        ("done", "starting the new background service"),
        (
            "service_start_pending",
            "starting the new background service",
        ),
    ] {
        let mut tracking: TakeoverRunTracking = TakeoverRunTracking::new();
        tracking.observe(line(what, 1, 8));
        assert_eq!(takeover_failure_phrase(tracking.failure_line()), phrase);
    }
}
