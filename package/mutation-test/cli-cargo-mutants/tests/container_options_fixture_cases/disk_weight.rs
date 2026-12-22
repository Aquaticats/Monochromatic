//! What:
//!  Replay the committed disk-weight arguments and cgroup support corpus.
//! Why:
//!  Every rootful,
//!  rootless,
//!  version one and unclear hierarchy case must match the captured support value,
//!  arguments and standard error note.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const supportCase of fixture.supportCases) assert.equal(diskWeightSupportOf(...), supportCase.outcome.value);
//! ```

/// Import fixture loading and outcome comparison helpers.
use crate::support::{
    CgroupFixtures,
    assert_json_equal,
    assert_outcome,
    json_object,
    json_string,
    json_string_list,
    json_u64,
    load_fixture,
    materialize_cgroup_fixtures,
    string_array,
};
/// Import the constants recorded beside the cases.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::{
    CGROUP_ROOT,
    CPU_PERIOD_MICROSECONDS,
    DISK_WEIGHT_OFF,
    DISK_WEIGHT_SWITCH,
    DISK_WEIGHT_UNAVAILABLE_NOTE,
    LOWEST_DISK_WEIGHT,
};
/// Import the disk-weight entry points.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::{
    DiskWeightOptions,
    DiskWeightSupport,
    disk_weight_arguments,
    disk_weight_support_of,
};
/// Import the typed tooling failure for the shared outcome helper.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;
/// Import the container limit records the arguments builder takes.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    container_limit_arguments,
};
/// Import JSON values for fixture comparison.
use serde_json::Value;
/// Import maps and paths for injected fixture options.
use std::collections::BTreeMap;
/// Import path types for materialized cgroup trees.
use std::path::Path;

/// What:
///  `overridden_limits` holds the limits the captured argument cases pass.
/// Why:
///  Every containerLimitArguments case in the corpus overrides memory,
///  CPUs and process limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const overridden = { memory: '512m', cpus: 1.5, pidsLimit: 64 };
/// ```
fn overridden_limits() -> ContainerLimits {
    return ContainerLimits {
        memory: "512m".to_string(),
        cpus: 1.5,
        pids_limit: 64,
    };
}

/// What:
///  `case_environment` reads the captured environment map for a case.
/// Why:
///  An explicit environment keeps the disk-weight switch deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = options.environment ?? {};
/// ```
fn case_environment(options: &Value) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    if let Some(entries) = options.get("environment").and_then(Value::as_object) {
        for (key, value) in entries {
            environment.insert(
                key.clone(),
                value
                    .as_str()
                    .expect("environment value is text")
                    .to_string(),
            );
        }
    }
    return environment;
}

/// What:
///  `case_user_id` reads the optional account number from a captured case.
/// Why:
///  Rootless cases name the account whose manager owns the scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const userId = options.userId;
/// ```
fn case_user_id(options: &Value) -> Option<u32> {
    let value: &Value = options.get("userId")?;
    let number: u64 = value.as_u64().expect("userId is a number");
    return Some(number as u32);
}

/// What:
///  `case_rootful` reads the optional rootful override from a captured case.
/// Why:
///  An explicit override avoids deriving rootful from the test process account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rootful = options.rootful;
/// ```
fn case_rootful(options: &Value) -> Option<bool> {
    return options.get("rootful").and_then(Value::as_bool);
}

/// What:
///  `case_root` resolves the captured fixture tree name or null.
/// Why:
///  Null names a missing hierarchy root while a string names a materialized tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = options.cgroupFixture === null ? missing : roots.get(options.cgroupFixture);
/// ```
fn case_root<'fixtures>(
    fixtures: &'fixtures CgroupFixtures,
    options: &Value,
) -> &'fixtures Path {
    let fixture_value: &Value = options
        .get("cgroupFixture")
        .expect("case names a cgroup fixture or null");
    if fixture_value.is_null() {
        return fixtures.root_for(None);
    }
    let tree_name: &str = fixture_value
        .as_str()
        .expect("cgroupFixture is a tree name or null");
    return fixtures.root_for(Some(tree_name));
}

