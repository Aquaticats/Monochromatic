//! What:
//!  A disposable probe that calls the public test-container workflow with one
//!  caller-supplied environment and check bound.
//! Why:
//!  Direct library calls need an environment different from the probe's own
//!  process environment so a leak is observable,
//!  and a short deadline so a cancelled descendant control finishes in seconds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runTestContainerWorkflow } from '@monochromatic-dev/git-policy-cli/ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import ordered maps for the supplied environment.
use std::collections::BTreeMap;
/// Import `Write` for flushing the probe's own lines.
use std::io::Write;
/// Import path types for the disposable roots.
use std::path::{
    Path,
    PathBuf,
};
/// Import exit statuses.
use std::process::ExitCode;

/// Import the check options record.
use git_policy_cli_container_tests::gate_checks_pair::GateChecksOptions;
/// Import the workflow callable body and input record.
use git_policy_cli_container_tests::test_container_workflow::{
    TestContainerWorkflowInput,
    run_test_container_workflow,
};

/// Read one JSON string array as owned arguments.
fn string_list(value: Option<&serde_json::Value>) -> Vec<String> {
    let Some(serde_json::Value::Array(items)) = value else {
        return Vec::new();
    };
    let mut words: Vec<String> = Vec::new();
    for item in items {
        if let Some(word) = item.as_str() {
            words.push(word.to_string());
        }
    }
    return words;
}

/// Read one JSON object as an owned environment map.
fn environment_of(value: Option<&serde_json::Value>) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    let Some(serde_json::Value::Object(members)) = value else {
        return environment;
    };
    for (name, item) in members {
        if let Some(text) = item.as_str() {
            environment.insert(name.clone(), text.to_string());
        }
    }
    return environment;
}

/// Run one library workflow call from the probe configuration in the root's state folder.
fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let root: PathBuf = PathBuf::from(arguments.first().cloned().unwrap_or_default());
    let configuration_path: PathBuf = root.join("state/library-probe.json");
    let configuration_text: String =
        std::fs::read_to_string(configuration_path).unwrap_or_default();
    let configuration: serde_json::Value =
        serde_json::from_str(configuration_text.as_str()).unwrap_or(serde_json::Value::Null);
    let workflow_arguments: Vec<String> = string_list(configuration.get("arguments"));
    let environment: BTreeMap<String, String> = environment_of(configuration.get("environment"));
    let working_directory: PathBuf = root.join("package/git-policy/cli");
    let subject_directory: PathBuf = working_directory.clone();
    let package_root: PathBuf = root.join("package");
    let repository_root: PathBuf = root.clone();
    let context_parent: PathBuf = subject_directory.join("node_modules/.monochromatic");
    let check_options = GateChecksOptions {
        deadline_milliseconds: configuration
            .get("deadlineMilliseconds")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(3_600_000),
        stop_grace_milliseconds: configuration
            .get("stopGraceMilliseconds")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(180_000),
    };
    let input = TestContainerWorkflowInput {
        arguments: workflow_arguments.as_slice(),
        environment: &environment,
        working_directory: working_directory.as_path(),
        subject_directory: subject_directory.as_path(),
        package_root: package_root.as_path(),
        repository_root: repository_root.as_path(),
        context_parent: context_parent.as_path(),
        cargo_program: Path::new("cargo"),
        podman_program: "podman",
        check_options,
    };
    let mut print = |line: &str| {
        let _written: std::io::Result<()> = writeln!(std::io::stdout(), "{line}");
        let _flushed: std::io::Result<()> = std::io::stdout().flush();
    };
    let mut print_error = |line: &str| {
        let _written: std::io::Result<()> = writeln!(std::io::stderr(), "{line}");
        let _flushed: std::io::Result<()> = std::io::stderr().flush();
    };
    return match run_test_container_workflow(&input, &mut print, &mut print_error) {
        Ok(_outcome) => ExitCode::SUCCESS,
        Err(error) => {
            let _written: std::io::Result<()> =
                writeln!(std::io::stderr(), "{}: {}", error.name(), error.message());
            let _flushed: std::io::Result<()> = std::io::stderr().flush();
            ExitCode::from(1)
        }
    };
}
