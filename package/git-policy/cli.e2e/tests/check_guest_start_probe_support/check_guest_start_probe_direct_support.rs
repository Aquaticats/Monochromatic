//! Run one direct start-probe arm case and compare its outcome.

use crate::folder::CaseFolder;
use crate::package::materialize_package_root;
use crate::paths;
use crate::recording::RecordingDiagnostics;
use crate::support::ReferenceCase;
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_e2e::check_guest_adoption_backend::AdoptionGuestTarget;
use git_policy_cli_e2e::check_guest_start_probe_arms::{
    gate_skip,
    green,
    m1_key,
    m1_read_write,
    m2_controls,
    m3_kill,
    m7_scan,
    m9_busy,
    no_configuration,
    probe_dataset_arm,
    red,
    timings,
};
use git_policy_cli_e2e::check_guest_start_probe_build::build_in_guest;
use git_policy_cli_e2e::check_guest_start_probe_timings::timings_boot_first_with_waits;

/// Build one backend target from its recorded kind word.
pub fn target_of(word: &str) -> AdoptionGuestTarget {
    let backend = resolve_guest_backend(Some(word), None)
        .unwrap_or_else(|error| panic!("backend {word} resolves: {}", error.message()));
    return AdoptionGuestTarget::from_backend(backend, "");
}

/// Run one direct arm case and answer diagnostics and refusal state.
pub fn run_direct(
    test_case: &ReferenceCase,
    folder: &CaseFolder,
) -> (Result<(), GuestScriptRefusal>, RecordingDiagnostics) {
    let backend_word: &str = test_case.backend.as_deref().unwrap_or("libvirt");
    let target: AdoptionGuestTarget = target_of(backend_word);
    let chosen: GuestChosen = GuestChosen {
        name: test_case
            .chosen_name
            .clone()
            .unwrap_or_else(|| return String::from("git-policy-start-probe")),
        log_dir: folder.logs.to_string_lossy().into_owned(),
    };
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(folder.environment.clone());
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut diagnostics: RecordingDiagnostics = RecordingDiagnostics::default();
    let module: &str = test_case.module.as_deref().unwrap_or("");
    let function: &str = test_case.function.as_deref().unwrap_or("");
    let result: Result<(), GuestScriptRefusal> = match (module, function) {
        ("fixture-arms.ts", "red") => red(&mut runner, &target, &chosen),
        ("fixture-arms.ts", "probeDatasetArm") => probe_dataset_arm(&mut runner, &target, &chosen),
        ("green-arm.ts", "green") => green(&mut runner, &target, &chosen),
        ("no-configuration-arm.ts", "noConfiguration") => {
            no_configuration(&mut runner, &target, &chosen)
        }
        ("key-arms.ts", "m1Key") => m1_key(&mut runner, &target, &chosen),
        ("key-arms.ts", "m1ReadWrite") => m1_read_write(&mut runner, &target, &chosen),
        ("table-window-arm.ts", "m2Controls") => m2_controls(&mut runner, &target, &chosen),
        ("kill-matrix-arm.ts", "m3Kill") => m3_kill(&mut runner, &target, &chosen),
        ("scan-arm.ts", "m7Scan") => m7_scan(&mut runner, &target, &chosen),
        ("refusal-arms.ts", "m9Busy") => m9_busy(&mut runner, &target, &chosen),
        ("refusal-arms.ts", "gateSkip") => gate_skip(&mut runner, &target, &chosen),
        ("timing-arms.ts", "timings") => timings(&mut runner, &target, &chosen),
        ("timing-arms.ts", "timingsBootFirst") => {
            let mut wait = |_milliseconds: i64| {};
            timings_boot_first_with_waits(&mut runner, &target, &chosen, &mut wait)
        }
        ("crate-build.ts", "buildInGuest") => {
            let package_root = materialize_package_root(folder.path());
            build_in_guest(
                &mut runner,
                &mut prepared,
                &target,
                &chosen,
                package_root.as_path(),
                &mut diagnostics,
            )
        }
        _ => panic!("unknown direct case {} {module} {function}", test_case.name),
    };
    return (result, diagnostics);
}

/// Compare one direct call's outcome with the reference.
pub fn check_direct_outcome(
    test_case: &ReferenceCase,
    result: &Result<(), GuestScriptRefusal>,
    diagnostics: &RecordingDiagnostics,
    folder: &CaseFolder,
) {
    let expected_stdout: &str = test_case.outcome.stdout.as_deref().unwrap_or("");
    assert_eq!(expected_stdout, "", "stdout of {}", test_case.name);
    let actual_stderr: String = if diagnostics.lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", diagnostics.lines.join("\n"))
    };
    let normalized_stderr: String = paths::normalize(actual_stderr.as_str(), folder.path());
    assert_eq!(
        normalized_stderr.as_str(),
        test_case.outcome.stderr.as_deref().unwrap_or(""),
        "stderr of {}",
        test_case.name
    );
    if test_case.outcome.ok == Some(true) {
        assert!(result.is_ok(), "{} should succeed", test_case.name);
        assert_eq!(test_case.outcome.value, None, "value of {}", test_case.name);
        return;
    }
    let error = match result {
        Ok(()) => panic!("{} should refuse", test_case.name),
        Err(found) => found,
    };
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
