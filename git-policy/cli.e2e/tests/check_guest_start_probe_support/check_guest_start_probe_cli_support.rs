//! Run one CLI reference case and compare its outcome,
//! commands and artifacts.

use crate::folder::CaseFolder;
use crate::paths;
use crate::support::{
    RecordedError,
    ReferenceCase,
};
use git_policy_cli_container_tests::guest_options_backend::{
    guest_backend_of,
    kind_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_options_recipe_step::{
    guest_recipe_argument_words,
    recipe_step_request_for_chosen,
};
use git_policy_cli_e2e::check_guest_start_probe_fixture::default_log_dir;
use git_policy_cli_e2e::check_guest_start_probe_options::parse_options;

/// Whether this case uses the default log folder capture path.
pub fn is_default_log_case(test_case: &ReferenceCase) -> bool {
    return test_case.name == "cli-default-path" || test_case.name == "cli-last-word-log-dir";
}

/// Parse one Node-style error line into a recorded name and message.
fn split_error_line(line: &str) -> Option<RecordedError> {
    let at: usize = line.find(": ")?;
    let name: &str = &line[..at];
    let valid_name: bool = name == "Error"
        || (name.ends_with("Error")
            && name
                .chars()
                .all(|character| return character.is_ascii_alphanumeric()));
    if !valid_name {
        return None;
    }
    return Some(RecordedError {
        name: name.to_owned(),
        message: line[at + 2..].to_owned(),
    });
}

/// Check a default-path case without creating a folder in the real checkout.
pub fn check_default_path_case(
    test_case: &ReferenceCase,
    folder: &CaseFolder,
) {
    let case_text: String = folder.path().to_string_lossy().into_owned();
    let argv: Vec<String> = test_case
        .argv
        .iter()
        .map(|word| return word.replace("<case>", case_text.as_str()))
        .collect();
    let options = parse_options(argv.as_slice());
    assert_eq!(options.step, "create");
    assert_eq!(options.log_dir, default_log_dir());
    let normalized_log_dir: String = paths::normalize(options.log_dir.as_str(), folder.path());
    let expected_stdout: String =
        format!("git-policy probe guest: step 'create' finished; logs in {normalized_log_dir}\n");
    assert_eq!(test_case.outcome.exit, Some(0));
    assert_eq!(
        test_case.outcome.stdout.as_deref(),
        Some(expected_stdout.as_str())
    );
    assert_eq!(test_case.outcome.stderr.as_deref(), Some(""));
    assert_eq!(test_case.outcome.error, None);
    assert!(test_case.artifacts.files.is_empty());
    if test_case.name == "cli-default-path" {
        assert_eq!(
            test_case.artifacts.directories.get(".").map(String::as_str),
            Some("0700")
        );
    }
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
        .map(|word| return paths::normalize(word.as_str(), folder.path()))
        .collect();
    let expected = &test_case.commands[0];
    assert_eq!(
        (expected.program.as_str(), expected.arguments.as_slice()),
        ("node", arguments.as_slice())
    );
}

/// Run one CLI case and compare its recorded behavior.
pub fn run_and_check_cli_case(
    test_case: &ReferenceCase,
    folder: &CaseFolder,
) {
    let output = crate::run_cli_support::run_cli(test_case, folder);
    assert_eq!(
        output.status.code(),
        test_case.outcome.exit,
        "exit of {}",
        test_case.name
    );
    let stdout: String = paths::normalize(
        String::from_utf8_lossy(&output.stdout).as_ref(),
        folder.path(),
    );
    let stderr: String = paths::normalize(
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
    let mut error: Option<RecordedError> = None;
    for line in stderr.split('\n') {
        if let Some(found) = split_error_line(line) {
            error = Some(found);
            break;
        }
    }
    assert_eq!(
        error, test_case.outcome.error,
        "error of {}",
        test_case.name
    );
    let actual_commands = crate::trace::read_commands(folder.trace.as_path(), folder.path());
    assert_eq!(
        actual_commands, test_case.commands,
        "commands of {}",
        test_case.name
    );
    let actual_artifacts =
        crate::artifacts::collect_artifacts(folder.logs.as_path(), folder.path());
    assert_eq!(
        actual_artifacts, test_case.artifacts,
        "artifacts of {}",
        test_case.name
    );
}
