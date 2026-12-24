//! What:
//!  Direct controls of the scripted run and base actions through the library API.
//! Why:
//!  They assert exact argument arrays,
//!  consumer selection,
//!  environment forwarding and injected clock rounding without a real container.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run action and base action scripted controls
//! ```

/// Import ordered environment and path types.
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Import JSON values for corpus case fields.
use serde_json::Value;

/// Import the runner modules and scripted test helpers.
use git_policy_cli_container_tests::concurrent_image_actions::run_concurrent_image_from_arguments;
use git_policy_cli_container_tests::concurrent_image_request::{
    ConcurrentImageRequest,
    ConcurrentSuiteConsumer,
};
use git_policy_cli_container_tests::fuzz_command_output::BufferedOutput;
use git_policy_cli_container_tests::gate_checks_test_base_layers::{
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
};

use crate::controls_helpers::{
    expected_run_arguments,
    locations_of,
    responses_list,
};
use crate::fixed_clock::FixedClock;
use crate::fixture_json::{
    case_by_id,
    load_corpus,
    object,
    text,
};
use crate::fixture_tree::{
    create_case_root,
    materialize_mirror,
};
use crate::scripted_layers::ScriptedConcurrentImageLayers;

#[test]
fn concurrent_image_scripted_run_action_selects_either_consumer() {
    assert_eq!(
        ConcurrentSuiteConsumer::default().command_arguments(),
        vec![
            String::from("node"),
            String::from("/fixture/e2e/concurrent-e2e-consumer.ts"),
        ]
    );
    let root_guard = create_case_root("scripted-run");
    let root = root_guard.path();
    materialize_mirror(root);
    let locations = locations_of(root);
    let working_directory: PathBuf = root.join("package/git-policy/cli");
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("CONTAINER_LIMIT_DISK_WEIGHT"),
        String::from("off"),
    );
    environment.insert(
        String::from("GIT_POLICY_NATIVE_IMAGE_TAG"),
        String::from("custom"),
    );
    environment.insert(String::from("usage_seed"), String::from("1"));
    environment.insert(
        String::from("usage_scenario"),
        String::from("concurrent-paths,merge-conflict"),
    );
    environment.insert(String::from("usage_git"), String::from("2.45.0"));
    let layers = ScriptedConcurrentImageLayers::new(
        vec![TestBaseCommandOutcome {
            status: Some(0),
            signal: None,
            stdout: String::new(),
            stderr: String::new(),
        }],
        locations.build_context_base(),
    );
    let clock = FixedClock::new(&[]);
    let request = ConcurrentImageRequest {
        environment: &environment,
        working_directory: working_directory.as_path(),
        locations: &locations,
        consumer: ConcurrentSuiteConsumer::RustEntry {
            program: String::from("/opt/native/bin/concurrent-suite-consumer"),
            arguments: vec![String::from("--seed"), String::from("1")],
        },
        clock: &clock,
    };
    let mut output = BufferedOutput::default();
    let result = run_concurrent_image_from_arguments(
        &[
            String::from("run"),
            String::from("--memory"),
            String::from("1g"),
            String::from("--cpus"),
            String::from("2.5"),
        ],
        &request,
        &layers,
        &mut output,
    );
    assert!(result.is_ok(), "scripted run succeeds: {result:?}");
    let commands = layers.commands.borrow();
    assert_eq!(commands.len(), 1, "run action starts one podman command");
    let command: &TestBaseCommandRequest = &commands[0];
    assert_eq!(command.program, "podman");
    assert!(!command.capture, "run streams podman output");
    assert!(command.environment.is_none(), "run inherits environment");
    assert!(command.deadline_milliseconds.is_none());
    assert_eq!(
        command.args,
        expected_run_arguments(root, true),
        "run action argument array with Rust consumer"
    );
    assert!(
        output.stdout.is_empty(),
        "run action prints nothing on success"
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn concurrent_image_scripted_base_action_uses_clock_and_derived_base() {
    let corpus: Value = load_corpus();
    let case: Value = case_by_id(&corpus, "base-found-existing");
    let input: &Value = object(&case, "input");
    let expected: &Value = object(&case, "expected");
    let responses: &Value = object(input, "standInResponses");
    let mut queue: Vec<TestBaseCommandOutcome> = responses_list(responses, "node");
    queue.extend(responses_list(responses, "podman"));
    let root_guard = create_case_root("scripted-base");
    let root = root_guard.path();
    materialize_mirror(root);
    let locations = locations_of(root);
    let working_directory: PathBuf = root.join("package/git-policy/cli");
    let layers = ScriptedConcurrentImageLayers::new(queue, locations.build_context_base());
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let clock = FixedClock::new(&[0, 1_500]);
    let request = ConcurrentImageRequest {
        environment: &environment,
        working_directory: working_directory.as_path(),
        locations: &locations,
        consumer: ConcurrentSuiteConsumer::default(),
        clock: &clock,
    };
    let mut output = BufferedOutput::default();
    let result = run_concurrent_image_from_arguments(
        &[String::from("base")],
        &request,
        &layers,
        &mut output,
    );
    assert!(result.is_ok(), "scripted base succeeds: {result:?}");
    let expected_stdout: String = text(expected, "stdout").replace("<seconds>", "2");
    assert_eq!(
        output.stdout, expected_stdout,
        "base line rounds 1500 ms to 2 s"
    );
    assert_eq!(output.stderr, "", "base found prints no warning");
    assert_eq!(
        layers.commands.borrow().len(),
        4,
        "base runs resolver, pull and two inspects"
    );
}
