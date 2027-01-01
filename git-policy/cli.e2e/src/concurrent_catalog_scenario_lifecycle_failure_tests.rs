//! What:
//!  Failure,
//!  timeout and work-root controls for the scenario lifecycle runner.
//! Why:
//!  Every failure path must kill active groups,
//!  stop its service and preserve ledger attempt summaries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('runScenario failure paths')
//! ```

use super::super::run_scenario_with_bounds;
use super::fake_runtime::FakeRuntime;
use super::fixtures::{
    SteppingClock,
    attempt_record,
    block_on,
    definition_named,
    empty_observation,
    empty_trace,
    real_catalog,
    scratch_work_root,
};
use crate::concurrent_catalog_scenario_types::ScenarioDefinition;
use crate::concurrent_report_ledger::workload_digest;
use crate::concurrent_report_model::ScenarioStatus;
use std::path::PathBuf;
use std::time::Duration;

/// What:
///  Check each runtime failure branch returns an error result and stops its service.
/// Why:
///  Every failure path must report its detail without attempt notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// catch (error) { killActiveGroups(); return { status: 'error', detail }; }
/// ```
#[test]
fn runtime_failures_return_error_results_without_notes() {
    let cases: [(&str, usize, bool); 7] = [
        ("repository_options", 1, false),
        ("start_service", 1, false),
        ("create_repository", 1, true),
        ("workload", 1, true),
        ("ensure_service_running", 1, true),
        ("observe_run", 1, true),
        ("stop_service", 1, true),
    ];
    let work_root = scratch_work_root();
    let catalog: Vec<ScenarioDefinition> = real_catalog();
    for (name, expected_kills, service_stopped) in cases {
        let runtime = FakeRuntime::new(empty_observation());
        let message: String = format!("{name} failed");
        runtime.update(|state| match name {
            "repository_options" => state.repository_options_error = Some(message.clone()),
            "start_service" => state.start_error = Some(message.clone()),
            "create_repository" => state.repository_error = Some(message.clone()),
            "workload" => {
                state.workload_attempts = vec![attempt_record("w", 1.0, false, "oops")];
                state.workload_error = Some(message.clone());
            }
            "ensure_service_running" => state.ensure_error = Some(message.clone()),
            "observe_run" => state.observe_error = Some(message.clone()),
            "stop_service" => state.stop_error = Some(message.clone()),
            _ => panic!("configured failure name is known"),
        });
        let definition: &ScenarioDefinition = definition_named(&catalog, "baseline-amend");
        let result = block_on(run_scenario_with_bounds(
            &runtime,
            definition,
            "2.56.1",
            0.0,
            work_root.path(),
            &empty_trace(),
            Duration::from_millis(180_000),
            &SteppingClock::new(&[10.0, 40.0]),
        ));
        assert_eq!(result.status, ScenarioStatus::Error, "{name}");
        assert_eq!(result.detail.as_deref(), Some(message.as_str()), "{name}");
        assert_eq!(result.duration_ms, 30.0, "{name}");
        assert!(result.violations.is_empty(), "{name}");
        runtime.update(|state| {
            assert_eq!(state.kill_calls, expected_kills, "{name}");
            assert_eq!(state.stopped, service_stopped, "{name}");
            if service_stopped && name != "stop_service" {
                let count: usize = state.calls.len();
                assert_eq!(state.calls[count - 2], "kill_active_groups", "{name}");
                assert_eq!(state.calls[count - 1], "stop_service", "{name}");
            }
        });
        if name == "workload" {
            assert_eq!(result.attempts.len(), 1);
            assert_eq!(result.attempts[0].label, "w");
            assert!(result.attempts[0].note.is_none());
            assert_eq!(
                result.workload,
                Some(workload_digest(&[attempt_record("w", 1.0, false, "oops")]))
            );
        }
    }
}

/// What:
///  Check a pending workload times out,
///  kills twice and reports the timeout sentence.
/// Why:
///  The runner bounds each scenario and cleans up after an overrun.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`scenario exceeded 25 ms; killed its process groups`);
/// ```
#[test]
fn overrunning_workload_times_out_with_two_kills() {
    let runtime = FakeRuntime::new(empty_observation());
    runtime.update(|state| {
        state.workload_pending = true;
    });
    let work_root = scratch_work_root();
    let catalog: Vec<ScenarioDefinition> = real_catalog();
    let result = block_on(run_scenario_with_bounds(
        &runtime,
        definition_named(&catalog, "baseline-amend"),
        "2.56.1",
        0.0,
        work_root.path(),
        &empty_trace(),
        Duration::from_millis(25),
        &SteppingClock::new(&[10.0, 35.0]),
    ));
    assert_eq!(result.status, ScenarioStatus::Error);
    assert_eq!(
        result.detail.as_deref(),
        Some("scenario exceeded 25 ms; killed its process groups")
    );
    assert_eq!(result.duration_ms, 25.0);
    assert!(result.attempts.is_empty());
    assert!(result.workload.is_some());
    runtime.update(|state| {
        assert_eq!(state.kill_calls, 2);
        assert!(state.stopped);
        let count: usize = state.calls.len();
        assert_eq!(state.calls[count - 3], "kill_active_groups");
        assert_eq!(state.calls[count - 2], "kill_active_groups");
        assert_eq!(state.calls[count - 1], "stop_service");
    });
}

/// What:
///  Check a root creation failure returns an error result before any runtime call.
/// Why:
///  A bad work root never starts a service or workload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(root, { recursive: true });
/// ```
#[test]
fn work_root_directory_failure_returns_error_result() {
    let parent = scratch_work_root();
    let blocked: PathBuf = parent.path().join("not-a-directory");
    std::fs::write(&blocked, "file").expect("the blocking file is written");
    let runtime = FakeRuntime::new(empty_observation());
    let catalog: Vec<ScenarioDefinition> = real_catalog();
    let result = block_on(run_scenario_with_bounds(
        &runtime,
        definition_named(&catalog, "baseline-amend"),
        "2.56.1",
        0.0,
        blocked.as_path(),
        &empty_trace(),
        Duration::from_millis(180_000),
        &SteppingClock::new(&[5.0, 6.0]),
    ));
    assert_eq!(result.status, ScenarioStatus::Error);
    assert!(
        result
            .detail
            .as_deref()
            .expect("error detail exists")
            .contains("create scenario root")
    );
    runtime.update(|state| {
        assert_eq!(state.calls, vec![String::from("kill_active_groups")]);
        assert!(state.started_root.is_none());
    });
}
