//! Sidecar tests for the captured container-limit fixtures.

use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::*;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::{
    DiskWeightOptions,
    disk_weight_arguments,
};
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limit_options::{
    ParseContainerLimitOptionsInput,
    ParsedContainerLimitOptions,
    parse_container_limit_options,
};
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::*;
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

fn environment_from_json(value: Option<&Value>) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    let object = match value {
        Some(field) => field.as_object().expect("environment is an object"),
        None => return environment,
    };
    for (name, item) in object {
        environment.insert(
            name.clone(),
            item.as_str().expect("value is a string").to_string(),
        );
    }
    return environment;
}

fn disk_options_from_json<'options>(
    value: &'options Value,
    environment: &'options BTreeMap<String, String>,
) -> DiskWeightOptions<'options> {
    let control_group_root: Option<&Path> = match value.get("controlGroupRoot") {
        Some(field) => Some(Path::new(field.as_str().expect("root is a string"))),
        None => None,
    };
    let user_id: Option<u32> = value.get("userId").map(|field| -> u32 {
        return u32::try_from(field.as_u64().expect("user id is a number"))
            .expect("user id fits in u32");
    });
    let rootful: Option<bool> = value.get("rootful").map(|field| -> bool {
        return field.as_bool().expect("rootful is a boolean");
    });
    return DiskWeightOptions {
        environment: Some(environment),
        control_group_root,
        user_id,
        rootful,
        stderr: None,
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
fn parse_container_limit_options_matches_every_fixture_case() {
    let fixture: Value = read_fixture_json("limits/parser-cases.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let options: Vec<String> = json_string_list(&input["options"]);
        let valueless_flags: Vec<String> = match input.get("valuelessFlags") {
            Some(field) => json_string_list(field),
            None => Vec::new(),
        };
        let parsed_input: ParseContainerLimitOptionsInput<'_> = ParseContainerLimitOptionsInput {
            options: &options,
            accept_pids_limit: input["acceptPidsLimit"]
                .as_bool()
                .expect("acceptPidsLimit is a boolean"),
            valueless_flags: &valueless_flags,
        };
        let outcome: &Value = &test_case["outcome"];
        let expected_ok: bool = outcome["ok"].as_bool().expect("ok is a boolean");
        let actual = parse_container_limit_options(&parsed_input);
        if expected_ok {
            let parsed: ParsedContainerLimitOptions = match actual {
                Ok(value) => value,
                Err(error) => panic!("{name}: expected success, got {error}"),
            };
            assert_limits_equal(&parsed.limits, &outcome["result"]["limits"], name);
            assert_eq!(
                parsed.rest,
                json_string_list(&outcome["result"]["rest"]),
                "{name}"
            );
            let mut actual_flags: Vec<String> = Vec::new();
            for flag in &parsed.given_flags {
                actual_flags.push(flag.as_str().to_string());
            }
            assert_eq!(
                actual_flags,
                json_string_list(&outcome["result"]["givenFlags"]),
                "{name}"
            );
        } else {
            let error: CargoMutantsToolingError = match actual {
                Ok(value) => panic!("{name}: expected failure, got {value:?}"),
                Err(caught) => caught,
            };
            assert_eq!(
                Some(error.name()),
                outcome["error"]["name"].as_str(),
                "{name}"
            );
            assert_eq!(
                error.to_string(),
                outcome["error"]["message"]
                    .as_str()
                    .expect("error message is a string"),
                "{name}"
            );
        }
    }
}

