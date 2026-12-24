//! Runs one captured CLI case through the reusable Rust driver module and compares its reporter lines,
//! refusal,
//! commands and artifacts.

use crate::case_folder::CaseFolder;
use crate::case_runner::check_recorded_details;
use crate::probe;
use crate::support::ReferenceCase;
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_e2e::check_guest_adoption_backend::AdoptionGuestTarget;
use git_policy_cli_e2e::check_guest_lost_events_driver::{
    LostEventOutput,
    run_the_step,
};
use git_policy_cli_e2e::check_guest_lost_events_options::parse_options;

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

/// An output sink that records each driver line in memory.
#[derive(Default)]
struct RecordingOutput {
    /// Lines the production output would print on stdout.
    lines: Vec<String>,
}

impl LostEventOutput for RecordingOutput {
    fn line(
        &mut self,
        text: &str,
    ) {
        self.lines.push(text.to_owned());
    }
}

/// Join recorded lines with trailing newlines and normalize every line.
fn normalized_lines(
    lines: &[String],
    folder: &CaseFolder,
) -> String {
    if lines.is_empty() {
        return String::new();
    }
    let normalized: Vec<String> = lines
        .iter()
        .map(|line| return probe::normalize(line.as_str(), folder.path()))
        .collect();
    return format!("{}\n", normalized.join("\n"));
}

/// Run one captured CLI case through the library driver entry.
pub fn run_library_driver_case(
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
    let target: AdoptionGuestTarget = if options.step == "check" {
        let fallback = resolve_guest_backend(Some("libvirt"), None)
            .unwrap_or_else(|error| panic!("libvirt resolves: {}", error.message()));
        AdoptionGuestTarget::from_backend(fallback, "")
    } else {
        let backend_word: String = guest_backend_word_of(argv.as_slice());
        let backend =
            resolve_guest_backend(Some(backend_word.as_str()), test_case.backend.as_deref())
                .unwrap_or_else(|error| panic!("backend resolves: {}", error.message()));
        AdoptionGuestTarget::for_process(backend, options.name.as_str())
    };
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(folder.environment.clone());
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut reporter: RecordingReporter = RecordingReporter::default();
    let mut output: RecordingOutput = RecordingOutput::default();
    let result = run_the_step(
        &mut runner,
        &mut prepared,
        &target,
        &options,
        &mut reporter,
        &mut output,
    );
    let recorded_stdout = normalized_lines(output.lines.as_slice(), folder);
    let expected_stdout = test_case.outcome.stdout.as_deref().unwrap_or("");
    assert!(
        expected_stdout.starts_with(recorded_stdout.as_str()),
        "stdout of {} starts with recorded lines: {:?}",
        test_case.name,
        recorded_stdout
    );
    let recorded_stderr = normalized_lines(reporter.stderr_lines.as_slice(), folder);
    let expected_stderr = test_case.outcome.stderr.as_deref().unwrap_or("");
    assert!(
        expected_stderr.starts_with(recorded_stderr.as_str()),
        "stderr of {} starts with recorded lines: {:?}",
        test_case.name,
        recorded_stderr
    );
    if test_case.outcome.error.is_none() {
        assert!(result.is_ok(), "{} should succeed", test_case.name);
    } else {
        let error = match result {
            Ok(()) => panic!("{} should refuse", test_case.name),
            Err(found) => found,
        };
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
    check_recorded_details(test_case, folder);
}
