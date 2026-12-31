//! Caller tests for the runnable settling-command CLI and its refused inputs.

use monochromatic_empty_home as _;

mod check_guest_settling_cli_support;

use check_guest_settling_cli_support::{
    CliCase,
    output_text,
};
use git_policy_cli_container_tests::guest_options_recipe_step::guest_recipe_path;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Output;

/// The node and tar answer document for a successful recipe call.
fn empty_answers() -> &'static str {
    return "{\"mvm\":{},\"node\":[],\"tar\":[]}";
}

/// Read one call's argument words as strings.
fn call_args(call: &Value) -> Vec<String> {
    return call["args"]
        .as_array()
        .expect("call args are an array")
        .iter()
        .map(|word| return word.as_str().expect("call arg is a string").to_owned())
        .collect();
}

/// The resolved recipe driver path text the binary passes to node.
fn recipe_driver_text() -> String {
    return guest_recipe_path().to_string_lossy().into_owned();
}

/// A successful create invokes the recipe with the shared flags and machine words.
#[test]
fn create_runs_recipe_with_shared_flags_and_machine_words() {
    let case: CliCase = CliCase::new("cli-create-");
    case.write_answers("{\"mvm\":{},\"node\":[{\"status\":0}],\"tar\":[]}");
    let log_dir: String = case.log_dir().to_string_lossy().into_owned();
    let output: Output = case.run(
        &[
            "create",
            "--backend",
            "libvirt",
            "--name",
            "guest-a",
            "--log-dir",
            log_dir.as_str(),
        ],
        &[],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "exit code: {}",
        output_text(&output.stderr)
    );
    assert_eq!(output_text(&output.stdout), "", "stdout");
    assert_eq!(output_text(&output.stderr), "", "stderr");
    let calls: Vec<Value> = case.calls();
    assert_eq!(calls.len(), 1, "one recipe call");
    assert_eq!(
        call_args(&calls[0]),
        vec![
            recipe_driver_text(),
            String::from("create"),
            String::from("--backend"),
            String::from("libvirt"),
            String::from("--name"),
            String::from("guest-a"),
            String::from("--log-dir"),
            log_dir,
            String::from("--needs-vm"),
            String::from("kernel-modules"),
        ]
    );
    let mode: u32 = fs::metadata(case.log_dir())
        .expect("the log folder exists")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o700, "the new log folder is owner-only");
}

/// Image and kernel release words follow the machine words;
/// empty ones are omitted.
#[test]
fn create_forwards_image_and_kernel_release_words() {
    let case: CliCase = CliCase::new("cli-image-");
    case.write_answers("{\"mvm\":{},\"node\":[{\"status\":0}],\"tar\":[]}");
    let log_dir: String = case.log_dir().to_string_lossy().into_owned();
    let output: Output = case.run(
        &[
            "create",
            "--backend",
            "libvirt",
            "--name",
            "guest-a",
            "--log-dir",
            log_dir.as_str(),
            "--image",
            "cachyos-template",
            "--kernel-release",
            "7.3.5-1-cachyos",
        ],
        &[],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "exit code: {}",
        output_text(&output.stderr)
    );
    let calls: Vec<Value> = case.calls();
    let arguments: Vec<String> = call_args(&calls[0]);
    assert_eq!(
        arguments[arguments.len() - 4..],
        [
            String::from("--image"),
            String::from("cachyos-template"),
            String::from("--kernel-release"),
            String::from("7.3.5-1-cachyos"),
        ]
    );
    let empty_case: CliCase = CliCase::new("cli-empty-image-");
    empty_case.write_answers("{\"mvm\":{},\"node\":[{\"status\":0}],\"tar\":[]}");
    let empty_log_dir: String = empty_case.log_dir().to_string_lossy().into_owned();
    let empty_output: Output = empty_case.run(
        &[
            "create",
            "--backend",
            "libvirt",
            "--name",
            "guest-a",
            "--log-dir",
            empty_log_dir.as_str(),
            "--image",
            "",
            "--kernel-release",
            "",
        ],
        &[],
    );
    assert_eq!(
        empty_output.status.code(),
        Some(0),
        "exit code: {}",
        output_text(&empty_output.stderr)
    );
    let empty_arguments: Vec<String> = call_args(&empty_case.calls()[0]);
    assert!(
        !empty_arguments.iter().any(|word| return word == "--image"),
        "empty image omitted"
    );
    assert!(
        !empty_arguments
            .iter()
            .any(|word| return word == "--kernel-release"),
        "empty kernel release omitted"
    );
}

