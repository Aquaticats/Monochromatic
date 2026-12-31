//! Compare fixture constants,
//! scripts and probe log cases with the capture.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::execution_backend_words_of;
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackendKind,
    guest_backend_of,
};
use git_policy_cli_container_tests::guest_script_script_text::{
    GuestNameCheck,
    detached_script_files,
};
use git_policy_cli_e2e::check_guest_start_probe_fixture::{
    ACCOUNT,
    ARM_TIMEOUT_MILLISECONDS,
    BUILD_FINISH_MARGIN_MILLISECONDS,
    BUILD_LOG,
    CHECKOUT,
    CONFIGURATION,
    CRATE_BUILD_TIMEOUT_MILLISECONDS,
    CRATE_DIRECTORY,
    DEFAULT_GUEST_NAME,
    GREEN_LOG,
    GREEN_MARKERS,
    GuestBuildEnd,
    HANDLER,
    LONG_ARM_TIMEOUT_MILLISECONDS,
    NO_CONFIGURATION_LOG,
    NO_CONFIGURATION_MARKERS,
    OPEN_ZFS_PATH,
    OPEN_ZFS_PREFIX,
    POOL,
    POOL_IMAGE,
    POOL_IMAGE_SIZE,
    PROBE_DATASET,
    PROBE_ENCRYPTED,
    PROBE_KEY_FILE,
    RAISED_DEADLINE_HANDLER,
    RECORD,
    RECORD_LINE_ASSERTION,
    TAIL_LINE_COUNT,
    green_markers,
    guest_build_end_of,
    log_tail_of,
    no_configuration_markers,
    owned_markers,
};
use git_policy_cli_e2e::check_guest_start_probe_scripts_base::{
    probe_dataset_script,
    probe_script,
    record_line_assertion,
    red_script,
};
use git_policy_cli_e2e::check_guest_start_probe_scripts_build::crate_build_script;
use git_policy_cli_e2e::check_guest_start_probe_scripts_green::green_script;
use git_policy_cli_e2e::check_guest_start_probe_scripts_keys::{
    m1_key_script,
    m1_read_write_script,
};
use git_policy_cli_e2e::check_guest_start_probe_scripts_kill::m3_kill_script;
use git_policy_cli_e2e::check_guest_start_probe_scripts_no_configuration::no_configuration_script;
use git_policy_cli_e2e::check_guest_start_probe_scripts_refusals::{
    gate_skip_script,
    m9_busy_script,
};
use git_policy_cli_e2e::check_guest_start_probe_scripts_scan::m7_scan_script;
use git_policy_cli_e2e::check_guest_start_probe_scripts_table::m2_controls_script;
use git_policy_cli_e2e::check_guest_start_probe_scripts_timings::{
    timings_boot_first_script,
    timings_script,
};
use serde_json::{
    Map,
    Value,
};
use std::collections::BTreeMap;

const FIXTURE_CONSTANTS_JSON: &str =
    include_str!("../fixtures/guest-start-probe/fixture-constants.json");
const SCRIPTS_JSON: &str = include_str!("../fixtures/guest-start-probe/scripts.json");
const PROBE_FIXTURE_CASES_JSON: &str =
    include_str!("../fixtures/guest-start-probe/probe-fixture-cases.json");

/// A JSON string value.
fn text(value: &str) -> Value {
    return Value::String(value.to_owned());
}

/// A JSON array of borrowed strings.
fn texts(values: &[&str]) -> Value {
    return Value::Array(values.iter().map(|value| return text(value)).collect());
}

/// Convert one guest build end into the captured JSON shape.
fn build_end_value(end: GuestBuildEnd) -> Value {
    let mut map: Map<String, Value> = Map::new();
    match end {
        GuestBuildEnd::Ended => {
            map.insert(String::from("failed"), Value::Bool(false));
        }
        GuestBuildEnd::Failed {
            status,
            tail,
        } => {
            map.insert(String::from("failed"), Value::Bool(true));
            map.insert(String::from("status"), Value::String(status));
            map.insert(
                String::from("tail"),
                Value::Array(tail.into_iter().map(Value::String).collect()),
            );
        }
    }
    return Value::Object(map);
}

