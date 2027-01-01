//! Runs one captured adoption case through the real CLI,
//! the library entry or a direct arm function and compares its outcome,
//! commands and artifacts.

use crate::arm_runner::{
    check_direct_outcome,
    run_direct,
    target_of,
};
use crate::probe;
use crate::support::{
    CaseFolder,
    RecordedArtifacts,
    ReferenceCase,
    SAMPLE_MANIFEST_FIXTURE,
    SAMPLE_RUST_FIXTURE,
};
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_options_backend::{
    guest_backend_of,
    kind_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_options_recipe_step::{
    guest_recipe_argument_words,
    recipe_step_request_for_chosen,
};
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_e2e::check_guest_adoption_backend::AdoptionGuestTarget;
use git_policy_cli_e2e::check_guest_adoption_driver::run_the_step;
use git_policy_cli_e2e::check_guest_adoption_fixture::DEFAULT_GUEST_NAME;
use git_policy_cli_e2e::check_guest_adoption_options::{
    image_arguments,
    parse_options,
};
use std::collections::BTreeMap;

/// A reporter that records the whole-run lines in memory.
#[derive(Default)]
struct RecordingReporter {
    /// Lines the production reporter would print on stdout.
    stdout_lines: Vec<String>,
    /// Lines the production reporter would print on stderr.
    stderr_lines: Vec<String>,
}

impl GuestRunReporter for RecordingReporter {
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        self.stdout_lines.push(format!(
            "{label}: --keep-guest kept '{}' to inspect and destroy",
            chosen.name
        ));
    }

    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        self.stderr_lines.push(format!(
            "{label}: no guest was destroyed, because this run did not create '{}'",
            chosen.name
        ));
    }

    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        self.stderr_lines.push(format!(
            "git-policy guest run: destroying '{}' also failed: {}: {}",
            chosen.name,
            destruction.name(),
            destruction.message()
        ));
    }
}

/// Run one driver case through the library entry and compare its reporter lines.
fn run_driver(
    test_case: &ReferenceCase,
    folder: &CaseFolder,
) -> Result<(), GuestScriptRefusal> {
    let case_text: String = folder.path().to_string_lossy().into_owned();
    let argv: Vec<String> = test_case
        .argv
        .iter()
        .map(|word| return word.replace("<case>", case_text.as_str()))
        .collect();
    let options = parse_options(argv.as_slice());
    let backend_word: &str = test_case.backend.as_deref().unwrap_or("");
    let target: AdoptionGuestTarget = target_of(backend_word);
    let package_root = probe::materialize_package_root(folder.path());
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(folder.environment.clone());
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut reporter: RecordingReporter = RecordingReporter::default();
    let result = run_the_step(
        &mut runner,
        &mut prepared,
        &target,
        package_root.as_path(),
        &options,
        &mut reporter,
    );
    if !reporter.stdout_lines.is_empty() {
        let recorded: String = format!("{}\n", reporter.stdout_lines.join("\n"));
        let expected = test_case.outcome.stdout.as_deref().unwrap_or("");
        assert!(
            expected.starts_with(recorded.as_str()),
            "stdout of {} starts with reported lines",
            test_case.name
        );
    }
    if !reporter.stderr_lines.is_empty() {
        let recorded: String = format!("{}\n", reporter.stderr_lines.join("\n"));
        let expected = test_case.outcome.stderr.as_deref().unwrap_or("");
        assert!(
            expected.starts_with(recorded.as_str()),
            "stderr of {} starts with reported lines",
            test_case.name
        );
    }
    return result;
}

