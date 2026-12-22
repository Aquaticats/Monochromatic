//! Captured-fixture controls for trace operation planning.

use super::*;
use crate::trace_replay_fixture_reading::{
    array,
    field,
    fixture,
    text,
};
use crate::trace_replay_fixture_records::{
    parse_plan,
    parse_window,
};
use serde_json::Value;

#[test]
fn plan_trace_operations_matches_every_captured_window() {
    let root: Value = fixture();
    let trace_replay: &Value = field(&root, "traceReplay");
    let plan_windows: &Value = field(trace_replay, "planWindows");
    for row in array(trace_replay, "planTraceOperations") {
        let window: Vec<crate::trace_replay_committed_shapes::TraceReplayCommitShape> =
            parse_window(array(row, "window"));
        let expected: TraceReplayPlan = parse_plan(field(row, "plan"));
        let actual: TraceReplayPlan = plan_trace_operations(&window);
        assert_eq!(
            actual,
            expected,
            "{}",
            text(row, "id")
        );
        assert_eq!(
            window,
            parse_window(array(
                plan_windows,
                text(row, "id")
            )),
            "{} input mirrors its named window",
            text(row, "id")
        );
    }
}

#[test]
fn seeds_only_paths_that_must_pre_exist_and_stages_added_and_renamed_paths() {
    let root: Value = fixture();
    let trace_replay: &Value = field(&root, "traceReplay");
    let plan_windows: &Value = field(trace_replay, "planWindows");
    let window: Vec<crate::trace_replay_committed_shapes::TraceReplayCommitShape> =
        parse_window(array(plan_windows, "unitWindow"));
    let plan: TraceReplayPlan = plan_trace_operations(&window);
    assert_eq!(
        plan.seeds,
        vec![
            TraceReplaySeed {
                path: String::from("trace/p1"),
                binary: true,
                size: 64.0,
            },
            TraceReplaySeed {
                path: String::from("trace/p2"),
                binary: false,
                size: 100.0,
            },
        ]
    );
    let summaries: Vec<(String, Vec<String>, Vec<String>)> = plan
        .operations
        .iter()
        .map(|operation| {
            return (
                operation.label.clone(),
                operation.adds.clone(),
                operation.selected.clone(),
            );
        })
        .collect();
    assert_eq!(
        summaries,
        vec![
            (
                String::from("t0"),
                vec![String::from("trace/p0")],
                vec![String::from("trace/p0"), String::from("trace/p1")],
            ),
            (
                String::from("t1"),
                vec![String::from("trace/p3")],
                vec![
                    String::from("trace/p0"),
                    String::from("trace/p2"),
                    String::from("trace/p3"),
                ],
            ),
            (
                String::from("t2"),
                Vec::new(),
                vec![String::from("trace/p1")],
            ),
        ]
    );
}
