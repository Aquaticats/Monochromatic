//! Corpus and term controls for the ported ZFS doctor guest driver.

use monochromatic_empty_home as _;

mod check_guest_doctor_support;

use check_guest_doctor_support as support;
use git_policy_cli_container_tests::guest_options_backend::GuestBackendKind;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_e2e::check_guest_doctor_constants::{
    GREEN_MARKERS,
    in_doctor_mounts,
};
use git_policy_cli_e2e::check_guest_doctor_options::{
    check_guest_doctor_backend,
    default_check_guest_doctor_log_directory,
    read_check_guest_doctor_options,
    unknown_check_guest_doctor_step_message,
};
use serde_json::Value;
use std::path::Path;

/// Return one corpus case by name.
fn named_case(
    document: &Value,
    name: &str,
) -> Value {
    for test_case in support::cases(document) {
        if test_case["input"]["name"].as_str() == Some(name) {
            return test_case.clone();
        }
    }
    panic!("the corpus holds case {name}");
}

/// Replay every committed reference case through the library.
#[test]
fn reference_corpus_cases_match_the_ported_driver_record() {
    let document: Value = support::corpus();
    let case_list: &Vec<Value> = support::cases(&document);
    assert!(!case_list.is_empty(), "the reference corpus holds cases");
    let mut rejections: usize = 0;
    for test_case in case_list {
        let case_name: &str = support::field(&test_case["input"], "name");
        if test_case["expected"]["exitStatus"].as_i64() != Some(0) {
            rejections = rejections.saturating_add(1);
        }
        let actual: Value = if case_name == "prepare-recipe-failure-with-output" {
            // A visible recipe child inherits the process streams; the built binary
            // captures them on its own pipes, while the shared library runner inherits.
            support::replay::replay_case_through_binary(test_case)
        } else {
            support::replay::replay_case(test_case)
        };
        let actual_text: String =
            serde_json::to_string_pretty(&actual).expect("actual record serializes");
        assert_eq!(
            actual, test_case["expected"],
            "case {case_name}\n{actual_text}"
        );
    }
    assert!(rejections > 0, "the corpus includes rejection cases");
}

/// Check the exported private mount wrapper and required marker lines.
#[test]
fn constants_match_the_typescript_exported_values() {
    let document: Value = support::constants();
    assert_eq!(
        document["inDoctorMounts"].as_str(),
        Some(in_doctor_mounts().as_str())
    );
    let markers: Vec<String> = support::string_list(&document["greenMarkers"]);
    let expected: Vec<String> = GREEN_MARKERS
        .iter()
        .map(|marker| return (*marker).to_owned())
        .collect();
    assert_eq!(markers, expected);
}