#[test]
fn fixture_constants_match_capture() {
    let mut map: Map<String, Value> = Map::new();
    map.insert(String::from("crateDirectory"), text(CRATE_DIRECTORY));
    map.insert(String::from("handler"), text(HANDLER));
    map.insert(
        String::from("raisedDeadlineHandler"),
        text(RAISED_DEADLINE_HANDLER),
    );
    map.insert(String::from("record"), text(RECORD));
    map.insert(String::from("probeDataset"), text(PROBE_DATASET));
    map.insert(String::from("probeEncrypted"), text(PROBE_ENCRYPTED));
    map.insert(String::from("probeKeyFile"), text(PROBE_KEY_FILE));
    map.insert(String::from("pool"), text(POOL));
    map.insert(String::from("poolImage"), text(POOL_IMAGE));
    map.insert(String::from("poolImageSize"), text(POOL_IMAGE_SIZE));
    map.insert(String::from("configuration"), text(CONFIGURATION));
    map.insert(String::from("account"), text(ACCOUNT));
    map.insert(String::from("checkout"), text(CHECKOUT));
    map.insert(String::from("openZfsPrefix"), text(OPEN_ZFS_PREFIX));
    map.insert(String::from("openZfsPath"), text(OPEN_ZFS_PATH));
    map.insert(
        String::from("crateBuildTimeoutMilliseconds"),
        Value::from(CRATE_BUILD_TIMEOUT_MILLISECONDS),
    );
    map.insert(
        String::from("buildFinishMarginMilliseconds"),
        Value::from(BUILD_FINISH_MARGIN_MILLISECONDS),
    );
    map.insert(String::from("tailLineCount"), Value::from(TAIL_LINE_COUNT));
    map.insert(
        String::from("armTimeoutMilliseconds"),
        Value::from(ARM_TIMEOUT_MILLISECONDS),
    );
    map.insert(
        String::from("longArmTimeoutMilliseconds"),
        Value::from(LONG_ARM_TIMEOUT_MILLISECONDS),
    );
    map.insert(String::from("greenMarkers"), texts(&GREEN_MARKERS));
    map.insert(
        String::from("noConfigurationMarkers"),
        texts(&NO_CONFIGURATION_MARKERS),
    );
    map.insert(
        String::from("recordLineAssertion"),
        Value::Array(
            record_line_assertion()
                .into_iter()
                .map(Value::String)
                .collect(),
        ),
    );
    map.insert(String::from("greenLog"), text(GREEN_LOG));
    map.insert(
        String::from("noConfigurationLog"),
        text(NO_CONFIGURATION_LOG),
    );
    let captured: Value =
        serde_json::from_str(FIXTURE_CONSTANTS_JSON).expect("captured constants parse");
    assert_eq!(Value::Object(map), captured);
}

#[test]
fn script_texts_match_capture() {
    let captured: Value = serde_json::from_str(SCRIPTS_JSON).expect("scripts capture parses");
    assert_eq!(
        captured["probeScriptEmpty"],
        text(probe_script(&[]).as_str())
    );
    let lines: Vec<String> = vec![String::from("echo one"), String::from("echo two")];
    assert_eq!(
        captured["probeScriptLines"],
        text(probe_script(&lines).as_str())
    );
    assert_eq!(
        captured["recordLineAssertion"],
        text(record_line_assertion().join("\n").as_str())
    );
    let backend = guest_backend_of(GuestBackendKind::Libvirt);
    let words = execution_backend_words_of(&backend);
    let files = detached_script_files(
        DEFAULT_GUEST_NAME,
        crate_build_script().as_str(),
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MILLISECONDS,
        GuestNameCheck::Launcher,
        &words,
    );
    assert_eq!(captured["buildStep"], text(files.step.as_str()));
    assert_eq!(captured["buildLaunch"], text(files.launch.as_str()));
    let mut expected: BTreeMap<String, String> = BTreeMap::new();
    for name in ["direct-red-success", "direct-red-nonzero"] {
        expected.insert(String::from(name), red_script());
    }
    expected.insert(
        String::from("direct-probe-dataset-success"),
        probe_dataset_script(),
    );
    for name in ["direct-green-success", "direct-green-nonzero"] {
        expected.insert(String::from(name), green_script());
    }
    expected.insert(
        String::from("direct-no-configuration-success"),
        no_configuration_script(),
    );
    expected.insert(String::from("direct-m1-key-success"), m1_key_script());
    expected.insert(
        String::from("direct-m1-read-write-success"),
        m1_read_write_script(),
    );
    expected.insert(
        String::from("direct-m2-controls-success"),
        m2_controls_script(),
    );
    expected.insert(String::from("direct-m3-kill-success"), m3_kill_script());
    expected.insert(String::from("direct-m7-scan-success"), m7_scan_script());
    expected.insert(String::from("direct-m9-busy-success"), m9_busy_script());
    expected.insert(String::from("direct-gate-skip-success"), gate_skip_script());
    expected.insert(String::from("direct-timings-success"), timings_script());
    for name in [
        "direct-timings-boot-first-success",
        "direct-timings-boot-first-two-polls",
    ] {
        expected.insert(String::from(name), timings_boot_first_script());
    }
    let actual: BTreeMap<String, String> =
        serde_json::from_value(captured["armScripts"].clone()).expect("captured arm scripts parse");
    assert_eq!(actual, expected);
}

#[test]
fn probe_fixture_cases_match_capture() {
    let captured: Vec<Value> =
        serde_json::from_str(PROBE_FIXTURE_CASES_JSON).expect("probe cases parse");
    assert!(!captured.is_empty());
    for entry in captured {
        let operation: &str = entry["operation"].as_str().expect("operation is text");
        let input: &str = entry["text"].as_str().expect("text is text");
        let actual: Value = match operation {
            "logTailOf" => {
                Value::Array(log_tail_of(input).into_iter().map(Value::String).collect())
            }
            "guestBuildEndOf" => build_end_value(guest_build_end_of(input)),
            _ => panic!("unknown probe fixture operation {operation}"),
        };
        assert_eq!(
            actual, entry["result"],
            "result of {operation} on {input:?}"
        );
    }
    assert_eq!(owned_markers(&GREEN_MARKERS), green_markers());
    assert_eq!(
        owned_markers(&NO_CONFIGURATION_MARKERS),
        no_configuration_markers()
    );
    assert_eq!(
        record_line_assertion(),
        owned_markers(&RECORD_LINE_ASSERTION)
    );
}
