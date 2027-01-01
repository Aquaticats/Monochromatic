//! Call the real start-probe CLI binary on valid and rejected command lines.

use monochromatic_empty_home as _;

#[path = "check_guest_start_probe_support/check_guest_start_probe_case_folder_support.rs"]
mod folder;
#[path = "check_guest_start_probe_support/check_guest_start_probe_paths_support.rs"]
mod paths;
#[path = "check_guest_start_probe_support/check_guest_start_probe_cli_run_support.rs"]
mod run_cli_support;
#[path = "check_guest_start_probe_support/check_guest_start_probe_types_support.rs"]
mod support;
#[path = "check_guest_start_probe_support/check_guest_start_probe_trace_support.rs"]
mod trace;

use folder::CaseFolder;
use git_policy_cli_e2e::check_guest_start_probe_fixture::{
    GREEN_LOG,
    green_markers,
};
use git_policy_cli_e2e::check_guest_start_probe_options::KNOWN_STEPS;
use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Build one control-change map with a single replacement.
fn one_change(
    name: &str,
    value: String,
) -> BTreeMap<String, Option<String>> {
    let mut changes: BTreeMap<String, Option<String>> = BTreeMap::new();
    changes.insert(String::from(name), Some(value));
    return changes;
}

/// Run one case's argv against the binary in its fixed environment.
fn run_case(
    folder: &CaseFolder,
    words: &[String],
) -> std::process::Output {
    let case = support::ReferenceCase {
        name: String::from("cli-caller"),
        entry: String::from("cli"),
        argv: words.to_vec(),
        backend: None,
        chosen_name: None,
        module: None,
        function: None,
        wait_injected: false,
        control_changes: BTreeMap::new(),
        precreate: BTreeMap::new(),
        outcome: support::RecordedOutcome {
            exit: None,
            stdout: None,
            stderr: None,
            error: None,
            value: None,
            ok: None,
        },
        commands: Vec::new(),
        artifacts: support::RecordedArtifacts {
            directories: BTreeMap::new(),
            files: BTreeMap::new(),
        },
    };
    return run_cli_support::run_cli(&case, folder);
}

#[test]
fn cli_create_runs_the_recipe_and_makes_the_log_folder() {
    let folder = CaseFolder::create(
        "probe-cli-create-",
        Some("ovh"),
        &BTreeMap::new(),
        false,
        &BTreeMap::new(),
    );
    let logs: String = folder.logs.to_string_lossy().into_owned();
    let output = run_case(
        &folder,
        &[
            String::from("create"),
            String::from("--name"),
            String::from("create-guest"),
            String::from("--log-dir"),
            logs.clone(),
        ],
    );
    assert_eq!(output.status.code(), Some(0));
    let stdout: String = paths::normalize(
        String::from_utf8_lossy(&output.stdout).as_ref(),
        folder.path(),
    );
    let expected: String = format!(
        "git-policy probe guest: step 'create' finished; logs in {}\n",
        paths::normalize(logs.as_str(), folder.path())
    );
    assert_eq!(stdout, expected);
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let recipe: String = paths::work_root()
        .join("package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts")
        .to_string_lossy()
        .into_owned();
    let expected_args: Vec<String> = vec![
        recipe,
        String::from("create"),
        String::from("--backend"),
        String::from("ovh"),
        String::from("--name"),
        String::from("create-guest"),
        String::from("--log-dir"),
        logs,
        String::from("--needs-vm"),
        String::from("kernel-modules"),
    ]
    .into_iter()
    .map(|word| return paths::normalize(word.as_str(), folder.path()))
    .collect();
    let commands = trace::read_commands(folder.trace.as_path(), folder.path());
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].program, "node");
    assert_eq!(commands[0].arguments, expected_args);
    let mode = std::fs::metadata(folder.logs.as_path())
        .expect("log folder exists")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o700);
}

#[test]
fn cli_unknown_step_names_every_step_and_creates_no_folder() {
    let folder = CaseFolder::create(
        "probe-cli-step-",
        Some("libvirt"),
        &BTreeMap::new(),
        false,
        &BTreeMap::new(),
    );
    let logs: String = folder.logs.to_string_lossy().into_owned();
    let output = run_case(
        &folder,
        &[String::from("nonsense"), String::from("--log-dir"), logs],
    );
    assert_eq!(output.status.code(), Some(1));
    let expected: String = format!(
        "Error: unknown step 'nonsense'; use {}\n",
        KNOWN_STEPS.join(", ")
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), expected);
    assert!(!folder.logs.exists());
    assert!(trace::read_commands(folder.trace.as_path(), folder.path()).is_empty());
}

#[test]
fn cli_backend_refusals_run_before_step_validation() {
    let folder = CaseFolder::create(
        "probe-cli-backend-",
        None,
        &BTreeMap::new(),
        false,
        &BTreeMap::new(),
    );
    let output = run_case(&folder, &[String::from("nonsense")]);
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.starts_with("Error: no backend named: "),
        "stderr was {stderr:?}"
    );
    let unknown = CaseFolder::create(
        "probe-cli-unknown-backend-",
        Some("libvirt"),
        &BTreeMap::new(),
        false,
        &BTreeMap::new(),
    );
    let logs: String = unknown.logs.to_string_lossy().into_owned();
    let unknown_output = run_case(
        &unknown,
        &[
            String::from("create"),
            String::from("--log-dir"),
            logs,
            String::from("--backend"),
            String::from("bogus"),
        ],
    );
    assert_eq!(unknown_output.status.code(), Some(1));
    let unknown_stderr: String = String::from_utf8_lossy(&unknown_output.stderr).into_owned();
    assert!(
        unknown_stderr.starts_with("Error: unknown backend 'bogus': "),
        "stderr was {unknown_stderr:?}"
    );
    assert!(!unknown.logs.exists());
}

#[test]
fn cli_green_missing_marker_names_the_marker() {
    let missing = String::from("PROBE scan saw the worker alone");
    let text: String = format!(
        "{}\n",
        green_markers()
            .into_iter()
            .filter(|marker| return marker.as_str() != missing.as_str())
            .collect::<Vec<String>>()
            .join("\n")
    );
    let folder = CaseFolder::create(
        "probe-cli-marker-",
        Some("libvirt"),
        &one_change("exec-green.stdout", text.clone()),
        false,
        &BTreeMap::new(),
    );
    let logs: String = folder.logs.to_string_lossy().into_owned();
    let output = run_case(
        &folder,
        &[
            String::from("green"),
            String::from("--no-build"),
            String::from("--log-dir"),
            logs,
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    let expected: String = format!(
        "GuestDriverError: the green log lacks {missing}; the guest ran the arm without proving it\n"
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), expected);
    let log_text: String =
        std::fs::read_to_string(folder.logs.join(GREEN_LOG)).expect("green log is written");
    assert_eq!(log_text, text);
    assert_eq!(
        trace::read_commands(folder.trace.as_path(), folder.path()).len(),
        1
    );
}

#[test]
fn cli_arm_nonzero_reports_status_and_log() {
    let folder = CaseFolder::create(
        "probe-cli-nonzero-",
        Some("libvirt"),
        &one_change("exec-green.status", String::from("9\n")),
        false,
        &BTreeMap::new(),
    );
    let logs: String = folder.logs.to_string_lossy().into_owned();
    let output = run_case(
        &folder,
        &[
            String::from("green"),
            String::from("--no-build"),
            String::from("--log-dir"),
            logs,
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "GuestDriverError: mvm exec exited 9; see guest-green.log\n"
    );
    assert!(Path::new(folder.logs.join(GREEN_LOG).as_path()).exists());
}
