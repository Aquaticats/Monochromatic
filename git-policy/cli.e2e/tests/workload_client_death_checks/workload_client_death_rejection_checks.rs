//! What:
//!  Rejection controls for the client death workload boundaries.
//! Why:
//!  Unknown names and failed process,
//!  service or real-Git steps must never report stub success or lose completion facts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rejection controls for the workload paths
//! ```

/// Import the shared support helpers.
/// What:
///     The support module builds the trace and workload random and reads attempts.
/// Why:
///     Rejection controls share these deterministic inputs and ledger assertions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trace = emptyTrace();
/// ```
use crate::workload_client_death_test_support::workload_client_death_check_support::{
    empty_trace,
    workload_random,
};
/// Import the recording stand-ins.
/// What:
///     `FakeProcess`,
/// `TestLauncher`,
/// `TestService` and `TestScenarioRoot` form the sterile fixture.
/// Why:
///     Each boundary can refuse its named operation without touching a real process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = new TestService(stallFailure, resumeFailure);
/// ```
use crate::workload_client_death_test_support::workload_client_death_test_launcher::{
    TestLauncher,
    TestService,
};
use crate::workload_client_death_test_support::workload_client_death_test_process::{
    FakeBehavior,
    FakeLogFailure,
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
/// `ScenarioContext` and `create_ledger` build each workload context.
/// Why:
///     Every rejection call uses the public entry signature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await definition.run(context);
/// ```
use git_policy_cli_e2e::concurrent_catalog_scenario_queue::QueueConnection;
use git_policy_cli_e2e::concurrent_catalog_scenario_types::ScenarioContext;
use git_policy_cli_e2e::concurrent_report_ledger::create_ledger;
/// Import the public workload entry.
/// What:
///     `run` dispatches a scenario or rejects an unknown name.
/// Why:
///     The controls exercise that public boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await run(name, context, process, service, launcher, 40);
/// ```
use git_policy_cli_e2e::workload_client_death::run;
/// Import filesystem writes for the editor marker.
/// What:
///     `fs::write` creates the marker file the real editor program would create.
/// Why:
///     The late log failure test needs the victim to pass its barrier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(marker, '');
/// ```
use std::fs;

/// What:
///  Reject unknown names and propagate failures from every injected boundary.
/// Why:
///  The workload must never report success when a scenario is unknown or a process,
///  service or read step fails.
#[tokio::test(flavor = "multi_thread")]
async fn workload_rejections_propagate_without_stub_success() {
    let root = TestScenarioRoot::start("wd-rej-").await;
    let process = FakeProcess::new(FakeBehavior::default());
    let service = TestService::new(None, None);
    let launcher = TestLauncher {
        process: &process,
        connection: QueueConnection::Connected,
    };
    let mut ledger = create_ledger();
    let mut random = workload_random("unknown", 0);
    let trace = empty_trace();
    let context = ScenarioContext {
        repository: &root.repository,
        ledger: &mut ledger,
        random: &mut random,
        trace: &trace,
        git_version: "2.56.1",
    };
    let error = run(
        "baseline-explicit-commit",
        context,
        &process,
        &service,
        &launcher,
        40.0,
    )
    .await
    .expect_err("an unknown scenario name is rejected");
    assert!(error.contains("baseline-explicit-commit"), "{error}");
    assert!(ledger.snapshot().attempts.is_empty());
    assert!(process.started_specs().is_empty());

    let refused_process = FakeProcess::new(FakeBehavior {
        start_failure: Some(String::from("start refused by control")),
        ..FakeBehavior::default()
    });
    let refused_launcher = TestLauncher {
        process: &refused_process,
        connection: QueueConnection::Connected,
    };
    let mut refused_ledger = create_ledger();
    let mut refused_random = workload_random("sigkill-editor-open", 0);
    let refused_context = ScenarioContext {
        repository: &root.repository,
        ledger: &mut refused_ledger,
        random: &mut refused_random,
        trace: &trace,
        git_version: "2.56.1",
    };
    let start_error = run(
        "sigkill-editor-open",
        refused_context,
        &refused_process,
        &service,
        &refused_launcher,
        40.0,
    )
    .await
    .expect_err("a refused start fails the workload");
    assert_eq!(start_error, "start refused by control");
    assert!(refused_ledger.snapshot().attempts.is_empty());

    let failing_stall = TestService::new(Some(String::from("stall refused by control")), None);
    let mut stall_ledger = create_ledger();
    let mut stall_random = workload_random("sigkill-queued", 0);
    let stall_context = ScenarioContext {
        repository: &root.repository,
        ledger: &mut stall_ledger,
        random: &mut stall_random,
        trace: &trace,
        git_version: "2.56.1",
    };
    let stall_error = run(
        "sigkill-queued",
        stall_context,
        &process,
        &failing_stall,
        &launcher,
        40.0,
    )
    .await
    .expect_err("a refused stall fails the workload");
    assert_eq!(stall_error, "stall refused by control");
    assert!(stall_ledger.snapshot().attempts.is_empty());

    let marker = marker_file(&root.repository, "E2E-TOKEN-victim", "editor-open");
    fs::write(marker.as_path(), "").expect("the editor marker is written");
    let failing_log = FakeProcess::new(FakeBehavior {
        head_output: String::from("head-before\n"),
        hold_victim: true,
        log_failure: Some(FakeLogFailure {
            exit_code: 1,
            stdout: String::new(),
            stderr: String::from("fatal: not a git repository\n"),
        }),
        ..FakeBehavior::default()
    });
    let failing_launcher = TestLauncher {
        process: &failing_log,
        connection: QueueConnection::Connected,
    };
    let mut log_ledger = create_ledger();
    let mut log_random = workload_random("sigkill-editor-open", 0);
    let log_context = ScenarioContext {
        repository: &root.repository,
        ledger: &mut log_ledger,
        random: &mut log_random,
        trace: &trace,
        git_version: "2.56.1",
    };
    let log_error = run(
        "sigkill-editor-open",
        log_context,
        &failing_log,
        &service,
        &failing_launcher,
        40.0,
    )
    .await
    .expect_err("a refused real Git log read fails the workload");
    assert!(log_error.contains("exited 1"), "{log_error}");
    assert!(
        log_error.contains("fatal: not a git repository"),
        "{log_error}"
    );
    assert_eq!(log_ledger.snapshot().attempts.len(), 3);
    assert_eq!(log_ledger.snapshot().auxiliaries.len(), 1);

    let resume_failure = TestService::new(None, Some(String::from("resume refused by control")));
    let gc_process = FakeProcess::new(FakeBehavior {
        head_output: String::from("head-before\n"),
        ..FakeBehavior::default()
    });
    let gc_launcher = TestLauncher {
        process: &gc_process,
        connection: QueueConnection::Connected,
    };
    let mut gc_ledger = create_ledger();
    let mut gc_random = workload_random("gc-prune-during-commits", 0);
    let gc_context = ScenarioContext {
        repository: &root.repository,
        ledger: &mut gc_ledger,
        random: &mut gc_random,
        trace: &trace,
        git_version: "2.56.1",
    };
    let resume_error = run(
        "gc-prune-during-commits",
        gc_context,
        &gc_process,
        &resume_failure,
        &gc_launcher,
        40.0,
    )
    .await
    .expect_err("a refused resume fails the workload");
    assert_eq!(resume_error, "resume refused by control");
    assert_eq!(
        resume_failure.events(),
        vec![String::from("stall"), String::from("resume")]
    );
    assert!(gc_ledger.snapshot().attempts.is_empty());
    root.dispose().await;
}
