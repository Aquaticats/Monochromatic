//! What:
//!  Replays the installed tool path and direct attached start runtime cases.
//! Why:
//!  These operations record one returned value or error without a full campaign run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await replayDirect(case)
//! ```

use super::campaign_runtime_fake_podman::{
    FakePodmanRunner,
    FakePodmanState,
};
use super::campaign_runtime_scripted_adapters::{
    RecordingDiagnostics,
    SilentTerminationSignals,
};
use super::campaign_runtime_value_helpers::{
    assert_value,
    environment_of,
    object,
    text,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_container::installed_tool_path_from;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_environment::{
    CampaignRuntime,
    InstalledToolPathSource,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_signals::start_attached_with;
use serde_json::Value;
/// Import filesystem creation for the disposable root.
use std::fs;
/// Import path types for the disposable root.
use std::path::Path;
/// Import shared references for fake Podman and diagnostics.
use std::sync::{
    Arc,
    Mutex,
};

/// What:
///  `replay_direct_case` replays one installed path or direct attached start case.
/// Why:
///  The installed path environment and direct start calls have their own captured shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// installedToolPath() or await startAttached(containerId)
/// ```
pub async fn replay_direct_case(case: &Value) {
    // What: Read the operation and expected value.
    // Why:
    //  Each operation compares one returned value or list of calls.
    let id: &str = text(case, "id");
    let operation: &str = text(case, "operation");
    let input: &Value = &case["input"];
    let expected: &Value = &case["expected"];
    if operation == "installedToolPath" {
        // What: Read the explicit environment values.
        // Why:  The path helper needs no process state.
        let environment: &Value = &input["environment"];
        let cargo_home: Option<&str> = environment.get("CARGO_HOME").and_then(Value::as_str);
        let home: &str = text(environment, "HOME");
        let resolved: String = installed_tool_path_from(cargo_home, home);
        assert_eq!(
            Value::String(resolved),
            expected["value"],
            "installed path differs in {id}"
        );
        return;
    }
    // What: Create a disposable root for the direct start fixture.
    // Why:  Fake Podman owns one state and the case forbids shared state.
    let base: &Path = Path::new(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(base).expect("target temporary directory exists");
    let root_dir = tempfile::Builder::new()
        .prefix("campaign-runtime-direct-")
        .tempdir_in(base)
        .expect("direct root created");
    let root: &Path = root_dir.path();
    let environment = environment_of(&input["environment"]);
    let state: Arc<Mutex<FakePodmanState>> = Arc::new(Mutex::new(FakePodmanState::default()));
    let runner = FakePodmanRunner {
        state: Arc::clone(&state),
        environment,
    };
    let runtime = CampaignRuntime::new(
        Arc::new(runner),
        Arc::new(SilentTerminationSignals),
        InstalledToolPathSource::Process,
        Arc::new(RecordingDiagnostics::default()),
    );
    let container_id: &str = text(input, "containerId");
    let result = start_attached_with(container_id, &runtime)
        .await
        .expect("direct start returns");
    // What: Build the returned captured result object.
    // Why:
    //  The four fields compare exactly with the captured result.
    let value = object(vec![
        ("status", Value::from(result.status)),
        ("signal", Value::String(result.signal)),
        ("stdout", Value::String(result.stdout)),
        ("stderr", Value::String(result.stderr)),
    ]);
    let locked = state.lock().expect("fake state lock");
    let calls: Vec<Value> = locked
        .calls
        .iter()
        .map(|arguments| {
            return Value::Array(
                arguments
                    .iter()
                    .map(|argument| return Value::String(argument.clone()))
                    .collect(),
            );
        })
        .collect();
    let actual = object(vec![
        ("ok", Value::Bool(true)),
        ("value", value),
        ("calls", Value::Array(calls)),
    ]);
    assert_value(id, &actual, expected, root);
}
