//! What:
//!  Replay the committed container limit and option parser corpus.
//! Why:
//!  Captured defaults,
//!  argument arrays and rejection messages must match the TypeScript functions exactly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const operation of fixtures.operations) assert.deepEqual(run(operation), operation.outcome);
//! ```

/// Import fixture loading and outcome comparison helpers.
use crate::support::{
    assert_json_equal,
    assert_outcome,
    json_object,
    json_string,
    json_string_list,
    json_u64,
    load_fixture,
};
/// Import the container limit functions under test.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::{
    CPU_PERIOD_MICROSECONDS,
    DEFAULT_CPUS,
    DEFAULT_MEMORY,
    DEFAULT_PIDS_LIMIT,
    DISK_WEIGHT_OFF,
    DISK_WEIGHT_SWITCH,
    LOWEST_DISK_WEIGHT,
};
/// Import the typed disk-weight options record.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight_types::DiskWeightOptions;
/// Import the typed tooling failure for rejected outcomes.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;
/// Import the option parser input and result builder.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limit_options::{
    ParseContainerLimitOptionsInput,
    parse_container_limit_options,
};
/// Import the limit functions and records under test.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    build_limit_arguments,
    container_limit_arguments,
    cpu_quota_microseconds,
    default_container_limits,
    memory_arguments,
    memory_bytes,
    parallel_jobs,
    run_limit_arguments,
};
/// Import JSON values for fixture comparison.
use serde_json::Value;
/// Import maps and paths for explicit disk-weight switch-off options.
use std::collections::BTreeMap;

/// What:
///  `limits_from_value` reads one captured limits object into the typed record.
/// Why:
///  Fixture operations name the memory,
///  CPU and process limits by their TypeScript keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limits: ContainerLimits = value;
/// ```
fn limits_from_value(value: &Value) -> ContainerLimits {
    let limits: ContainerLimits = serde_json::from_value(value.clone())
        .expect("fixture limits object has memory, cpus and pidsLimit");
    return limits;
}

/// What:
///  `switch_off_environment` builds an environment map with the disk-weight switch off.
/// Why:
///  The captured wrapper calls ran under that switch so no host cgroup was read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map([[DISK_WEIGHT_SWITCH, DISK_WEIGHT_OFF]]);
/// ```
fn switch_off_environment() -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    environment.insert(DISK_WEIGHT_SWITCH.to_string(), DISK_WEIGHT_OFF.to_string());
    return environment;
}

/// What:
///  `run_limit_arguments_switch_off` calls the run builder with deterministic disk-weight options.
/// Why:
///  The fixture normalized wrapper calls with the switch off and compares only their non-weight arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runLimitArguments({ limits, withPidsLimit });
/// ```
fn run_limit_arguments_switch_off(
    limits: &ContainerLimits,
    with_pids_limit: bool,
) -> Vec<String> {
    let environment: BTreeMap<String, String> = switch_off_environment();
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: Some(&environment),
        control_group_root: None,
        user_id: None,
        rootful: None,
        stderr: None,
    };
    return run_limit_arguments(limits, with_pids_limit, &mut options);
}

/// What:
///  `container_limit_arguments_switch_off` calls the core container builder with the switch off.
/// Why:
///  The captured wrapper call ran without injected cgroup options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// containerLimitArguments(limits);
/// ```
fn container_limit_arguments_switch_off(limits: &ContainerLimits) -> Vec<String> {
    let environment: BTreeMap<String, String> = switch_off_environment();
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: Some(&environment),
        control_group_root: None,
        user_id: None,
        rootful: None,
        stderr: None,
    };
    return container_limit_arguments(limits, &mut options);
}

/// What:
///  `parse_input_from_value` reads one captured parser input object.
/// Why:
///  The fixture records options,
///  whether a process cap is accepted and the valueless flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseContainerLimitOptions(input);
/// ```
fn parse_input_from_value(value: &Value) -> (Vec<String>, bool, Vec<String>) {
    let mut options: Vec<String> = Vec::<String>::new();
    let option_values: &Vec<Value> = match value.get("options").and_then(Value::as_array) {
        Some(items) => items,
        None => panic!("parse input holds an options array"),
    };
    for item in option_values {
        options.push(item.as_str().expect("option is text").to_string());
    }
    let accept_pids_limit: bool = value
        .get("acceptPidsLimit")
        .and_then(Value::as_bool)
        .expect("parse input holds acceptPidsLimit");
    let mut valueless_flags: Vec<String> = Vec::<String>::new();
    if let Some(items) = value.get("valuelessFlags").and_then(Value::as_array) {
        for item in items {
            valueless_flags.push(item.as_str().expect("valueless flag is text").to_string());
        }
    }
    return (options, accept_pids_limit, valueless_flags);
}

