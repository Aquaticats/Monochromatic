//! Runs one captured lost-event CLI or direct case and compares its outcome,
//! commands and artifacts.

use crate::case_folder::CaseFolder;
use crate::direct_runner::{
    check_direct_outcome,
    run_direct,
};
use crate::probe;
use crate::support::{
    RecordedArtifacts,
    ReferenceCase,
};
use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_options_recipe_step::{
    guest_recipe_argument_words,
    recipe_step_request_for_chosen,
};
use git_policy_cli_e2e::check_guest_lost_events_fixture::DEFAULT_GUEST_NAME;
use git_policy_cli_e2e::check_guest_lost_events_options::parse_options;
use std::collections::BTreeMap;

/// Compare the recorded commands and artifacts of one executed case.
pub fn check_recorded_details(
    test_case: &ReferenceCase,
    folder: &CaseFolder,
) {
    let actual_commands = probe::read_commands(folder.trace.as_path(), folder.path());
    assert_eq!(
        actual_commands, test_case.commands,
        "commands of {}",
        test_case.name
    );
    let actual_artifacts = probe::collect_artifacts(folder.logs.as_path(), folder.path());
    assert_eq!(
        actual_artifacts, test_case.artifacts,
        "artifacts of {}",
        test_case.name
    );
}

/// Check the default-options case without writing in the real checkout.
fn check_default_path_case(
    test_case: &ReferenceCase,
    folder: &CaseFolder,
) {
    let options = parse_options(test_case.argv.as_slice());
    assert_eq!(options.step, "prepare");
    assert_eq!(options.name, DEFAULT_GUEST_NAME);
    assert!(!options.keep_guest);
    let normalized_log_dir = probe::normalize(options.log_dir.as_str(), folder.path());
    assert_eq!(
        normalized_log_dir,
        "<work>/package/git-policy/cli/target/lost-event-guest-logs"
    );
    let normalized_archive = probe::normalize(options.archive.as_str(), folder.path());
    assert_eq!(
        normalized_archive,
        "<work>/package/git-policy/cli/target/verification/native-tests.tar.zst"
    );
    let expected_stdout = format!(
        "lost-event triggers guest: step 'prepare' finished; logs in {normalized_log_dir}\n"
    );
    assert_eq!(
        test_case.outcome.stdout.as_deref(),
        Some(expected_stdout.as_str())
    );
    let backend = resolve_guest_backend(Some("libvirt"), None)
        .unwrap_or_else(|error| panic!("libvirt resolves: {}", error.message()));
    let facts = GuestFacts {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    let request = recipe_step_request_for_chosen("prepare-zfs", &[], &facts);
    let arguments: Vec<String> = guest_recipe_argument_words(&request, &backend)
        .iter()
        .map(|word| return probe::normalize(word.as_str(), folder.path()))
        .collect();
    let expected = &test_case.commands[0];
    assert_eq!(
        ("node", arguments.as_slice()),
        (expected.program.as_str(), expected.arguments.as_slice())
    );
    let expected_artifacts = RecordedArtifacts {
        directories: BTreeMap::from([(String::from("."), String::from("0700"))]),
        files: BTreeMap::new(),
    };
    assert_eq!(test_case.artifacts, expected_artifacts);
}

/// Run one captured CLI case through the binary and compare its behavior.
pub fn run_and_check_cli_case(test_case: &ReferenceCase) {
    let folder = CaseFolder::create(
        "lost-events-cli-",
        test_case.backend.as_deref(),
        &test_case.env,
        &test_case.pre_files,
        &test_case.control_changes,
        false,
    );
    if test_case.name == "cli-default-path-prepare" {
        check_default_path_case(test_case, &folder);
        return;
    }
    let output = probe::run_cli(test_case, &folder);
    assert_eq!(
        output.status.code(),
        test_case.outcome.exit,
        "exit of {}",
        test_case.name
    );
    let stdout = probe::normalize(
        String::from_utf8_lossy(&output.stdout).as_ref(),
        folder.path(),
    );
    let stderr = probe::normalize(
        String::from_utf8_lossy(&output.stderr).as_ref(),
        folder.path(),
    );
    assert_eq!(
        Some(stdout.as_str()),
        test_case.outcome.stdout.as_deref(),
        "stdout of {}",
        test_case.name
    );
    assert_eq!(
        Some(stderr.as_str()),
        test_case.outcome.stderr.as_deref(),
        "stderr of {}",
        test_case.name
    );
    check_recorded_details(test_case, &folder);
}

/// Run one captured direct case through the library and compare its behavior.
pub fn run_and_check_direct_case(test_case: &ReferenceCase) {
    let folder = CaseFolder::create(
        "lost-events-direct-",
        test_case.backend.as_deref(),
        &test_case.env,
        &test_case.pre_files,
        &test_case.control_changes,
        true,
    );
    let result = run_direct(test_case, &folder);
    check_direct_outcome(test_case, &result, &folder);
    check_recorded_details(test_case, &folder);
}
