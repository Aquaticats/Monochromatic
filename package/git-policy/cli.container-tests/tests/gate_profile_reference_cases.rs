//! What:
//!  Rust reference tests for the captured gate syscall profile corpus and TypeScript unit cases.
//! Why:
//!  The captured fixture cases and each named TypeScript unit test must keep passing against the Rust port,
//!  including rejected inputs and every printed refusal.

use monochromatic_empty_home as _;

mod gate_profile_support;

use gate_profile_support::gate_profile_podman_command_cases;
use gate_profile_support::read_fixture_text;
use gate_profile_support::run_all_fixture_cases;
use gate_profile_support::strings;
use git_policy_cli_container_tests::gate_profile_constants::STATMOUNT_ALLOWED_VARIABLE;
use git_policy_cli_container_tests::gate_profile_constants::THE_CALLS_AS_ONE_LINE_NAMES_THEM;
use git_policy_cli_container_tests::gate_profile_constants::THE_CALLS_THE_MOUNT_SWEEP_ASKS;
use git_policy_cli_container_tests::gate_profile_derivation::derived_seccomp_profile;
use git_policy_cli_container_tests::gate_profile_error::GateProfileError;
use serde_json::Value;

/// Replay every captured fixture case against the Rust port.
///
/// What:
///     runs all pure and container profile cases from `fixtures/gate-syscall-profile/cases.json`.
/// Why:
#[test]
fn captured_fixture_cases_match() {
    run_all_fixture_cases();
}

/// TypeScript test:
/// adds statmount and listmount to the unconditional rule that names mount.
#[test]
fn ts_adds_statmount_and_listmount_to_the_unconditional_rule_that_names_mount() {
    let host_text: String = read_fixture_text("profiles/host-seccomp.json");
    let derived = derived_seccomp_profile(host_text.as_str(), "/usr/share/containers/seccomp.json")
        .expect("host profile derives");
    let expected_added: Vec<String> = vec!["listmount".to_string(), "statmount".to_string()];
    assert_eq!(derived.added, expected_added);
    let parsed: Value =
        serde_json::from_str(derived.text.as_str()).expect("derived text parses as JSON");
    let syscalls: &Vec<Value> = parsed["syscalls"]
        .as_array()
        .expect("derived profile has syscalls");
    let mut allow_names: Option<Vec<String>> = None;
    for rule in syscalls {
        let action_allows: bool = rule["action"].as_str() == Some("SCMP_ACT_ALLOW");
        let names: Vec<String> = strings(&rule["names"]);
        let names_mount: bool = names.iter().any(|name| return name.as_str() == "mount");
        if action_allows && names_mount {
            allow_names = Some(names);
        }
    }
    let mut expected_names: Vec<String> = Vec::new();
    for name in [
        "listmount",
        "mknodat",
        "mount",
        "mount_setattr",
        "move_mount",
        "mprotect",
        "statmount",
    ] {
        expected_names.push(name.to_string());
    }
    assert_eq!(allow_names, Some(expected_names));
}

/// TypeScript test:
/// keeps the rule narrowed by a capability out of the derivation.
#[test]
fn ts_keeps_the_rule_narrowed_by_a_capability_out_of_the_derivation() {
    let host_text: String = read_fixture_text("profiles/host-seccomp.json");
    let derived = derived_seccomp_profile(host_text.as_str(), "/usr/share/containers/seccomp.json")
        .expect("host profile derives");
    let parsed: Value =
        serde_json::from_str(derived.text.as_str()).expect("derived text parses as JSON");
    let syscalls: &Vec<Value> = parsed["syscalls"]
        .as_array()
        .expect("derived profile has syscalls");
    let mut narrowed_names: Option<Vec<String>> = None;
    for rule in syscalls {
        if let Some(caps) = rule["includes"]["caps"].as_array() {
            let requires_perfmon: bool = caps
                .iter()
                .any(|cap| return cap.as_str() == Some("CAP_PERFMON"));
            if requires_perfmon {
                narrowed_names = Some(strings(&rule["names"]));
            }
        }
    }
    let expected_names: Vec<String> = vec!["perf_event_open".to_string()];
    assert_eq!(narrowed_names, Some(expected_names));
}

/// TypeScript test:
/// keeps every other fact of the host's profile,
/// including its default action.
#[test]
fn ts_keeps_every_other_fact_of_the_hosts_profile_including_its_default_action() {
    let host_text: String = read_fixture_text("profiles/host-seccomp.json");
    let derived = derived_seccomp_profile(host_text.as_str(), "/usr/share/containers/seccomp.json")
        .expect("host profile derives");
    let parsed: Value =
        serde_json::from_str(derived.text.as_str()).expect("derived text parses as JSON");
    assert_eq!(parsed["defaultAction"].as_str(), Some("SCMP_ACT_ERRNO"));
    assert_eq!(parsed["defaultErrnoRet"].as_i64(), Some(38));
}

/// TypeScript test:
/// leaves a profile that already allows both calls as the host wrote it.
#[test]
fn ts_leaves_a_profile_that_already_allows_both_calls_as_the_host_wrote_it() {
    let already_text: String = read_fixture_text("profiles/already-allows.json");
    let derived =
        derived_seccomp_profile(already_text.as_str(), "/usr/share/containers/seccomp.json")
            .expect("already-allowing host profile derives");
    assert!(derived.added.is_empty(), "no call is added");
    assert_eq!(derived.text, already_text);
}

/// TypeScript test:
/// refuses a profile whose rule naming mount would allow the calls only under a capability.
#[test]
fn ts_refuses_a_profile_whose_rule_naming_mount_would_allow_the_calls_only_under_a_capability() {
    let narrowed_text: String = read_fixture_text("profiles/narrowed-mount.json");
    let error: GateProfileError =
        derived_seccomp_profile(narrowed_text.as_str(), "/host/containers/seccomp.json")
            .expect_err("narrowed mount rule is refused");
    assert_eq!(error.name(), "NativeVerificationError");
    assert!(
        error.to_string().contains("/host/containers/seccomp.json"),
        "refusal names the file: {error}"
    );
}

/// TypeScript test:
/// refuses text that is not a profile,
/// naming the file it came from.
#[test]
fn ts_refuses_text_that_is_not_a_profile_naming_the_file_it_came_from() {
    let error: GateProfileError =
        derived_seccomp_profile("defaultAction: allow\n", "/host/containers/seccomp.json")
            .expect_err("non-JSON text is refused");
    assert_eq!(error.name(), "NativeVerificationError");
    assert!(
        error.to_string().contains("/host/containers/seccomp.json"),
        "refusal names the file: {error}"
    );
}

/// TypeScript test:
/// names the calls the sweep asks and the variable the controls read.
#[test]
fn ts_names_the_calls_the_sweep_asks_and_the_variable_the_controls_read() {
    assert_eq!(THE_CALLS_THE_MOUNT_SWEEP_ASKS, &["listmount", "statmount"]);
    assert_eq!(THE_CALLS_AS_ONE_LINE_NAMES_THEM, "listmount and statmount");
    assert_eq!(
        STATMOUNT_ALLOWED_VARIABLE,
        "CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS"
    );
}

/// Exercise the podman deadline,
/// capture-limit and signal refusal branches cheaply.
#[test]
fn podman_query_deadline_capture_limit_and_signal_refuse() {
    gate_profile_podman_command_cases::run_podman_command_negative_controls();
}