/// Check option scanning,
/// defaults,
/// backend resolution and step refusals.
#[test]
fn options_and_step_terms_match_typescript() {
    let cli_package: &Path = Path::new("/repo/package/git-policy/cli");
    let default_log_dir: String = default_check_guest_doctor_log_directory(cli_package);
    assert_eq!(
        default_log_dir,
        "/repo/package/git-policy/cli/target/doctor-route-guest-logs"
    );
    let read = |words: &[&str]| -> GuestDriverOptions {
        let argv: Vec<String> = words.iter().map(|word| return (*word).to_owned()).collect();
        return read_check_guest_doctor_options(
            argv.as_slice(),
            "git-policy-doctor-route",
            default_log_dir.as_str(),
        );
    };
    let defaults: GuestDriverOptions = read(&["run"]);
    assert_eq!(defaults.step, "run");
    assert_eq!(defaults.name, "git-policy-doctor-route");
    assert_eq!(defaults.log_dir, default_log_dir);
    assert!(!defaults.keep_guest);
    let named: GuestDriverOptions = read(&[
        "prepare",
        "--name",
        "issue-6360-guest",
        "--log-dir",
        "/tmp/guest-logs",
    ]);
    assert_eq!(named.name, "issue-6360-guest");
    assert_eq!(named.log_dir, "/tmp/guest-logs");
    assert_eq!(read(&["run", "--name"]).name, "git-policy-doctor-route");
    let empty_values: GuestDriverOptions = read(&["run", "--name", "", "--log-dir", ""]);
    assert_eq!(empty_values.name, "");
    assert_eq!(empty_values.log_dir, "");
    let any_order: GuestDriverOptions =
        read(&["all", "--log-dir", "/logs", "--name", "named-guest"]);
    assert_eq!(any_order.name, "named-guest");
    assert_eq!(any_order.log_dir, "/logs");
    assert!(read(&["all", "--keep-guest"]).keep_guest);
    let ignored: GuestDriverOptions = read(&["run", "--unknown", "its-word"]);
    assert_eq!(ignored.step, "run");
    assert_eq!(ignored.name, "git-policy-doctor-route");
    let flag_first: GuestDriverOptions = read(&["--name", "named-guest", "run"]);
    assert_eq!(flag_first.step, "--name");
    assert_eq!(flag_first.name, "git-policy-doctor-route");
    let first_wins: GuestDriverOptions =
        read(&["run", "--name", "first-guest", "--name", "second-guest"]);
    assert_eq!(first_wins.name, "first-guest");
    assert_eq!(read(&[]).step, "");
    let no_args: Vec<String> = Vec::new();
    let from_environment = check_guest_doctor_backend(no_args.as_slice(), Some("ovh"))
        .expect("the environment names a backend");
    assert_eq!(from_environment.kind, GuestBackendKind::Ovh);
    let with_flag: Vec<String> = ["create", "--backend", "libvirt"]
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    let explicit: git_policy_cli_container_tests::guest_options_backend::GuestBackend =
        check_guest_doctor_backend(with_flag.as_slice(), Some("ovh"))
            .expect("the flag names a backend");
    assert_eq!(explicit.kind, GuestBackendKind::Libvirt);
    let missing =
        check_guest_doctor_backend(no_args.as_slice(), None).expect_err("no backend refuses");
    assert_eq!(missing.name(), "Error");
    assert_eq!(
        missing.message(),
        "no backend named: a guest driver drives libvirt, beam, ovh, gcloud, auto, and MVM_BACKEND or --backend must name one of those"
    );
    let unknown = check_guest_doctor_backend(no_args.as_slice(), Some("hetzner"))
        .expect_err("an unknown backend refuses");
    assert_eq!(
        unknown.message(),
        "unknown backend 'hetzner': a guest driver drives libvirt, beam, ovh, gcloud, auto, and MVM_BACKEND or --backend must name one of those"
    );
    assert_eq!(
        unknown_check_guest_doctor_step_message("frobnicate"),
        "unknown step frobnicate; give create, prepare, build, arm, destroy or all"
    );
}

/// Check one captured case through the built executable from this crate too.
#[test]
fn reference_corpus_case_replays_through_the_built_executable() {
    let document: Value = support::corpus();
    let test_case: Value = named_case(&document, "destroy-keep-guest-default-name");
    let actual: Value = support::replay::replay_case_through_binary(&test_case);
    assert_eq!(actual, test_case["expected"]);
}

/// Check the corpus holds the named TS test terms as distinct cases.
#[test]
fn corpus_covers_the_named_typescript_test_terms() {
    let document: Value = support::corpus();
    for name in [
        "create-listing-unreadable-provider-500",
        "create-listing-unreadable-empty",
        "create-listing-listed",
        "create-listing-other",
        "create-check-home",
        "destroy-keep-guest-default-name",
        "destroy-keep-guest-first-name-wins",
        "destroy-keep-guest-last-word-flag",
        "destroy-keep-guest-empty-name",
        "build-replaces-stale-snapshot",
        "arm-missing-markers",
        "arm-skip-line",
        "all-create-listed",
        "all-work-failure-destroy-failure",
    ] {
        let test_case: Value = named_case(&document, name);
        assert_eq!(test_case["input"]["name"].as_str(), Some(name));
    }
}
