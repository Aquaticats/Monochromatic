//! What:
//!  Workload controls for the foreign holder and gc-prune scenarios.
//! Why:
//!  The interference scenarios must launch their real helper arguments,
//!  stall and resume the service,
//!  and match their captured live report exits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // controls for LOCK_GC_SCENARIOS
//! ```

/// Import the shared assertion helpers.
/// What:
///     The support module builds the trace and workload random and compares live exits.
/// Why:
///     Lock and gc controls share these deterministic inputs and report assertions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertMatchesLiveReports(scenario, attempts);
/// ```
use crate::workload_client_death_test_support::workload_client_death_check_support::{
    assert_all_hold,
    assert_matches_live_reports,
    empty_trace,
    expectation_names,
    snapshot_attempts,
    workload_random,
};
/// Import the recording stand-ins.
/// What:
///     `FakeProcess`,
/// `TestLauncher`,
/// `TestService` and `TestScenarioRoot` form the sterile fixture.
/// Why:
///     The workload runs real helpers without a wrapper or live service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const process = new FakeProcess(behavior);
/// ```
use crate::workload_client_death_test_support::workload_client_death_test_launcher::{
    TestLauncher,
    TestService,
};
use crate::workload_client_death_test_support::workload_client_death_test_process::{
    FakeBehavior,
    FakeProcess,
};
use crate::workload_client_death_test_support::workload_client_death_test_repository::{
    TestScenarioRoot,
    marker_file,
};
/// Import scenario queue,
/// context and ledger types.
/// What:
///     `QueueConnection`,
/// `ScenarioContext` and `create_ledger` build the workload context.
/// Why:
///     The public entry receives these typed values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledger = createLedger();
/// ```
use git_policy_cli_e2e::concurrent_catalog_scenario_queue::QueueConnection;
use git_policy_cli_e2e::concurrent_catalog_scenario_types::ScenarioContext;
use git_policy_cli_e2e::concurrent_report_ledger::create_ledger;
/// Import the public workload entry.
/// What:
///     `run` dispatches a scenario by its exact assigned name.
/// Why:
///     Controls exercise the same entry the runtime will call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await definition.run(context);
/// ```
use git_policy_cli_e2e::workload_client_death::run;
/// Import filesystem writes for the foreign editor marker.
/// What:
///     `fs::write` creates the marker file the real editor program would create.
/// Why:
///     The barrier wait then returns marker immediately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(marker, '');
/// ```
use std::fs;

/// What:
///  Run both lock-gc workloads and compare their exits with the live reports.
/// Why:
///  Foreign holder success,
///  queued ordering and pruned outcomes must match the captured suite runs.
#[tokio::test(flavor = "multi_thread")]
async fn lock_gc_workloads_match_live_report_exits() {
    let foreign_root = TestScenarioRoot::start("wd-for-").await;
    let marker = marker_file(&foreign_root.repository, "E2E-TOKEN-foreign", "editor");
    fs::write(marker.as_path(), "").expect("the foreign editor marker is written");
    let foreign_process = FakeProcess::new(FakeBehavior {
        head_output: String::from("head-before\n"),
        ..FakeBehavior::default()
    });
    let foreign_service = TestService::new(None, None);
    let foreign_launcher = TestLauncher {
        process: &foreign_process,
        connection: QueueConnection::Connected,
    };
    let mut foreign_ledger = create_ledger();
    let mut foreign_random = workload_random("foreign-index-lock-holder", 0);
    let foreign_trace = empty_trace();
    let foreign_context = ScenarioContext {
        repository: &foreign_root.repository,
        ledger: &mut foreign_ledger,
        random: &mut foreign_random,
        trace: &foreign_trace,
        git_version: "2.56.1",
    };
    let foreign_expectations = run(
        "foreign-index-lock-holder",
        foreign_context,
        &foreign_process,
        &foreign_service,
        &foreign_launcher,
        40.0,
    )
    .await
    .expect("the foreign holder workload runs");
    assert_all_hold(foreign_expectations.as_slice());
    assert_eq!(
        expectation_names(foreign_expectations.as_slice()),
        vec![
            String::from("foreign-holder-started"),
            String::from("all-commits-succeed"),
        ]
    );
    let foreign_attempts = snapshot_attempts(&foreign_ledger);
    assert_eq!(foreign_attempts.len(), 4);
    assert_matches_live_reports("foreign-index-lock-holder", foreign_attempts.as_slice());
    let specs = foreign_process.started_specs();
    let foreign_spec = specs
        .iter()
        .find(|spec| return spec.env.get("E2E_TOKEN").map(String::as_str) == Some("E2E-TOKEN-foreign"))
        .expect("the foreign commit started");
    assert_eq!(foreign_spec.command, foreign_root.repository.real_git);
    assert_eq!(
        foreign_spec.args,
        vec![
            "-c",
            "core.lockfilePid=true",
            "commit",
            "--quiet",
            "--all",
        ]
    );
    assert_eq!(
        foreign_spec.env.get("GIT_EDITOR").map(String::as_str),
        Some(
            foreign_root
                .repository
                .editor_program
                .to_string_lossy()
                .as_ref()
        )
    );
    assert!(foreign_service.events().is_empty());
    assert!(
        marker
            .with_file_name("E2E-TOKEN-foreign.editor.release")
            .exists()
    );
    foreign_root.dispose().await;

    let gc_root = TestScenarioRoot::start("wd-gc-").await;
    let gc_process = FakeProcess::new(FakeBehavior {
        head_output: String::from("head-before\n"),
        pruned_attempts: true,
        ..FakeBehavior::default()
    });
    let gc_service = TestService::new(None, None);
    let gc_launcher = TestLauncher {
        process: &gc_process,
        connection: QueueConnection::Connected,
    };
    let mut gc_ledger = create_ledger();
    let mut gc_random = workload_random("gc-prune-during-commits", 0);
    let gc_trace = empty_trace();
    let gc_context = ScenarioContext {
        repository: &gc_root.repository,
        ledger: &mut gc_ledger,
        random: &mut gc_random,
        trace: &gc_trace,
        git_version: "2.56.1",
    };
    let gc_expectations = run(
        "gc-prune-during-commits",
        gc_context,
        &gc_process,
        &gc_service,
        &gc_launcher,
        40.0,
    )
    .await
    .expect("the gc prune workload runs");
    assert_all_hold(gc_expectations.as_slice());
    assert_eq!(
        expectation_names(gc_expectations.as_slice()),
        vec![
            String::from("agents-queued-in-order"),
            String::from("landed-or-reported-pruned"),
        ]
    );
    let gc_attempts = snapshot_attempts(&gc_ledger);
    assert_eq!(gc_attempts.len(), 4);
    assert_matches_live_reports("gc-prune-during-commits", gc_attempts.as_slice());
    let gc_specs = gc_process.started_specs();
    assert!(
        gc_specs
            .iter()
            .any(|spec| return spec.args == vec!["gc", "--quiet", "--prune=now"])
    );
    assert_eq!(
        gc_service.events(),
        vec![String::from("stall"), String::from("resume")]
    );
    gc_root.dispose().await;
}
