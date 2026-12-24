//! Run one driver step through the library and compare its outcome.

use crate::direct::target_of;
use crate::folder::CaseFolder;
use crate::package::materialize_package_root;
use crate::paths;
use crate::recording::{
    RecordingDiagnostics,
    RecordingReporter,
};
use crate::support::ReferenceCase;
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_e2e::check_guest_adoption_backend::AdoptionGuestTarget;
use git_policy_cli_e2e::check_guest_start_probe_driver::run_the_step;
use git_policy_cli_e2e::check_guest_start_probe_options::{
    StartProbeOptions,
    parse_options,
};

/// Run one driver case through the library entry.
pub fn run_driver_case(
    test_case: &ReferenceCase,
    folder: &CaseFolder,
    options: &StartProbeOptions,
    reporter: &mut RecordingReporter,
    diagnostics: &mut RecordingDiagnostics,
) -> Result<(), GuestScriptRefusal> {
    let backend_word: &str = test_case.backend.as_deref().unwrap_or("libvirt");
    let target: AdoptionGuestTarget = target_of(backend_word);
    let package_root = materialize_package_root(folder.path());
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(folder.environment.clone());
    let mut prepared: PreparedGuests = PreparedGuests::new();
    return run_the_step(
        &mut runner,
        &mut prepared,
        &target,
        package_root.as_path(),
        options,
        reporter,
        diagnostics,
    );
}

/// Compare one library driver run with the captured CLI outcome.
pub fn check_driver_outcome(
    test_case: &ReferenceCase,
    result: &Result<(), GuestScriptRefusal>,
    reporter: &RecordingReporter,
    diagnostics: &RecordingDiagnostics,
    options: &StartProbeOptions,
    folder: &CaseFolder,
) {
    let expected_exit: i32 = if result.is_ok() { 0 } else { 1 };
    assert_eq!(
        Some(expected_exit),
        test_case.outcome.exit,
        "exit of {}",
        test_case.name
    );
    let mut stdout: String = String::new();
    for line in &reporter.stdout_lines {
        stdout.push_str(line);
        stdout.push('\n');
    }
    if result.is_ok() {
        stdout.push_str(
            format!(
                "git-policy probe guest: step '{}' finished; logs in {}\n",
                options.step, options.log_dir
            )
            .as_str(),
        );
    }
    assert_eq!(
        paths::normalize(stdout.as_str(), folder.path()).as_str(),
        test_case.outcome.stdout.as_deref().unwrap_or(""),
        "stdout of {}",
        test_case.name
    );
    let mut stderr: String = String::new();
    for line in &reporter.stderr_lines {
        stderr.push_str(line);
        stderr.push('\n');
    }
    for line in &diagnostics.lines {
        stderr.push_str(line);
        stderr.push('\n');
    }
    match result {
        Ok(()) => {
            assert_eq!(test_case.outcome.error, None, "error of {}", test_case.name);
        }
        Err(error) => {
            stderr.push_str(format!("{}: {}\n", error.name(), error.message()).as_str());
            let expected = test_case
                .outcome
                .error
                .as_ref()
                .unwrap_or_else(|| panic!("{} has a recorded error", test_case.name));
            assert_eq!(
                error.name(),
                expected.name.as_str(),
                "name of {}",
                test_case.name
            );
            assert_eq!(
                paths::normalize(error.message(), folder.path()).as_str(),
                expected.message.as_str(),
                "message of {}",
                test_case.name
            );
        }
    }
    assert_eq!(
        paths::normalize(stderr.as_str(), folder.path()).as_str(),
        test_case.outcome.stderr.as_deref().unwrap_or(""),
        "stderr of {}",
        test_case.name
    );
}

/// Read the options of one driver case with placeholders materialized.
pub fn options_of(
    test_case: &ReferenceCase,
    folder: &CaseFolder,
) -> StartProbeOptions {
    let case_text: String = folder.path().to_string_lossy().into_owned();
    let argv: Vec<String> = test_case
        .argv
        .iter()
        .map(|word| return word.replace("<case>", case_text.as_str()))
        .collect();
    return parse_options(argv.as_slice());
}
