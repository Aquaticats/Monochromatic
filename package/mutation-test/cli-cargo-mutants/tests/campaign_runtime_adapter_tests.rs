//! What:
//!  Direct controls for the campaign runtime's real program adapter and stop failure branch.
//! Why:
//!  The reference corpus uses inert captured Podman results,
//!  while these controls start the existing native inert helper process and exercise diagnostics.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = await runCaptured({ program: helper, args, capture: true });
//! ```

use monochromatic_empty_home as _;

use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_environment::{
    CampaignRuntime,
    InstalledToolPathSource,
    ProgramRunner,
    SharedProgramRunner,
    TerminationSignal,
    TerminationSignals,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_error::CampaignRuntimeError;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_signals::start_attached_with;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::CommandCall;
use std::path::PathBuf;
/// Import shared references for the scripted cancellation adapters.
use std::sync::{
    Arc,
    Mutex,
};
use tokio::sync::Notify;

/// Import the scripted runner,
/// signal source and diagnostics recorder.
#[path = "campaign_runtime_support/campaign_runtime_scripted_adapters.rs"]
mod campaign_runtime_scripted_adapters;

/// What:
///  `native_helper_path` returns the inert native helper Cargo built for this package.
/// Why:
///  The real adapter test starts a native process instead of a shell or Node script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.execPath
/// ```
fn native_helper_path() -> String {
    // What: Read the helper path Cargo recorded for this integration test.
    // Why:  It names the bounded_tool_fixture binary of the same package.
    return PathBuf::from(env!("CARGO_BIN_EXE_bounded_tool_fixture"))
        .to_string_lossy()
        .into_owned();
}

/// What:
///  `run_helper` runs one helper mode through the production shared program runner.
/// Why:
///  It observes captured stdout,
///  stderr,
///  exit status and signal text through the real adapter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCaptured({ program: helper, args, capture: true })
/// ```
async fn run_helper(
    arguments: Vec<String>
) -> Result<
    monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::CapturedResult,
    monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::MutationUnitsError,
> {
    // What: Build one captured command call for the helper.
    // Why:  Arguments pass one by one without a shell.
    let call = CommandCall {
        program: native_helper_path(),
        args: arguments,
        capture: true,
        environment: None,
    };
    // What: Await the call through the production program adapter.
    // Why:  The shared supervisor owns the child and its streams.
    return SharedProgramRunner.run(call).await;
}

/// What:
///  The production adapter returns captured stdout,
///  stderr,
///  exit status and signal text from real inert child processes.
/// Why:
///  The captured runtime corpus uses scripted results,
///  so this control proves the real adapter maps process outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await runCaptured(...)).toEqual(...)
/// ```
#[tokio::test]
async fn shared_program_runner_maps_stdout_stderr_exit_and_signal() {
    // What: Run a helper that writes standard output and exits zero.
    // Why:  The captured stdout and status come from a real child process.
    let stdout_result = run_helper(vec![String::from("stdout"), String::from("hello\n")])
        .await
        .expect("stdout mode returns");
    assert_eq!(stdout_result.status, 0);
    assert_eq!(stdout_result.signal, "");
    assert_eq!(stdout_result.stdout, "hello\n");
    assert_eq!(stdout_result.stderr, "");
    // What: Run a helper that writes both streams and exits seven.
    // Why:  Both captured streams and the nonzero status stay separate.
    let streams_result = run_helper(vec![
        String::from("streams"),
        String::from("out"),
        String::from("err"),
        String::from("7"),
    ])
    .await
    .expect("streams mode returns");
    assert_eq!(streams_result.status, 7);
    assert_eq!(streams_result.signal, "");
    assert_eq!(streams_result.stdout, "out");
    assert_eq!(streams_result.stderr, "err");
    // What: Run a helper that sends itself `SIGTERM`.
    // Why:  A signal exit reports Node status one and the signal name.
    let signal_result = run_helper(vec![String::from("signal"), String::from("SIGTERM")])
        .await
        .expect("signal mode returns");
    assert_eq!(signal_result.status, 1);
    assert_eq!(signal_result.signal, "SIGTERM");
    assert_eq!(signal_result.stdout, "");
    assert_eq!(signal_result.stderr, "");
    // What: Run a missing program through the same adapter.
    // Why:  A refused start reaches the caller as an unexpected error.
    let missing_call = CommandCall {
        program: String::from("/campaign-runtime-missing-program"),
        args: Vec::new(),
        capture: true,
        environment: None,
    };
    let missing_result = SharedProgramRunner.run(missing_call).await;
    let missing_error = missing_result.expect_err("missing program refuses");
    assert_eq!(missing_error.name(), "Error");
    assert!(
        missing_error.message().contains("starting"),
        "start failure names the program"
    );
}

/// What:
///  A stop call that cannot start is reported while the attached start still ends.
/// Why:
///  The caught stop failure diagnostic line is a branch outside the captured corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(`Stopping the container after ${signal} failed: ${String(error)}`);
/// ```
#[tokio::test]
async fn stop_start_failure_is_logged_with_the_javascript_error_spelling() {
    // What: Build the scripted runner with a stop spawn failure.
    // Why:  The attached start waits until the stop call arrives.
    let start_called: Arc<Notify> = Arc::new(Notify::new());
    let start_release: Arc<Notify> = Arc::new(Notify::new());
    let runner: Arc<campaign_runtime_scripted_adapters::CancellationRunner> =
        Arc::new(campaign_runtime_scripted_adapters::CancellationRunner {
            calls: Mutex::new(Vec::new()),
            start_called: Arc::clone(&start_called),
            start_release: Arc::clone(&start_release),
            stop_status: 0,
            stop_spawn_failure: Some(String::from("starting podman: scripted stop failure")),
            start_spawn_failure: None,
        });
    let signals = campaign_runtime_scripted_adapters::ScriptedTerminationSignals {
        start_called: Arc::clone(&start_called),
        signal: TerminationSignal::Term,
    };
    let diagnostics: Arc<campaign_runtime_scripted_adapters::RecordingDiagnostics> =
        Arc::new(campaign_runtime_scripted_adapters::RecordingDiagnostics::default());
    let runtime = CampaignRuntime::new(
        runner.clone(),
        Arc::new(signals),
        InstalledToolPathSource::Process,
        diagnostics.clone(),
    );
    // What: Run the attached start and observe the stop failure notice.
    // Why:  The start still ends after the scripted release.
    let result = start_attached_with("container-fixture", &runtime)
        .await
        .expect("attached start returns");
    assert_eq!(result.status, 137);
    assert_eq!(
        diagnostics.contents(),
        "Received SIGTERM: stopping container container-fixture; the next run of this campaign resumes it.\nStopping the container after SIGTERM failed: Error: starting podman: scripted stop failure\n"
    );
    // What: Check the recorded start then stop calls.
    // Why:  The stop call runs only after the start was issued.
    let calls = runner.calls.lock().expect("calls lock").clone();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0][0], "start");
    assert_eq!(calls[1][0], "stop");
}

