//! Sidecar tests for the captured gate-limit fixture.

use super::*;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::{
    DISK_WEIGHT_OFF,
    DISK_WEIGHT_SWITCH,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;

const MISSING_CGROUP_ROOT: &str = "/nonexistent-fixture-cgroup-root-for-container-limit-vector";

fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/container-image");
}

fn read_fixture_json(path: &str) -> Value {
    let full_path: PathBuf = fixture_root().join(path);
    let bytes: Vec<u8> = std::fs::read(&full_path).expect("fixture file is readable");
    return serde_json::from_slice(&bytes).expect("fixture file is valid JSON");
}

fn json_string_list(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("value is a list");
    let mut strings: Vec<String> = Vec::new();
    for item in items {
        strings.push(item.as_str().expect("list item is a string").to_string());
    }
    return strings;
}

fn limits_from_json(value: &Value) -> ContainerLimits {
    return ContainerLimits {
        memory: value["memory"]
            .as_str()
            .expect("memory is a string")
            .to_string(),
        cpus: value["cpus"].as_f64().expect("cpus is a number"),
        pids_limit: value["pidsLimit"].as_u64().expect("pids limit is a number"),
    };
}

fn assert_limits_equal(
    actual: &ContainerLimits,
    expected: &Value,
    case_name: &str,
) {
    assert_eq!(
        actual.memory,
        expected["memory"].as_str().expect("memory is a string"),
        "{case_name}"
    );
    assert_eq!(
        actual.cpus,
        expected["cpus"].as_f64().expect("cpus is a number"),
        "{case_name}"
    );
    assert_eq!(
        actual.pids_limit,
        expected["pidsLimit"]
            .as_u64()
            .expect("pids limit is a number"),
        "{case_name}"
    );
}

#[test]
fn gate_limit_constants_and_functions_match_the_fixture() {
    let fixture: Value = read_fixture_json("limits/gate-limits.json");
    let constants: &Value = &fixture["constants"];
    assert_eq!(
        constants["gateContainerCpus"].as_u64(),
        Some(GATE_CONTAINER_CPUS as u64)
    );
    assert_eq!(
        constants["gateBuildMemory"].as_str(),
        Some(GATE_BUILD_MEMORY)
    );
    assert_eq!(
        constants["gateClippyMemory"].as_str(),
        Some(GATE_CLIPPY_MEMORY)
    );
    assert_eq!(
        constants["gateSuiteMemory"].as_str(),
        Some(GATE_SUITE_MEMORY)
    );
    assert_eq!(
        constants["processesPerTestThread"].as_u64(),
        Some(PROCESSES_PER_TEST_THREAD)
    );
    assert_eq!(
        json_string_list(&constants["gateContainerLimitOptions"]),
        GATE_CONTAINER_LIMIT_OPTIONS
    );
    assert_limits_equal(
        &gate_container_limits(),
        &constants["gateContainerLimits"],
        "gateContainerLimits",
    );

    let process_cases: &Vec<Value> = fixture["processesForTestThreads"]
        .as_array()
        .expect("process cases are a list");
    for item in process_cases {
        let input: f64 = item["input"].as_f64().expect("input is a number");
        let expected: u64 = item["output"].as_u64().expect("output is a number");
        assert_eq!(processes_for_test_threads(input), expected);
    }

    let limits_from_cases: &Vec<Value> = fixture["gateLimitsFrom"]
        .as_array()
        .expect("gateLimitsFrom cases are a list");
    for test_case in limits_from_cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let given: ContainerLimits = limits_from_json(&test_case["input"]["given"]);
        let flag_strings: Vec<String> = json_string_list(&test_case["input"]["givenFlags"]);
        let mut flags: Vec<ContainerLimitFlag> = Vec::new();
        for flag_text in &flag_strings {
            flags.push(
                ContainerLimitFlag::from_argument(flag_text).expect("fixture flag is a limit flag"),
            );
        }
        let actual: GateLimits = gate_limits_from(&given, &flags);
        let outcome: &Value = &test_case["outcome"];
        assert_limits_equal(&actual.limits, &outcome["limits"], name);
        assert_limits_equal(&actual.clippy_limits, &outcome["clippyLimits"], name);
        assert_limits_equal(&actual.build_limits, &outcome["buildLimits"], name);
        let expected_raised: Option<&str> = outcome["raised"].as_str();
        match expected_raised {
            Some(sentence) => {
                assert_eq!(actual.raised.as_deref(), Some(sentence), "{name}");
            }
            None => assert_eq!(actual.raised, None, "{name}"),
        }
    }

    let line_cases: &Vec<Value> = fixture["buildMemoryLine"]
        .as_array()
        .expect("buildMemoryLine cases are a list");
    for test_case in line_cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let limits: ContainerLimits = limits_from_json(&input["limits"]);
        let clippy_limits: ContainerLimits = limits_from_json(&input["clippyLimits"]);
        let build_limits: ContainerLimits = limits_from_json(&input["buildLimits"]);
        assert_eq!(
            build_memory_line(&limits, &clippy_limits, &build_limits),
            test_case["output"]
                .as_str()
                .expect("expected line is a string"),
            "{name}"
        );
    }

    let bounds_input: &Value = &fixture["gateContainerBounds"]["input"];
    let shared: Vec<String> = json_string_list(&bounds_input["shared"]);
    let limits: ContainerLimits = limits_from_json(&bounds_input["limits"]);
    let clippy_limits: ContainerLimits = limits_from_json(&bounds_input["clippyLimits"]);
    let wrapper_environment: BTreeMap<String, String> = BTreeMap::from([(
        String::from(DISK_WEIGHT_SWITCH),
        String::from(DISK_WEIGHT_OFF),
    )]);
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: Some(&wrapper_environment),
        control_group_root: Some(Path::new(MISSING_CGROUP_ROOT)),
        user_id: Some(1000),
        rootful: None,
        stderr: None,
    };
    let bounds: GateContainerBounds =
        gate_container_bounds(&shared, &limits, &clippy_limits, &mut options);
    let expected_bounds: &Value = &fixture["gateContainerBounds"]["output"];
    assert_eq!(bounds.suite, json_string_list(&expected_bounds["suite"]));
    assert_eq!(bounds.clippy, json_string_list(&expected_bounds["clippy"]));
}

#[test]
fn suite_memory_grows_with_test_threads_above_four() {
    assert_eq!(gate_suite_memory_for_test_threads(0.5), GATE_SUITE_MEMORY);
    assert_eq!(gate_suite_memory_for_test_threads(4.0), GATE_SUITE_MEMORY);
    assert_eq!(gate_suite_memory_for_test_threads(8.0), "8g");
    let given: ContainerLimits = ContainerLimits {
        memory: String::from("2g"),
        cpus: 8.0,
        pids_limit: 512,
    };
    let actual: GateLimits = gate_limits_from(&given, &[]);
    assert_eq!(actual.limits.memory, "8g");
    assert_eq!(actual.limits.cpus, 8.0);
    assert_eq!(actual.limits.pids_limit, 2048);
    assert_eq!(actual.clippy_limits.memory, GATE_CLIPPY_MEMORY);
    assert_eq!(actual.build_limits.memory, GATE_BUILD_MEMORY);
}
