//! Compare the Rust start-probe driver and arms with the captured corpus.

use monochromatic_empty_home as _;

#[path = "check_guest_start_probe_support/check_guest_start_probe_artifacts_support.rs"]
mod artifacts;
#[path = "check_guest_start_probe_support/check_guest_start_probe_capture_support.rs"]
mod capture;
#[path = "check_guest_start_probe_support/check_guest_start_probe_cli_support.rs"]
mod cli_support;
#[path = "check_guest_start_probe_support/check_guest_start_probe_direct_support.rs"]
mod direct;
#[path = "check_guest_start_probe_support/check_guest_start_probe_driver_support.rs"]
mod driver;
#[path = "check_guest_start_probe_support/check_guest_start_probe_case_folder_support.rs"]
mod folder;
#[path = "check_guest_start_probe_support/check_guest_start_probe_package_support.rs"]
mod package;
#[path = "check_guest_start_probe_support/check_guest_start_probe_paths_support.rs"]
mod paths;
#[path = "check_guest_start_probe_support/check_guest_start_probe_recording_support.rs"]
mod recording;
#[path = "check_guest_start_probe_support/check_guest_start_probe_cli_run_support.rs"]
mod run_cli_support;
#[path = "check_guest_start_probe_support/check_guest_start_probe_types_support.rs"]
mod support;
#[path = "check_guest_start_probe_support/check_guest_start_probe_trace_support.rs"]
mod trace;

use capture::{
    SAMPLE_MANIFEST_FIXTURE,
    SAMPLE_RUST_FIXTURE,
    read_cases,
};
use cli_support::{
    check_default_path_case,
    is_default_log_case,
    run_and_check_cli_case,
};
use direct::{
    check_direct_outcome,
    run_direct,
};
use driver::{
    check_driver_outcome,
    options_of,
    run_driver_case,
};
use folder::CaseFolder;
use recording::{
    RecordingDiagnostics,
    RecordingReporter,
};
use support::ReferenceCase;

/// Run one captured case selected by the caller.
fn run_case(test_case: &ReferenceCase) {
    if test_case.entry == "cli" {
        let folder = CaseFolder::create(
            "start-probe-cli-",
            test_case.backend.as_deref(),
            &test_case.control_changes,
            false,
            &test_case.precreate,
        );
        if is_default_log_case(test_case) {
            check_default_path_case(test_case, &folder);
            return;
        }
        run_and_check_cli_case(test_case, &folder);
        return;
    }
    if test_case.entry == "driver" {
        let folder = CaseFolder::create(
            "start-probe-driver-",
            test_case.backend.as_deref(),
            &test_case.control_changes,
            false,
            &test_case.precreate,
        );
        let options = options_of(test_case, &folder);
        let mut reporter = RecordingReporter::default();
        let mut diagnostics = RecordingDiagnostics::default();
        let result = run_driver_case(
            test_case,
            &folder,
            &options,
            &mut reporter,
            &mut diagnostics,
        );
        check_driver_outcome(
            test_case,
            &result,
            &reporter,
            &diagnostics,
            &options,
            &folder,
        );
        let actual_commands = trace::read_commands(folder.trace.as_path(), folder.path());
        assert_eq!(
            actual_commands, test_case.commands,
            "commands of {}",
            test_case.name
        );
        let actual_artifacts = artifacts::collect_artifacts(folder.logs.as_path(), folder.path());
        assert_eq!(
            actual_artifacts, test_case.artifacts,
            "artifacts of {}",
            test_case.name
        );
        return;
    }
    let folder = CaseFolder::create(
        "start-probe-direct-",
        test_case.backend.as_deref(),
        &test_case.control_changes,
        true,
        &test_case.precreate,
    );
    let (result, diagnostics) = run_direct(test_case, &folder);
    check_direct_outcome(test_case, &result, &diagnostics, &folder);
    let actual_commands = trace::read_commands(folder.trace.as_path(), folder.path());
    assert_eq!(
        actual_commands, test_case.commands,
        "commands of {}",
        test_case.name
    );
    let actual_artifacts = artifacts::collect_artifacts(folder.logs.as_path(), folder.path());
    assert_eq!(
        actual_artifacts, test_case.artifacts,
        "artifacts of {}",
        test_case.name
    );
    if test_case.module.as_deref() == Some("crate-build.ts")
        && test_case.function.as_deref() == Some("buildInGuest")
        && test_case.outcome.ok == Some(true)
    {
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
}

#[test]
fn cli_cases_match_capture() {
    let cases = read_cases();
    let mut count: usize = 0;
    for test_case in &cases {
        if test_case.entry == "cli" {
            run_case(test_case);
            count += 1;
        }
    }
    assert!(count > 0);
}

#[test]
fn driver_cases_match_capture() {
    let cases = read_cases();
    let mut count: usize = 0;
    for test_case in &cases {
        if test_case.entry == "driver" {
            run_case(test_case);
            count += 1;
        }
    }
    assert!(count > 0);
}

#[test]
fn direct_cases_match_capture() {
    let cases = read_cases();
    let mut count: usize = 0;
    for test_case in &cases {
        if test_case.entry == "direct" {
            run_case(test_case);
            count += 1;
        }
    }
    assert!(count > 0);
}