/// Flags before the step parse through clap and forward the environment backend.
#[test]
fn flags_before_step_and_backend_environment_reach_the_recipe() {
    let case: CliCase = CliCase::new("cli-before-step-");
    case.write_answers("{\"mvm\":{},\"node\":[{\"status\":0}],\"tar\":[]}");
    let log_dir: String = case.log_dir().to_string_lossy().into_owned();
    let output: Output = case.run(
        &[
            "--backend",
            "libvirt",
            "--name",
            "guest-a",
            "--log-dir",
            log_dir.as_str(),
            "create",
        ],
        &[],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "exit code: {}",
        output_text(&output.stderr)
    );
    assert_eq!(
        call_args(&case.calls()[0])[3],
        "libvirt",
        "backend word before step"
    );
    let env_case: CliCase = CliCase::new("cli-backend-env-");
    env_case.write_answers("{\"mvm\":{},\"node\":[{\"status\":0}],\"tar\":[]}");
    let env_log_dir: String = env_case.log_dir().to_string_lossy().into_owned();
    let env_output: Output = env_case.run(
        &[
            "create",
            "--name",
            "guest-a",
            "--log-dir",
            env_log_dir.as_str(),
        ],
        &[("MVM_BACKEND", "ovh")],
    );
    assert_eq!(
        env_output.status.code(),
        Some(0),
        "exit code: {}",
        output_text(&env_output.stderr)
    );
    assert_eq!(
        call_args(&env_case.calls()[0])[3],
        "ovh",
        "backend from MVM_BACKEND"
    );
}

/// A refused recipe step prints the guest driver error line and exits one.
#[test]
fn prepare_refusal_prints_guest_driver_error() {
    let case: CliCase = CliCase::new("cli-prepare-refused-");
    case.write_answers("{\"mvm\":{},\"node\":[{\"status\":5}],\"tar\":[]}");
    let log_dir: String = case.log_dir().to_string_lossy().into_owned();
    let output: Output = case.run(
        &[
            "prepare",
            "--backend",
            "libvirt",
            "--name",
            "guest-a",
            "--log-dir",
            log_dir.as_str(),
        ],
        &[],
    );
    assert_eq!(output.status.code(), Some(1), "exit code");
    assert_eq!(
        output_text(&output.stderr),
        "GuestDriverError: the guest recipe's prepare step exited 5\n",
        "stderr"
    );
    assert_eq!(case.calls().len(), 1, "one recipe call");
}

/// A refused create in `all` prints its reporter line before the step error.
#[test]
fn all_create_refusal_prints_reporter_line_and_error() {
    let case: CliCase = CliCase::new("cli-all-create-refused-");
    case.write_answers("{\"mvm\":{},\"node\":[{\"status\":4}],\"tar\":[]}");
    let log_dir: String = case.log_dir().to_string_lossy().into_owned();
    let output: Output = case.run(
        &[
            "all",
            "--backend",
            "libvirt",
            "--name",
            "guest-a",
            "--log-dir",
            log_dir.as_str(),
        ],
        &[],
    );
    assert_eq!(output.status.code(), Some(1), "exit code");
    assert_eq!(
        output_text(&output.stderr),
        concat!(
            "git-policy settling-command guest: no guest was destroyed, because this run did not create 'guest-a'\n",
            "GuestDriverError: the guest recipe's create step exited 4\n"
        ),
        "stderr"
    );
    assert_eq!(case.calls().len(), 1, "only create ran");
    assert_eq!(call_args(&case.calls()[0])[1], "create", "create step word");
}

