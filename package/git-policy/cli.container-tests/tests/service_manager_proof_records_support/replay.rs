//! What:
//!  The replay of the committed service-manager proof runs,
//!  machine commands and generated unit files against the Rust port.
//! Why:
//!  The captured JSON is the durable oracle;
//!  every command word,
//!  printed line,
//!  error and generated unit file must match it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const [name, run] of Object.entries(fixtures)) assert.deepEqual(actual, run.expected);
//! ```

use crate::fake_command_runner::FakeCommandRunner;
use crate::records_helpers::{
    DisposableFolder,
    RecordedOutput,
    RecordingPrinter,
    RecordingSleeper,
    expected_full_commands,
    normalize_command,
    normalize_lines,
};
use crate::support::{
    load_fixture,
    string_list,
};
use git_policy_cli_container_tests::service_manager_proof_context::{
    ProofContext,
    ProofContextSetup,
};
use git_policy_cli_container_tests::service_manager_proof_error::ServiceManagerProofError;
use git_policy_cli_container_tests::service_manager_proof_install_proof::run_install_proof;
use git_policy_cli_container_tests::service_manager_proof_machine_types::{
    ContainerIdentity,
    container_name_of,
};
use git_policy_cli_container_tests::service_manager_proof_options::install_proof_options;
use git_policy_cli_container_tests::service_manager_proof_options::reload_proof_options;
use git_policy_cli_container_tests::service_manager_proof_run::run_proof;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;

/// The fixed process id and clock reading used to derive the captured container.
pub const TEST_IDENTITY: ContainerIdentity = ContainerIdentity {
    pid: 6000,
    epoch_seconds: 1_760_000_000,
};

/// Build the injected disk-weight environment matching the capture.
fn disk_weight_environment() -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("CONTAINER_LIMIT_DISK_WEIGHT"),
        String::from("off"),
    );
    return environment;
}

/// Build a context and its recording parts for one scenario.
pub fn test_parts(
    scenario: &str,
    scratch: &Path,
) -> (
    ProofContext,
    RecordedOutput,
    RecordingSleeper,
    Rc<RefCell<Vec<Vec<String>>>>,
) {
    let (runner, calls) = FakeCommandRunner::new(scenario);
    let output: RecordedOutput = RecordedOutput::default();
    let sleeper: RecordingSleeper = RecordingSleeper::default();
    let setup = ProofContextSetup {
        scratch_base: scratch.to_path_buf(),
        identity: TEST_IDENTITY,
        keep_containers: false,
        disk_weight_environment: Some(disk_weight_environment()),
    };
    let context: ProofContext = ProofContext::new(
        Box::new(runner),
        Box::new(RecordingPrinter::new(&output)),
        Box::new(sleeper.clone()),
        setup,
    );
    return (context, output, sleeper, calls);
}

/// Compare one proof result with the captured ok or error record.
fn assert_proof_outcome(
    result: Result<(), ServiceManagerProofError>,
    expected: &Value,
    label: &str,
) {
    let expected_ok: bool = expected["ok"].as_bool().expect("expected ok flag");
    match result {
        Ok(()) => assert!(expected_ok, "{label} expected success"),
        Err(error) => {
            assert!(!expected_ok, "{label} expected failure");
            assert_eq!(
                error.name(),
                expected["error"]["name"].as_str().expect("error name"),
                "{label} error name"
            );
            assert_eq!(
                error.message(),
                expected["error"]["message"]
                    .as_str()
                    .expect("error message"),
                "{label} error message"
            );
        }
    }
}