/// Run the default-path case without creating a folder in the real checkout.
fn check_default_path_case(
    test_case: &ReferenceCase,
    folder: &CaseFolder,
) {
    let options = parse_options(test_case.argv.as_slice());
    assert_eq!(options.step, "create");
    assert_eq!(options.name, DEFAULT_GUEST_NAME);
    assert!(!options.keep_guest);
    assert_eq!(options.image, None);
    assert_eq!(options.kernel_release, None);
    let normalized_log_dir = probe::normalize(options.log_dir.as_str(), folder.path());
    let expected_stdout = format!(
        "git-policy adoption guest: step 'create' finished; logs in {normalized_log_dir}\n"
    );
    assert_eq!(
        test_case.outcome.stdout.as_deref(),
        Some(expected_stdout.as_str())
    );
    assert!(image_arguments(&options).is_empty());
    let backend_word: &str = test_case.backend.as_deref().unwrap_or("");
    let kind = kind_of(backend_word).expect("backend kind parses");
    let backend = guest_backend_of(kind);
    let facts = GuestFacts {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    let request = recipe_step_request_for_chosen("create", &[], &facts);
    let arguments: Vec<String> = guest_recipe_argument_words(&request, &backend)
        .iter()
        .map(|word| return probe::normalize(word.as_str(), folder.path()))
        .collect();
    let expected = &test_case.commands[0];
    assert_eq!(
        (expected.program.as_str(), expected.arguments.as_slice()),
        ("node", arguments.as_slice())
    );
    let empty_artifacts = RecordedArtifacts {
        directories: BTreeMap::from([(String::from("."), String::from("0700"))]),
        files: BTreeMap::new(),
    };
    assert_eq!(test_case.artifacts, empty_artifacts);
}

/// Compare the recorded commands and artifacts of one executed case.
fn check_recorded_details(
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

/// Run one CLI or driver case and compare its recorded behavior.
pub fn run_and_check_case(test_case: &ReferenceCase) {
    if test_case.name == "cli-default-path" {
        let folder =
            CaseFolder::create("adoption-default-", None, &test_case.control_changes, false);
        check_default_path_case(test_case, &folder);
        return;
    }
    if test_case.entry == "cli" {
        let folder = CaseFolder::create(
            "adoption-cli-",
            test_case.backend.as_deref(),
            &test_case.control_changes,
            false,
        );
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
        return;
    }
    if test_case.entry == "direct" {
        let folder = CaseFolder::create(
            "adoption-direct-",
            test_case.backend.as_deref(),
            &test_case.control_changes,
            true,
        );
        let result = run_direct(test_case, &folder);
        check_direct_outcome(test_case, &result, &folder);
        check_recorded_details(test_case, &folder);
        if test_case.module.as_deref() == Some("crate-build.ts") {
            let manifest = std::fs::read(
                folder
                    .logs
                    .join("snapshot/package/git-policy/cli/Cargo.toml"),
            )
            .expect("snapshot manifest is copied");
            assert_eq!(String::from_utf8_lossy(&manifest), SAMPLE_MANIFEST_FIXTURE);
            let source = std::fs::read(
                folder
                    .logs
                    .join("snapshot/package/git-policy/cli/src/sample_library.rs"),
            )
            .expect("snapshot Rust source is copied");
            assert_eq!(String::from_utf8_lossy(&source), SAMPLE_RUST_FIXTURE);
        }
        return;
    }
    let folder = CaseFolder::create(
        "adoption-driver-",
        test_case.backend.as_deref(),
        &test_case.control_changes,
        false,
    );
    let result = run_driver(test_case, &folder);
    if test_case.outcome.error.is_none() {
        assert!(result.is_ok(), "{} should succeed", test_case.name);
    } else {
        let error = result
            .err()
            .unwrap_or_else(|| panic!("{} should refuse", test_case.name));
        let expected = test_case
            .outcome
            .error
            .as_ref()
            .expect("expected error is present");
        assert_eq!(
            error.name(),
            expected.name.as_str(),
            "name of {}",
            test_case.name
        );
        assert_eq!(
            probe::normalize(error.message(), folder.path()).as_str(),
            expected.message.as_str(),
            "message of {}",
            test_case.name
        );
    }
    check_recorded_details(test_case, &folder);
}