#[test]
fn container_limit_constants_and_arguments_match_the_fixture() {
    let fixture: Value = read_fixture_json("limits/arguments-and-values.json");
    let constants: &Value = &fixture["constants"];
    assert_eq!(constants["defaultMemory"].as_str(), Some(DEFAULT_MEMORY));
    assert_eq!(constants["defaultCpus"].as_f64(), Some(DEFAULT_CPUS));
    assert_eq!(
        constants["defaultPidsLimit"].as_u64(),
        Some(DEFAULT_PIDS_LIMIT)
    );
    assert_eq!(
        constants["cpuPeriodMicroseconds"].as_u64(),
        Some(CPU_PERIOD_MICROSECONDS)
    );
    assert_eq!(
        constants["lowestDiskWeight"].as_u64(),
        Some(LOWEST_DISK_WEIGHT)
    );
    assert_limits_equal(
        &default_container_limits(),
        &constants["defaultContainerLimits"],
        "defaultContainerLimits",
    );
    let weight_arguments: Vec<String> = vec![
        format!("--blkio-weight={LOWEST_DISK_WEIGHT}"),
        format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}"),
    ];
    assert_eq!(
        weight_arguments,
        json_string_list(&constants["weightArgumentsFromLowestDiskWeight"])
    );

    let operations: &Vec<Value> = fixture["operations"]
        .as_array()
        .expect("operations are a list");
    let wrapper_environment: BTreeMap<String, String> = BTreeMap::from([(
        String::from(monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::DISK_WEIGHT_SWITCH),
        String::from(monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::DISK_WEIGHT_OFF),
    )]);
    for operation in operations {
        let name: &str = operation["name"]
            .as_str()
            .expect("operation name is a string");
        let op: &str = operation["op"].as_str().expect("op is a string");
        let args: &Vec<Value> = operation["args"].as_array().expect("args are a list");
        let outcome: &Value = &operation["outcome"];
        let expected_ok: bool = outcome["ok"].as_bool().expect("ok is a boolean");
        if !expected_ok {
            assert_eq!(op, "memoryBytes", "{name}");
            let size: &str = args[0].as_str().expect("size is a string");
            let error: CargoMutantsToolingError = match memory_bytes(size) {
                Ok(value) => panic!("{name}: expected failure, got {value}"),
                Err(caught) => caught,
            };
            assert_eq!(
                Some(error.name()),
                outcome["error"]["name"].as_str(),
                "{name}"
            );
            assert_eq!(
                error.to_string(),
                outcome["error"]["message"]
                    .as_str()
                    .expect("error message is a string"),
                "{name}"
            );
            continue;
        }
        let expected_value: &Value = &outcome["value"];
        match op {
            "memoryBytes" => {
                let size: &str = args[0].as_str().expect("size is a string");
                let actual: u64 = memory_bytes(size).expect("fixture memory size is accepted");
                assert_eq!(Some(actual), expected_value.as_u64(), "{name}");
            }
            "cpuQuotaMicroseconds" => {
                let cpus: f64 = args[0].as_f64().expect("cpus is a number");
                assert_eq!(
                    Some(cpu_quota_microseconds(cpus)),
                    expected_value.as_u64(),
                    "{name}"
                );
            }
            "parallelJobs" => {
                let limits: ContainerLimits = limits_from_json(&args[0]);
                assert_eq!(
                    Some(parallel_jobs(&limits)),
                    expected_value.as_u64(),
                    "{name}"
                );
            }
            "memoryArguments" => {
                let limits: ContainerLimits = limits_from_json(&args[0]);
                assert_eq!(
                    memory_arguments(&limits),
                    json_string_list(expected_value),
                    "{name}"
                );
            }
            "buildLimitArguments" => {
                let limits: ContainerLimits = limits_from_json(&args[0]);
                assert_eq!(
                    build_limit_arguments(&limits),
                    json_string_list(expected_value),
                    "{name}"
                );
            }
            "diskWeightArguments" => {
                let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
                    environment: Some(&wrapper_environment),
                    control_group_root: Some(Path::new(MISSING_CGROUP_ROOT)),
                    user_id: Some(1000),
                    rootful: None,
                    stderr: None,
                };
                assert_eq!(
                    disk_weight_arguments(&mut options),
                    json_string_list(expected_value),
                    "{name}"
                );
            }
            "runLimitArguments" => {
                let limits: ContainerLimits = limits_from_json(&args[0]["limits"]);
                let with_pids_limit: bool = args[0]["withPidsLimit"]
                    .as_bool()
                    .expect("withPidsLimit is a boolean");
                let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
                    environment: Some(&wrapper_environment),
                    control_group_root: Some(Path::new(MISSING_CGROUP_ROOT)),
                    user_id: Some(1000),
                    rootful: None,
                    stderr: None,
                };
                assert_eq!(
                    run_limit_arguments(&limits, with_pids_limit, &mut options),
                    json_string_list(expected_value),
                    "{name}"
                );
            }
            "containerLimitArguments" => {
                let limits: ContainerLimits = limits_from_json(&args[0]);
                let environment: BTreeMap<String, String> =
                    environment_from_json(args[0].get("environment"));
                let mut options: DiskWeightOptions<'_> =
                    disk_options_from_json(&args[0], &environment);
                assert_eq!(
                    container_limit_arguments(&limits, &mut options),
                    json_string_list(expected_value),
                    "{name}"
                );
            }
            "core.diskWeightArguments" => {
                let environment: BTreeMap<String, String> =
                    environment_from_json(args[0].get("environment"));
                let mut options: DiskWeightOptions<'_> =
                    disk_options_from_json(&args[0], &environment);
                assert_eq!(
                    disk_weight_arguments(&mut options),
                    json_string_list(expected_value),
                    "{name}"
                );
            }
            other => panic!("unknown operation {other}"),
        }
    }
}