/// What:
///  `replays_cgroup_support_cases` checks every captured support value.
/// Why:
///  Rootful,
///  rootless,
///  v1 and unclear layouts are the core disk-weight decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const supportCase of fixture.supportCases) { ... }
/// ```
fn replays_cgroup_support_cases(
    fixture: &Value,
    fixtures: &CgroupFixtures,
) {
    let cases: &Vec<Value> = fixture
        .get("supportCases")
        .and_then(Value::as_array)
        .expect("disk_weight fixture holds supportCases");
    let mut executed: usize = 0;
    for test_case in cases {
        let name: &str = test_case
            .get("name")
            .and_then(Value::as_str)
            .expect("support case has a name");
        let options: &Value = test_case
            .get("options")
            .expect("support case holds options");
        let expected: &Value = test_case
            .get("outcome")
            .expect("support case holds an outcome");
        let root: &Path = case_root(fixtures, options);
        let support: DiskWeightSupport =
            disk_weight_support_of(root, case_user_id(options), case_rootful(options));
        let actual: Result<Value, CargoMutantsToolingError> =
            Ok(Value::String(support.to_string()));
        assert_outcome(actual, expected, name);
        executed += 1;
    }
    assert!(
        executed > 0,
        "the disk-weight fixture must execute support cases"
    );
}

/// What:
///  `replays_argument_cases` checks the argument arrays and stderr note.
/// Why:
///  Each argument case also proves the absence note appears once or not at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const argumentCase of fixture.argumentCases) { ... }
/// ```
fn replays_argument_cases(
    fixture: &Value,
    fixtures: &CgroupFixtures,
) {
    let cases: &Vec<Value> = fixture
        .get("argumentCases")
        .and_then(Value::as_array)
        .expect("disk_weight fixture holds argumentCases");
    let mut executed: usize = 0;
    for test_case in cases {
        let name: &str = test_case
            .get("name")
            .and_then(Value::as_str)
            .expect("argument case has a name");
        let op: &str = test_case
            .get("op")
            .and_then(Value::as_str)
            .expect("argument case has an op");
        let options: &Value = test_case
            .get("options")
            .expect("argument case holds options");
        let expected: &Value = test_case
            .get("outcome")
            .expect("argument case holds an outcome");
        let expected_stderr: Vec<String> = string_array(
            test_case
                .get("stderr")
                .expect("argument case holds stderr lines"),
            "argument case stderr",
        );
        let environment: BTreeMap<String, String> = case_environment(options);
        let root: &Path = case_root(fixtures, options);
        let mut sink: Vec<u8> = Vec::<u8>::new();
        let mut disk_options: DiskWeightOptions<'_> = DiskWeightOptions {
            environment: Some(&environment),
            control_group_root: Some(root),
            user_id: case_user_id(options),
            rootful: case_rootful(options),
            stderr: Some(&mut sink),
        };
        let built: Vec<String> = if op == "diskWeightArguments" {
            disk_weight_arguments(&mut disk_options)
        } else if op == "containerLimitArguments" {
            let limits: ContainerLimits = overridden_limits();
            container_limit_arguments(&limits, &mut disk_options)
        } else {
            panic!("unknown disk-weight fixture op {op}");
        };
        let actual: Result<Value, CargoMutantsToolingError> = Ok(json_string_list(&built));
        assert_outcome(actual, expected, name);
        let actual_stderr: String = String::from_utf8(sink).expect("absence note is UTF-8");
        let joined_expected: String = expected_stderr.concat();
        assert_eq!(
            actual_stderr, joined_expected,
            "argument case stderr failed: {name}"
        );
        executed += 1;
    }
    assert!(
        executed > 0,
        "the disk-weight fixture must execute argument cases"
    );
}

/// What:
///  `replays_the_disk_weight_fixture` checks constants,
///  support cases and argument cases.
/// Why:
///  The fixture corpus separates hierarchy results from emitted options and notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(constants, fixture.constants); replay support; replay arguments;
/// ```
#[test]
fn replays_the_disk_weight_fixture() {
    let fixture: Value = load_fixture("disk_weight.json");
    let constants: &Value = fixture.get("constants").expect("fixture holds constants");
    let actual_constants: Value = json_object(vec![
        ("lowestDiskWeight", json_u64(LOWEST_DISK_WEIGHT)),
        ("diskWeightSwitch", json_string(DISK_WEIGHT_SWITCH)),
        ("diskWeightOff", json_string(DISK_WEIGHT_OFF)),
        ("cgroupRoot", json_string(CGROUP_ROOT)),
        ("cfsPeriodMicroseconds", json_u64(CPU_PERIOD_MICROSECONDS)),
        ("note", json_string(DISK_WEIGHT_UNAVAILABLE_NOTE)),
    ]);
    assert_json_equal(&actual_constants, constants, "disk_weight constants");
    let tree_value: &Value = fixture.get("fixtures").expect("fixture holds tree maps");
    let fixtures: CgroupFixtures = materialize_cgroup_fixtures(tree_value);
    replays_cgroup_support_cases(&fixture, &fixtures);
    replays_argument_cases(&fixture, &fixtures);
}
