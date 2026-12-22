//! What:
//!  Replay one captured case through the reusable `run_the_step` entry.
//! Why:
//!  The module API is used by tests and other drivers,
//!  so its validation and dispatch need their own controls.

use crate::check_guest_propagation_case_comparison::assert_library_result;
use crate::check_guest_propagation_case_workspace::CaseWorkspace;
use crate::check_guest_propagation_recording_reporter::RecordingReporter;
use crate::check_guest_propagation_reference_records::ReferenceCase;
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};
use git_policy_cli_container_tests::guest_options_options::guest_driver_options;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_e2e::check_guest_adoption_backend::AdoptionGuestTarget;
use git_policy_cli_e2e::check_guest_propagation_driver::run_the_step;
use git_policy_cli_e2e::check_guest_propagation_fixture::DEFAULT_GUEST_NAME;

/// Replay one case through the reusable `run_the_step` entry directly.
pub fn run_step_library_case(
    test_case: &ReferenceCase,
    workspace: &CaseWorkspace,
) {
    // Read the shared driver options with the disposable default.
    // Why: The caller of `run_the_step` has already parsed options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = guestDriverOptions({ argv, defaultName, defaultLogDir });
    // ```
    let options = guest_driver_options(
        workspace.argv.as_slice(),
        DEFAULT_GUEST_NAME,
        workspace.default_log_dir.as_str(),
    );
    // Resolve the backend from the case's argv and environment.
    // Why: The backend is resolved before step validation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = resolveGuestBackend({ raw: guestBackendWordOf({ argv }), env });
    // ```
    let backend_word: String = guest_backend_word_of(workspace.argv.as_slice());
    let raw: Option<&str> = if backend_word.is_empty() {
        None
    } else {
        Some(backend_word.as_str())
    };
    let env_word: Option<String> = workspace
        .environment
        .iter()
        .find(|(name, _value)| return name == "MVM_BACKEND")
        .map(|(_name, value)| return value.clone());
    let backend = resolve_guest_backend(raw, env_word.as_deref()).expect("case backend resolves");
    // Build the concrete target and production runner for the case.
    // Why: The reusable step entry takes both as typed records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = AdoptionGuestTarget::fromBackend(backend, '');
    // ```
    let target: AdoptionGuestTarget = AdoptionGuestTarget::from_backend(backend, "");
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(workspace.environment.clone());
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut reporter: RecordingReporter = RecordingReporter::default();
    // Run the validated step entry over the disposable workspace.
    // Why: This covers the reusable module function the binary wraps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = await runTheStep(runner, prepared, target, packageRoot, options, reporter);
    // ```
    let result: Result<(), GuestScriptRefusal> = run_the_step(
        &mut runner,
        &mut prepared,
        &target,
        workspace.package_root.as_path(),
        &options,
        &mut reporter,
    );
    assert_library_result(test_case, workspace, result, &reporter);
}