/// Compare recorded commands and printed lines with one captured run.
pub fn assert_run_records(
    output: &RecordedOutput,
    calls: &Rc<RefCell<Vec<Vec<String>>>>,
    expected: &Value,
    container: &str,
    scratch: &Path,
    label: &str,
) {
    let actual_lines: Vec<String> =
        normalize_lines(output.line_values().as_slice(), container, scratch);
    assert_eq!(
        actual_lines,
        string_list(&expected["lines"]),
        "{label} lines"
    );
    let actual_errors: Vec<String> =
        normalize_lines(output.error_values().as_slice(), container, scratch);
    assert_eq!(
        actual_errors,
        string_list(&expected["errors"]),
        "{label} errors"
    );
    let mut actual_commands: Vec<Vec<String>> = Vec::new();
    for command in calls.borrow().iter() {
        actual_commands.push(normalize_command(command.as_slice(), container, scratch));
    }
    assert_eq!(
        actual_commands,
        expected_full_commands(&expected["commands"]),
        "{label} commands"
    );
}

/// Replay every captured reload proof run.
pub fn replay_service_runs() {
    let fixture: Value = load_fixture("service-proof-runs.json");
    let container: String = container_name_of(TEST_IDENTITY);
    for (name, entry) in fixture.as_object().expect("service run map") {
        let folder: DisposableFolder = DisposableFolder::new("service-run");
        let input: &Value = &entry["input"];
        let expected: &Value = &entry["expected"];
        let argv: Vec<String> = string_list(&input["argv"]);
        let scenario: &str = input["scenario"].as_str().expect("scenario");
        let (mut context, output, _sleeper, calls) = test_parts(scenario, folder.path());
        match reload_proof_options(argv.as_slice()) {
            Err(error) => {
                assert!(!expected["ok"].as_bool().expect("ok flag"));
                assert_eq!(error.name(), "NativeVerificationError", "{name}");
                assert_eq!(
                    error.message(),
                    expected["error"]["message"]
                        .as_str()
                        .expect("usage message"),
                    "{name}"
                );
            }
            Ok(options) => {
                let candidate: String = input["envCandidate"]
                    .as_str()
                    .expect("candidate wrapper")
                    .to_owned();
                let result = run_proof(&mut context, &options, candidate.as_str());
                assert_proof_outcome(result, expected, name);
            }
        }
        assert_run_records(
            &output,
            &calls,
            expected,
            container.as_str(),
            folder.path(),
            name,
        );
        assert!(context.kept().is_empty(), "{name} cleanup");
        assert!(
            !folder
                .path()
                .join(format!("machine-id-{container}"))
                .exists(),
            "{name} identity removed"
        );
    }
}

/// Replay every captured install proof run.
pub fn replay_install_runs() {
    let fixture: Value = load_fixture("install-proof-runs.json");
    let container: String = container_name_of(TEST_IDENTITY);
    for (name, entry) in fixture.as_object().expect("install run map") {
        let folder: DisposableFolder = DisposableFolder::new("install-run");
        let input: &Value = &entry["input"];
        let expected: &Value = &entry["expected"];
        let argv: Vec<String> = string_list(&input["argv"]);
        let scenario: &str = input["scenario"].as_str().expect("scenario");
        let (mut context, output, _sleeper, calls) = test_parts(scenario, folder.path());
        match install_proof_options(argv.as_slice()) {
            Err(error) => {
                assert!(!expected["ok"].as_bool().expect("ok flag"));
                assert_eq!(error.name(), "NativeVerificationError", "{name}");
                assert_eq!(
                    error.message(),
                    expected["error"]["message"]
                        .as_str()
                        .expect("usage message"),
                    "{name}"
                );
            }
            Ok(options) => {
                let candidate: String = match options.candidate_wrapper.as_deref() {
                    Some(value) => value.to_owned(),
                    None => input["envCandidate"]
                        .as_str()
                        .expect("candidate wrapper")
                        .to_owned(),
                };
                let result = run_install_proof(&mut context, &options, candidate.as_str());
                assert_proof_outcome(result, expected, name);
            }
        }
        assert_run_records(
            &output,
            &calls,
            expected,
            container.as_str(),
            folder.path(),
            name,
        );
        assert!(context.kept().is_empty(), "{name} cleanup");
    }
}
