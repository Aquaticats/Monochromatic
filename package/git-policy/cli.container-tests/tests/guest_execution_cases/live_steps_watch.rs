//! The watch-count fixture case over the live-step state machine.

use crate::support;
use git_policy_cli_container_tests::guest_execution_live_steps::{
    InterruptSignal,
    LiveSignalBackend,
    LiveSteps,
};
use serde_json::Value;

/// Recording backend for the watch-count case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listeners = [];
/// ```
#[derive(Default)]
struct RecordingBackend {
    /// Whether a watch is installed right now.
    watched: bool,
    /// How many watch installations happened.
    watches: u32,
}

impl LiveSignalBackend for RecordingBackend {
    /// Mark the watch installed.
    fn watch(&mut self) {
        self.watched = true;
        self.watches = self.watches.saturating_add(1);
    }
    /// Mark the watch removed.
    fn unwatch(&mut self) {
        self.watched = false;
    }
    /// Ignore one stopped group in the watch-count case.
    fn stop_group(
        &mut self,
        _pid: u32,
    ) {
    }
    /// Ignore one signal ending in the watch-count case.
    fn end_as(
        &mut self,
        _signal: InterruptSignal,
    ) {
    }
    /// Ignore one line in the watch-count case.
    fn write_line(
        &mut self,
        _line: &str,
    ) {
    }
}

/// The listener-count text for the current watch state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// watched ? '1,1,1' : '0,0,0';
/// ```
fn watch_counts(watched: bool) -> String {
    // Report one listener per watched signal or none.
    // Why: The captured reading records each signal's listener count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return watched ? '1,1,1' : '0,0,0';
    // ```
    if watched {
        return String::from("1,1,1");
    }
    return String::from("0,0,0");
}

/// Check the captured watch-kept case over the state machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watching = keepTheWatchWhileAStepStarts(); const held = holdTheLiveStep(...); ...
/// ```
fn check_watch_case(case: &Value) -> Value {
    // Build the five readings the captured helper wrote.
    // Why: The watch must stay through a hold and disappear after the last token.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = counts(); const watching = keep(); const keptStart = counts(); ...
    // ```
    let mut steps: LiveSteps<RecordingBackend> = LiveSteps::new(RecordingBackend::default());
    let start: String = watch_counts(steps.watch_is_installed());
    let watch_token: u64 = steps.keep_watch_while_a_step_starts();
    let kept_start: String = watch_counts(steps.watch_is_installed());
    let step_entry: u64 = steps.hold_live_step(9001, String::from("child-ok"));
    let kept_hold: String = watch_counts(steps.watch_is_installed());
    assert!(steps.release_step(step_entry));
    let after_hold: String = watch_counts(steps.watch_is_installed());
    assert!(steps.release_watch(watch_token));
    let after_start: String = watch_counts(steps.watch_is_installed());
    let expected: &Value = &case["expected"];
    assert_eq!(Value::from(start.as_str()), expected["reading"]["start"]);
    assert_eq!(
        Value::from(kept_start.as_str()),
        expected["reading"]["keptStart"]
    );
    assert_eq!(
        Value::from(kept_hold.as_str()),
        expected["reading"]["keptHold"]
    );
    assert_eq!(
        Value::from(after_hold.as_str()),
        expected["reading"]["afterHold"]
    );
    assert_eq!(
        Value::from(after_start.as_str()),
        expected["reading"]["afterStart"]
    );
    return support::object_of(vec![
        ("status", Value::from(0)),
        ("stdout", Value::String(String::new())),
        ("stderr", Value::String(String::new())),
        (
            "reading",
            support::object_of(vec![
                ("start", Value::from(start.as_str())),
                ("keptStart", Value::from(kept_start.as_str())),
                ("keptHold", Value::from(kept_hold.as_str())),
                ("afterHold", Value::from(after_hold.as_str())),
                ("afterStart", Value::from(after_start.as_str())),
            ]),
        ),
    ]);
}

#[test]
fn live_steps_watch_case_matches_captured_reading() {
    let document: Value = support::fixture("live-steps.json");
    for test_case in support::cases(&document) {
        if support::field(test_case, "operation") != "watchLifecycle" {
            continue;
        }
        let actual: Value = check_watch_case(test_case);
        assert_eq!(actual, test_case["expected"], "watch record");
    }
}
