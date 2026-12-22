//! What:
//!  Runs one captured checkout boot case through the Rust driver.
//! Why:
//!  The corpus pins calls,
//!  log files,
//!  guest shared entries,
//!  printed lines and refusals.

use super::check_guest_checkout_boot_fixture_support::{
    fresh_case,
    materialize_text_value,
    normalize_text,
    object_of,
    string_list,
    tiny_package_root,
    tree_of,
};
use super::check_guest_checkout_boot_runner_support::RecordingRunner;
use super::check_guest_checkout_boot_scenario_support::environment_map;
use git_policy_cli_e2e::check_guest_checkout_boot_driver::{
    CheckoutBootDriverConfig,
    run_driver,
};
use git_policy_cli_e2e::check_guest_checkout_boot_options::parse_options_with_defaults;
use git_policy_cli_e2e::check_guest_checkout_boot_reporter::RecordingCheckoutBootReporter;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

/// Run one captured case and compare every recorded field.
pub fn run_cli_case(case: &Value) {
    let name: String = case["name"].as_str().expect("case name").to_owned();
    let input: &Value = &case["input"];
    let expected: &Value = &case["expected"];
    let scratch: tempfile::TempDir = fresh_case(name.as_str());
    let case_root: PathBuf = scratch.path().to_path_buf();
    fs::create_dir_all(case_root.join("home").as_path()).expect("home folder");
    let argv: Vec<String> = string_list(&input["argv"])
        .iter()
        .map(|word| return materialize_text_value(word.as_str(), case_root.as_path()))
        .collect();
    let raw_environment: std::collections::BTreeMap<String, String> =
        environment_map(input);
    let environment: std::collections::BTreeMap<String, String> = raw_environment
        .iter()
        .map(|(key, value)| {
            return (
                key.clone(),
                materialize_text_value(value.as_str(), case_root.as_path()),
            );
        })
        .collect();
    let mut runner: RecordingRunner = RecordingRunner::new(case_root.clone(), environment.clone());
    let mut reporter: RecordingCheckoutBootReporter = RecordingCheckoutBootReporter::default();
    let package_root: PathBuf = tiny_package_root(case_root.as_path());
    let default_log_dir: String = materialize_text_value(
        "<case>/package/git-policy/cli/target/step19-guest-logs",
        case_root.as_path(),
    );
    let config: CheckoutBootDriverConfig = CheckoutBootDriverConfig {
        default_name: String::from("zfs-step19-arms"),
        default_log_dir: default_log_dir.clone(),
        package_root,
        process_home: case_root.join("home").to_string_lossy().into_owned(),
        environment: environment.clone(),
    };
    let outcome = run_driver(argv.as_slice(), &config, &mut runner, &mut reporter);
    let actual_result: Value = match &outcome {
        Ok(()) => object_of(vec![("ok", Value::Bool(true))]),
        Err(error) => object_of(vec![
            ("ok", Value::Bool(false)),
            ("name", Value::String(error.name().to_owned())),
            (
                "message",
                Value::String(normalize_text(error.message(), case_root.as_path())),
            ),
        ]),
    };
    assert_eq!(actual_result, expected["result"], "{name} result");
    assert_eq!(Value::Array(runner.calls.clone()), expected["calls"], "{name} calls");
    let mut stdout_lines: Vec<String> = reporter.stdout_lines.clone();
    if !runner.visible_stdout.is_empty() {
        stdout_lines.insert(0, runner.visible_stdout.clone());
    }
    let actual_stdout: String = normalize_text(
        if stdout_lines.is_empty() {
            String::new()
        } else {
            format!("{}\n", stdout_lines.join("\n"))
        }
        .as_str(),
        case_root.as_path(),
    );
    let mut stderr_text: String = runner.visible_stderr.clone();
    if !reporter.stderr_lines.is_empty() {
        stderr_text.push_str(format!("{}\n", reporter.stderr_lines.join("\n")).as_str());
    }
    let normalized_stderr: String = normalize_text(stderr_text.as_str(), case_root.as_path());
    assert_eq!(
        Value::String(actual_stdout),
        expected["stdout"],
        "{name} stdout"
    );
    assert_eq!(
        Value::String(normalized_stderr),
        expected["stderr"],
        "{name} stderr"
    );
    let options = parse_options_with_defaults(
        argv.as_slice(),
        "zfs-step19-arms",
        default_log_dir.as_str(),
    );
    let log_dir: PathBuf = PathBuf::from(options.log_dir.as_str());
    let actual_log_dir: Value = tree_of(log_dir.as_path(), case_root.as_path(), true, true);
    assert_eq!(actual_log_dir, expected["logDir"], "{name} logDir");
    let shared: PathBuf = case_root.join("guest-state/shared");
    let actual_shared: Value = tree_of(shared.as_path(), case_root.as_path(), false, false);
    assert_eq!(actual_shared, expected["guestShared"], "{name} guestShared");
}