/// Missing and unknown backend errors refuse before creating any folder.
#[test]
fn backend_errors_refuse_before_any_folder_or_call() {
    let no_backend: CliCase = CliCase::new("cli-no-backend-");
    no_backend.write_answers(empty_answers());
    let no_backend_output: Output = no_backend.run(&[], &[]);
    assert_eq!(no_backend_output.status.code(), Some(1), "exit code");
    assert_eq!(
        output_text(&no_backend_output.stderr),
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, auto, and MVM_BACKEND or --backend must name one of those\n",
        "missing backend stderr"
    );
    assert!(no_backend.calls().is_empty(), "no program was started");
    let unknown: CliCase = CliCase::new("cli-unknown-backend-");
    unknown.write_answers(empty_answers());
    let log_dir: String = unknown.log_dir().to_string_lossy().into_owned();
    let unknown_output: Output = unknown.run(
        &[
            "create",
            "--backend",
            "hetzner",
            "--name",
            "guest-a",
            "--log-dir",
            log_dir.as_str(),
        ],
        &[],
    );
    assert_eq!(unknown_output.status.code(), Some(1), "exit code");
    assert_eq!(
        output_text(&unknown_output.stderr),
        "Error: unknown backend 'hetzner': a guest driver drives libvirt, beam, ovh, gcloud, auto, and MVM_BACKEND or --backend must name one of those\n",
        "unknown backend stderr"
    );
    assert!(!unknown.log_dir().exists(), "no log folder was made");
    assert!(unknown.calls().is_empty(), "no program was started");
}

/// An unknown step refuses before making the log folder.
#[test]
fn unknown_step_refuses_before_making_the_log_folder() {
    let case: CliCase = CliCase::new("cli-unknown-step-");
    case.write_answers(empty_answers());
    let log_dir: String = case.log_dir().to_string_lossy().into_owned();
    let output: Output = case.run(
        &[
            "bogus",
            "--backend",
            "libvirt",
            "--log-dir",
            log_dir.as_str(),
        ],
        &[],
    );
    assert_eq!(output.status.code(), Some(1), "exit code");
    assert_eq!(
        output_text(&output.stderr),
        "GuestDriverError: unknown step 'bogus'; use create, prepare, run, destroy, all\n",
        "stderr"
    );
    assert!(!case.log_dir().exists(), "no log folder was made");
    assert!(case.calls().is_empty(), "no program was started");
}

/// Clap rejects unknown flags,
/// missing values and extra positional words.
#[test]
fn clap_rejects_malformed_command_lines_before_work() {
    let case: CliCase = CliCase::new("cli-clap-refused-");
    case.write_answers(empty_answers());
    let log_dir: String = case.log_dir().to_string_lossy().into_owned();
    let unknown_flag: Output = case.run(
        &[
            "run",
            "--backend",
            "libvirt",
            "--log-dir",
            log_dir.as_str(),
            "--no-such-flag",
        ],
        &[],
    );
    assert_eq!(
        unknown_flag.status.code(),
        Some(2),
        "unknown flag exit code"
    );
    assert!(
        output_text(&unknown_flag.stderr).contains("--no-such-flag"),
        "names unknown flag"
    );
    let missing_value: Output = case.run(&["run", "--backend", "libvirt", "--name"], &[]);
    assert_eq!(
        missing_value.status.code(),
        Some(2),
        "missing value exit code"
    );
    assert!(
        output_text(&missing_value.stderr).contains("--name"),
        "names missing value flag"
    );
    let extra_word: Output = case.run(
        &[
            "run",
            "extra",
            "--backend",
            "libvirt",
            "--log-dir",
            log_dir.as_str(),
        ],
        &[],
    );
    assert_eq!(
        extra_word.status.code(),
        Some(2),
        "extra positional exit code"
    );
    assert!(
        output_text(&extra_word.stderr).contains("extra"),
        "names extra word"
    );
    assert!(!case.log_dir().exists(), "no log folder was made");
    assert!(case.calls().is_empty(), "no program was started");
}