/// What:
///  `parse_outcome_value` runs the parser and converts its result or error to a JSON value.
/// Why:
///  Fixture comparison reads one outcome shape for accepted and rejected cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outcomeOf(() => parseContainerLimitOptions(input));
/// ```
fn parse_outcome_value(input: &Value) -> Result<Value, CargoMutantsToolingError> {
    let (options, accept_pids_limit, valueless_flags) = parse_input_from_value(input);
    let parse_input: ParseContainerLimitOptionsInput<'_> = ParseContainerLimitOptionsInput {
        options: options.as_slice(),
        accept_pids_limit,
        valueless_flags: valueless_flags.as_slice(),
    };
    let parsed = parse_container_limit_options(&parse_input)?;
    return Ok(serde_json::to_value(parsed).expect("parsed limits serialize"));
}

/// What:
///  `replay_limits_fixture` runs every captured limit operation.
/// Why:
///  One test proves defaults,
///  argument builders and every rejection case against the committed TypeScript corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const operation of fixture.operations) { ... }
/// ```
#[test]
fn replays_the_container_limits_fixture() {
    let fixture: Value = load_fixture("limits.json");
    let constants: &Value = fixture.get("constants").expect("fixture holds constants");
    let defaults: ContainerLimits = default_container_limits();
    let default_json: Value = serde_json::to_value(&defaults).expect("defaults serialize");
    let actual_constants: Value = json_object(vec![
        ("defaultMemory", json_string(DEFAULT_MEMORY)),
        (
            "defaultCpus",
            serde_json::to_value(DEFAULT_CPUS).expect("default CPUs fit JSON"),
        ),
        ("defaultPidsLimit", json_u64(DEFAULT_PIDS_LIMIT)),
        ("cpuPeriodMicroseconds", json_u64(CPU_PERIOD_MICROSECONDS)),
        ("lowestDiskWeight", json_u64(LOWEST_DISK_WEIGHT)),
        ("defaultContainerLimits", default_json),
    ]);
    assert_json_equal(&actual_constants, constants, "limits constants");
    let operations: &Vec<Value> = fixture
        .get("operations")
        .and_then(Value::as_array)
        .expect("fixture holds operations");
    let mut executed: usize = 0;
    for operation in operations {
        let name: &str = operation
            .get("name")
            .and_then(Value::as_str)
            .expect("operation has a name");
        let op: &str = operation
            .get("op")
            .and_then(Value::as_str)
            .expect("operation has an op");
        let args: &Vec<Value> = operation
            .get("args")
            .and_then(Value::as_array)
            .expect("operation has args");
        let expected: &Value = operation.get("outcome").expect("operation has an outcome");
        let actual: Result<Value, CargoMutantsToolingError> = match op {
            "memoryBytes" => {
                let text: &str = args[0].as_str().expect("memory text");
                match memory_bytes(text) {
                    Ok(bytes) => Ok(json_u64(bytes)),
                    Err(error) => Err(error),
                }
            }
            "cpuQuotaMicroseconds" => {
                let cpus: f64 = args[0].as_f64().expect("CPU count");
                Ok(json_u64(cpu_quota_microseconds(cpus)))
            }
            "parallelJobs" => {
                let limits: ContainerLimits = limits_from_value(&args[0]);
                Ok(json_u64(parallel_jobs(&limits)))
            }
            "memoryArguments" => {
                let limits: ContainerLimits = limits_from_value(&args[0]);
                let built: Vec<String> = memory_arguments(&limits);
                Ok(json_string_list(&built))
            }
            "buildLimitArguments" => {
                let limits: ContainerLimits = limits_from_value(&args[0]);
                let built: Vec<String> = build_limit_arguments(&limits);
                Ok(json_string_list(&built))
            }
            "runLimitArguments" => {
                let limits: ContainerLimits = limits_from_value(&args[0]["limits"]);
                let with_pids_limit: bool = args[0]["withPidsLimit"]
                    .as_bool()
                    .expect("withPidsLimit boolean");
                let built: Vec<String> = run_limit_arguments_switch_off(&limits, with_pids_limit);
                Ok(json_string_list(&built))
            }
            "containerLimitArguments" => {
                let limits: ContainerLimits = limits_from_value(&args[0]);
                let built: Vec<String> = container_limit_arguments_switch_off(&limits);
                Ok(json_string_list(&built))
            }
            "diskWeightArgumentsProcess" => {
                let environment: BTreeMap<String, String> = switch_off_environment();
                let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
                    environment: Some(&environment),
                    control_group_root: None,
                    user_id: None,
                    rootful: None,
                    stderr: None,
                };
                let built: Vec<String> =
                    monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::disk_weight_arguments(&mut options);
                Ok(json_string_list(&built))
            }
            "parseContainerLimitOptions" => parse_outcome_value(&args[0]),
            other => panic!("unknown limits fixture op {other}"),
        };
        assert_outcome(actual, expected, name);
        executed += 1;
    }
    assert!(executed > 0, "the limits fixture must execute cases");
}
