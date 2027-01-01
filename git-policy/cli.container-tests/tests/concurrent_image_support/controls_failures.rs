//! What:
//!  Direct controls of failure cleanup and refused program starts.
//! Why:
//!  They prove a failed snapshot copy removes its context and leaves later steps unstarted,
//!  and the production layer refuses a missing program at its step name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // failed snapshot copy and missing program controls
//! ```

/// Import ordered environment and path types,
/// plus file removal for the planted missing snapshot entry.
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// Import JSON values for corpus case fields.
use serde_json::Value;

/// Import the runner modules and scripted test helpers.
use git_policy_cli_container_tests::concurrent_image_actions::run_concurrent_image_from_arguments;
use git_policy_cli_container_tests::concurrent_image_error::ConcurrentImageError;
use git_policy_cli_container_tests::concurrent_image_layers::ProductionConcurrentImageLayers;
use git_policy_cli_container_tests::concurrent_image_request::{
    ConcurrentImageRequest,
    ConcurrentSuiteConsumer,
};
use git_policy_cli_container_tests::fuzz_command_output::BufferedOutput;
use git_policy_cli_container_tests::gate_checks_test_base_layers::{
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseLayers,
};

use crate::controls_helpers::{
    locations_of,
    responses_list,
};
use crate::fixed_clock::FixedClock;
use crate::fixture_json::{
    case_by_id,
    load_corpus,
    object,
};
use crate::fixture_tree::{
    create_case_root,
    materialize_mirror,
};
use crate::scripted_layers::ScriptedConcurrentImageLayers;

#[test]
fn concurrent_image_image_action_removes_context_when_snapshot_copy_fails() {
    let corpus: Value = load_corpus();
    let case: Value = case_by_id(&corpus, "image-reuses-existing-bases");
    let input: &Value = object(&case, "input");
    let responses: &Value = object(input, "standInResponses");
    let mut queue: Vec<TestBaseCommandOutcome> = responses_list(responses, "node");
    let mut podman_responses: Vec<TestBaseCommandOutcome> = responses_list(responses, "podman");
    let kept_podman: Vec<TestBaseCommandOutcome> = podman_responses.drain(..4).collect();
    queue.extend(kept_podman);
    let root_guard = create_case_root("snapshot-failure");
    let root = root_guard.path();
    materialize_mirror(root);
    fs::remove_file(root.join("package/git-policy/cli/Cargo.lock"))
        .expect("fixture snapshot entry is removed");
    let locations = locations_of(root);
    let working_directory: PathBuf = root.join("package/git-policy/cli");
    let layers = ScriptedConcurrentImageLayers::new(queue, locations.build_context_base());
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let clock = FixedClock::new(&[]);
    let request = ConcurrentImageRequest {
        environment: &environment,
        working_directory: working_directory.as_path(),
        locations: &locations,
        consumer: ConcurrentSuiteConsumer::default(),
        clock: &clock,
    };
    let mut output = BufferedOutput::default();
    let result = run_concurrent_image_from_arguments(
        &[String::from("image")],
        &request,
        &layers,
        &mut output,
    );
    let error: ConcurrentImageError = match result {
        Ok(()) => panic!("missing snapshot entry is refused"),
        Err(found) => found,
    };
    assert_eq!(error.name(), "NativeVerificationError");
    assert!(
        error
            .message()
            .starts_with("Copying 1 snapshot entries into "),
        "snapshot copy refusal: {}",
        error.message()
    );
    assert!(error.message().ends_with(" failed."));
    assert_eq!(
        layers.commands.borrow().len(),
        5,
        "no native image build starts"
    );
    assert!(
        layers.vendor_contexts.borrow().is_empty(),
        "vendor does not run"
    );
    let contexts = layers.context_paths.borrow();
    assert_eq!(contexts.len(), 1, "one disposable native context was made");
    assert!(
        !contexts[0].exists(),
        "failed image action removed its context"
    );
}

#[test]
fn concurrent_image_production_layer_refuses_missing_program_at_its_step() {
    let root_guard = create_case_root("missing-program");
    let root = root_guard.path();
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("PATH"),
        root.join("bin").to_string_lossy().into_owned(),
    );
    fs::create_dir_all(root.join("bin")).expect("empty bin directory exists");
    fs::create_dir_all(root.join("package/git-policy/cli/node_modules/.monochromatic"))
        .expect("scratch base exists");
    let layers = ProductionConcurrentImageLayers::new(
        environment,
        root.join("package/git-policy/cli"),
        root.join("package/git-policy/cli/node_modules/.monochromatic"),
    );
    let request = TestBaseCommandRequest {
        program: String::from("node"),
        args: vec![String::from("missing-script.ts")],
        capture: true,
        environment: None,
        deadline_milliseconds: None,
    };
    let error = layers
        .run_command(&request)
        .expect_err("missing program is refused");
    assert_eq!(error.name(), "NativeVerificationError");
    assert_eq!(
        error.message(),
        "node missing-script.ts could not start or its output could not be read."
    );
}
