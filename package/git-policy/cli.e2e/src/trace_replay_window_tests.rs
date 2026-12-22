//! Captured-fixture controls for trace path naming and window selection.

use super::*;
use crate::seeded_random::SeededRandom;
use crate::trace_replay_committed_shapes::TraceReplayCommitShape;
use crate::trace_replay_fixture_reading::{
    assert_error_matches,
    assert_next_after,
    array,
    field,
    fixture,
    number,
    source_from_row,
    text,
};
use crate::trace_replay_fixture_records::{
    parse_window,
    parse_trace,
};
use serde_json::Value;

#[test]
fn trace_paths_match_captured_number_spelling() {
    let root: Value = fixture();
    let trace_replay: &Value = field(&root, "traceReplay");
    for row in array(trace_replay, "tracePath") {
        let value: f64 = number(field(row, "value"));
        assert_eq!(
            trace_path(value),
            text(row, "text"),
            "{}",
            text(row, "id")
        );
    }
}

#[test]
fn select_trace_window_matches_captured_accepted_and_rejected_rows() {
    let root: Value = fixture();
    let trace_replay: &Value = field(&root, "traceReplay");
    let traces: &Value = field(trace_replay, "traces");
    for row in array(trace_replay, "selectTraceWindow") {
        let trace_name: &str = text(row, "traceName");
        let trace: TraceReplayTrace = parse_trace(field(traces, trace_name));
        let mut random: SeededRandom = source_from_row(row);
        let length: f64 = number(field(row, "length"));
        let max_changes: f64 = number(field(row, "maxChanges"));
        match select_trace_window(
            &trace,
            &mut random,
            length,
            max_changes,
        ) {
            Ok(window) => {
                assert!(
                    row.get("error").is_none(),
                    "{} expected an error",
                    text(row, "id")
                );
                let expected: Vec<TraceReplayCommitShape> = parse_window(array(row, "window"));
                assert_eq!(
                    window,
                    expected,
                    "{}",
                    text(row, "id")
                );
            }
            Err(error) => {
                assert_error_matches(&error, field(row, "error"));
            }
        }
        assert_next_after(&mut random, row);
    }
}

#[test]
fn skips_empty_oversized_and_gitlink_commits() {
    let root: Value = fixture();
    let trace_replay: &Value = field(&root, "traceReplay");
    let traces: &Value = field(trace_replay, "traces");
    let trace: TraceReplayTrace = parse_trace(field(traces, "unit"));
    let plan_windows: &Value = field(trace_replay, "planWindows");
    let window: Vec<TraceReplayCommitShape> = parse_window(array(plan_windows, "unitWindow"));
    let mut random: SeededRandom = SeededRandom::new(1);
    let selected: Vec<TraceReplayCommitShape> = select_trace_window(
        &trace,
        &mut random,
        3.0,
        2.0,
    )
    .expect("the unit window selection is accepted");
    assert_eq!(
        selected, window,
        "the eligible window keeps its three commits"
    );
    let mut narrow_random: SeededRandom = SeededRandom::new(1);
    let narrow: Vec<TraceReplayCommitShape> = select_trace_window(
        &trace,
        &mut narrow_random,
        3.0,
        1.0,
    )
    .expect("the narrow selection is accepted");
    let last_commit: Vec<TraceReplayCommitShape> = match window.last() {
        Some(commit) => vec![commit.clone()],
        None => panic!("the unit window has a last commit"),
    };
    assert_eq!(
        narrow, last_commit,
        "only the single-change delete commit qualifies under the cap"
    );
}
