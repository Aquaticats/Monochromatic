//! Captured-fixture controls for trace execution path decisions.

use super::*;
use crate::trace_replay_planning::{
    TraceReplayPlan,
    plan_trace_operations,
};
use crate::trace_replay_fixture_reading::{
    array,
    field,
    fixture,
    flag,
    text,
};
use crate::trace_replay_fixture_records::{
    parse_operation,
    parse_window,
};
use serde_json::Value;

#[test]
fn created_paths_match_every_captured_operation() {
    let root: Value = fixture();
    let execution: &Value = field(&root, "execution");
    for row in array(execution, "createdPaths") {
        let operation: TraceOperation = parse_operation(field(row, "operation"));
        let expected: Vec<String> = path_list(field(row, "created"));
        assert_eq!(
            created_paths(&operation),
            expected,
            "{}",
            text(row, "id")
        );
    }
}

#[test]
fn removed_paths_match_every_captured_operation() {
    let root: Value = fixture();
    let execution: &Value = field(&root, "execution");
    for row in array(execution, "removedPaths") {
        let operation: TraceOperation = parse_operation(field(row, "operation"));
        let expected: Vec<String> = path_list(field(row, "removed"));
        assert_eq!(
            removed_paths(&operation),
            expected,
            "{}",
            text(row, "id")
        );
    }
}

#[test]
fn blocker_of_matches_every_captured_claim_combination() {
    let root: Value = fixture();
    let execution: &Value = field(&root, "execution");
    for row in array(execution, "blockerOf") {
        let claim: TraceReplayPathClaim = TraceReplayPathClaim {
            adds: flag(row, "claimAdds"),
        };
        let removes: bool = flag(row, "removes");
        let expected: TraceReplayBlockerSignal = match text(row, "awaited") {
            "captured" => TraceReplayBlockerSignal::Captured,
            "finished" => TraceReplayBlockerSignal::Finished,
            other => panic!("unknown awaited signal {other}"),
        };
        assert_eq!(
            blocker_of(&claim, removes),
            expected,
            "{}",
            text(row, "id")
        );
    }
}

#[test]
fn a_removal_of_a_path_an_in_flight_operation_creates_waits_for_that_operation_to_land_every_other_overlap_for_its_capture()
{
    let root: Value = fixture();
    let trace_replay: &Value = field(&root, "traceReplay");
    let plan_windows: &Value = field(trace_replay, "planWindows");
    let window: Vec<crate::trace_replay_committed_shapes::TraceReplayCommitShape> =
        parse_window(array(plan_windows, "unitWindowWithDeletes"));
    let plan: TraceReplayPlan = plan_trace_operations(&window);
    let add: &TraceOperation = match plan.operations.first() {
        Some(operation) => operation,
        None => panic!("the plan has an add operation"),
    };
    let rename: &TraceOperation = match plan.operations.get(1) {
        Some(operation) => operation,
        None => panic!("the plan has a rename operation"),
    };
    let remove: &TraceOperation = match plan.operations.get(3) {
        Some(operation) => operation,
        None => panic!("the plan has a removal operation"),
    };
    assert_eq!(
        created_paths(add),
        vec![String::from("trace/p0")]
    );
    assert_eq!(
        removed_paths(rename),
        vec![String::from("trace/p2")]
    );
    assert_eq!(
        removed_paths(remove),
        vec![String::from("trace/p0"), String::from("trace/p3")]
    );
    let creating_claim: TraceReplayPathClaim = TraceReplayPathClaim { adds: true };
    let other_claim: TraceReplayPathClaim = TraceReplayPathClaim { adds: false };
    assert_eq!(
        blocker_of(&creating_claim, true),
        TraceReplayBlockerSignal::Finished
    );
    assert_eq!(
        blocker_of(&creating_claim, false),
        TraceReplayBlockerSignal::Captured
    );
    assert_eq!(
        blocker_of(&other_claim, true),
        TraceReplayBlockerSignal::Captured
    );
}

fn path_list(value: &Value) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    for path in value.as_array().expect("a path array") {
        paths.push(path.as_str().expect("a path string").to_owned());
    }
    return paths;
}
