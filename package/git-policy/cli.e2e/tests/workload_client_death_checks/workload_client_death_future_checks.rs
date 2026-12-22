//! What:
//!  Send-contract control for the public client death workload future.
//! Why:
//!  The coordinator's lifecycle runtime boxes workload futures with a `Send` bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Send contract check for run()
//! ```

/// Import the shared context input helpers.
/// What:
///     The support module builds the trace and workload random.
/// Why:
///     The control constructs one real workload context.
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
///     Building the future needs every typed input without starting a real service client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const process = new FakeProcess({});
/// ```
use crate::workload_client_death_test_support::workload_client_death_test_launcher::{
    TestLauncher,
    TestService,
};
use crate::workload_client_death_test_support::workload_client_death_test_process::{
    FakeBehavior,
    FakeProcess,
};
use crate::workload_client_death_test_support::workload_client_death_test_repository::TestScenarioRoot;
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
///     `run` returns the workload future whose `Send` capability is checked.
/// Why:
///     The coordinator boxes exactly this future.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const future = run(...);
/// ```
use git_policy_cli_e2e::workload_client_death::run;

/// What:
///  Check the public workload future implements `Send`.
/// Why:
///  The coordinator's lifecycle runtime boxes workload futures with a `Send` bound.
#[tokio::test(flavor = "multi_thread")]
async fn workload_future_is_send() {
    fn assert_send<T: Send>(_value: T) {}

    let root = TestScenarioRoot::start("wd-snd-").await;
    let process = FakeProcess::new(FakeBehavior::default());
    let service = TestService::new(None, None);
    let launcher = TestLauncher {
        process: &process,
        connection: QueueConnection::Connected,
    };
    let mut ledger = create_ledger();
    let mut random = workload_random("sigkill-editor-open", 0);
    let trace = empty_trace();
    let context = ScenarioContext {
        repository: &root.repository,
        ledger: &mut ledger,
        random: &mut random,
        trace: &trace,
        git_version: "2.56.1",
    };
    let future = run(
        "sigkill-editor-open",
        context,
        &process,
        &service,
        &launcher,
        40.0,
    );
    assert_send(future);
    root.dispose().await;
}
