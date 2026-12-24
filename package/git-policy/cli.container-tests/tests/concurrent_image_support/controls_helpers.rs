//! What:
//!  Shared readers and expected argument builders for direct action controls.
//! Why:
//!  The scripted action tests reuse captured responses,
//!  mirror paths and the expected run command array.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // helpers shared by the direct controls
//! ```

/// The runtime uses the same process ceiling as the other bounded containers.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::DEFAULT_PIDS_LIMIT;

/// Import path types for mirror locations and volume arguments.
use std::path::{
    Path,
    PathBuf,
};

/// Import JSON values for corpus case fields.
use serde_json::Value;

/// Import the test base layer records.
use git_policy_cli_container_tests::gate_checks_test_base_layers::{
    TestBaseCommandOutcome,
    TestBaseLocations,
};

/// Convert one captured stand-in response object into a layer outcome.
pub fn outcome_from(response: &Value) -> TestBaseCommandOutcome {
    let status: Option<i32> = response
        .get("status")
        .and_then(Value::as_i64)
        .map(|value| return value as i32);
    let stdout: String = response
        .get("stdout")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let stderr: String = response
        .get("stderr")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    return TestBaseCommandOutcome {
        status,
        signal: None,
        stdout,
        stderr,
    };
}

/// Collect responses from one role list in the corpus.
pub fn responses_list(
    response_document: &Value,
    role: &str,
) -> Vec<TestBaseCommandOutcome> {
    let mut outcomes: Vec<TestBaseCommandOutcome> = Vec::new();
    if let Some(items) = response_document.get(role).and_then(Value::as_array) {
        for item in items {
            outcomes.push(outcome_from(item));
        }
    }
    return outcomes;
}

/// Build `TestBaseLocations` for one materialized mirror.
pub fn locations_of(root: &Path) -> TestBaseLocations {
    return TestBaseLocations {
        package_directory: root.join("package/git-policy/cli"),
        repository_root: root.to_path_buf(),
    };
}

/// Build the expected argument array of the direct run action control.
pub fn expected_run_arguments(
    root: &Path,
    rust_consumer: bool,
) -> Vec<String> {
    let e2e: PathBuf = root.join("package/git-policy/cli/e2e");
    let caught: PathBuf = root.join("package/caught-value/core");
    let mut arguments: Vec<String> = vec![
        String::from("run"),
        String::from("--memory=1g"),
        String::from("--cpus=2.5"),
    ];
    if rust_consumer {
        arguments.push(format!("--pids-limit={DEFAULT_PIDS_LIMIT}"));
    }
    arguments.extend([
        String::from("--rm"),
        String::from("--network=none"),
        String::from("--env"),
        String::from("E2E_WRAPPER=native"),
        String::from("--env"),
        String::from("E2E_SEED=1"),
        String::from("--env"),
        String::from("E2E_SCENARIOS=concurrent-paths,merge-conflict"),
        String::from("--env"),
        String::from("E2E_GIT_VERSIONS=2.45.0"),
    ]);
    if rust_consumer {
        arguments.push(String::from("--init"));
    } else {
        arguments.extend([
            String::from("--volume"),
            format!("{}:/fixture/e2e:ro,z", e2e.to_string_lossy()),
            String::from("--volume"),
            format!("{}:/fixture/caught-value:ro,z", caught.to_string_lossy()),
        ]);
    }
    arguments.push(String::from(
        "localhost/cli-git-concurrent-e2e-native:custom",
    ));
    if rust_consumer {
        arguments.push(String::from("/opt/native/bin/concurrent-suite-consumer"));
        arguments.push(String::from("--seed"));
        arguments.push(String::from("1"));
    } else {
        arguments.push(String::from("node"));
        arguments.push(String::from("/fixture/e2e/concurrent-e2e-consumer.ts"));
    }
    return arguments;
}