/// What:
///  The silent signal adapter keeps waiting and yields no termination signal.
/// Why:
///  Non-cancellation starts need a listener that never fires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.once = () => {};
/// ```
#[tokio::test]
async fn silent_signal_listener_stays_pending() {
    // What: Install the silent listener.
    // Why:  The start path uses it when no signal is expected.
    let signals = campaign_runtime_scripted_adapters::SilentTerminationSignals;
    let mut listener = signals.listen().expect("silent listener installs");
    // What: Bound a poll of the listener.
    // Why:  A pending future must never resolve with a signal.
    let outcome = tokio::time::timeout(std::time::Duration::from_millis(10), listener.next()).await;
    assert!(outcome.is_err(), "silent listener stays pending");
}

/// What:
///  The runtime failure type keeps the Node ENOENT name and code for absent files.
/// Why:
///  Missing installed tools are reported as operating-system failures,
///  not tooling refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// catch (error) { expect(error.code).toBe('ENOENT'); }
/// ```
#[test]
fn operating_system_failure_keeps_node_name_and_code() {
    // What: Convert a missing-file error into the runtime failure wrapper.
    // Why:
    //  The wrapper must keep name Error and code ENOENT.
    let io_error = std::fs::read("/campaign-runtime-missing-file").expect_err("path is absent");
    let error: CampaignRuntimeError = io_error.into();
    assert_eq!(error.name(), "Error");
    assert_eq!(error.code(), Some("ENOENT"));
    assert!(!error.message().is_empty());
}
