//! What:
//!  Shared readers and inert hooks for the live gate pair reference corpus.
//! Why:
//!  Both the corpus replay and its helpers read one fixture,
//!  create disposable roots and hand the pair an inert memory watch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = JSON.parse(await readFile(path, 'utf8'));
//! ```

/// Import the ordered child environment map.
use std::collections::BTreeMap;
/// Import filesystem operations for fixture setup and argument logs.
use std::fs;
/// Import input/output for the inert memory watch.
use std::io;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import duration for timing observations.
use std::time::Duration;

/// Import JSON map and value types.
use serde_json::{
    Map,
    Value,
};

/// Import the shared disk weight environment constants.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::{
    DISK_WEIGHT_OFF,
    DISK_WEIGHT_SWITCH,
};
/// Import the shared disk weight options record.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;
/// Import the shared container limits and flag types.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimitFlag,
    ContainerLimits,
};

/// Import the gate bounds builder and checked limits type.
use git_policy_cli_container_tests::container_image_gate_limits::{
    GateContainerBounds,
    GateLimits,
    gate_container_bounds,
    gate_limits_from,
};
/// Import the child memory hook types.
use git_policy_cli_container_tests::gate_child_memory_hook::{
    GateChildMemoryMeter,
    GateChildMemoryWatch,
};
/// Import the child run container record.
use git_policy_cli_container_tests::gate_child_run_containers::GateChildRunContainers;
/// Import the child role type.
use git_policy_cli_container_tests::gate_child_types::GateChildContainerRole;

/// The fixture file holding the captured live pair cases.
const CASES_FIXTURE: &str = include_str!("../../fixtures/gate-live-pair/cases.json");
/// A fixed nonexistent cgroup root for the disabled disk-weight builder.
const MISSING_CGROUP_ROOT: &str = "/nonexistent-gate-live-pair-cgroup-root";

/// One replay result with the observed JSON and elapsed wall time.
pub struct ReplayOutput {
    /// The observed result in the captured fixture shape.
    pub actual: Value,
    /// Wall time from starting the pair call until it returned.
    pub elapsed: Duration,
}

/// One inert memory watch that reports no kill and stops immediately.
struct InertMemoryWatch;

/// Answer no memory kill and a successful stop.
impl GateChildMemoryWatch for InertMemoryWatch {
    /// Stop without doing anything.
    fn stop(&self) -> io::Result<()> {
        return Ok(());
    }

    /// Report no memory kill.
    fn killed_line(
        &self,
        _role: GateChildContainerRole,
    ) -> Option<String> {
        return None;
    }
}

/// One inert memory meter for disposable tests.
pub struct InertMemoryMeter;

/// Hand out an inert watch without touching the host.
impl GateChildMemoryMeter for InertMemoryMeter {
    /// Start one inert watch.
    fn watch(
        &self,
        _container_id: &str,
    ) -> Box<dyn GateChildMemoryWatch> {
        return Box::new(InertMemoryWatch);
    }
}

/// Load the committed reference corpus JSON.
pub fn load_corpus() -> Value {
    return serde_json::from_str(CASES_FIXTURE).expect("gate live pair corpus is JSON");
}

/// Find one named case in the corpus.
pub fn case_named<'corpus>(
    corpus: &'corpus Value,
    name: &str,
) -> &'corpus Value {
    let cases: &Vec<Value> = corpus["cases"].as_array().expect("corpus cases array");
    for case in cases {
        if case["name"].as_str() == Some(name) {
            return case;
        }
    }
    panic!("gate live pair case {name} exists");
}

/// Read one JSON string field with a clear failure.
pub fn string_at(
    value: &Value,
    key: &str,
) -> String {
    return value[key]
        .as_str()
        .expect("fixture field is a string")
        .to_string();
}

/// Read one JSON string list.
pub fn strings_at(value: &Value) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for item in value.as_array().expect("fixture value is an array") {
        words.push(item.as_str().expect("fixture item is a string").to_string());
    }
    return words;
}

/// Replace the fixture root token with a real disposable path.
pub fn materialize_root(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace("<root>", root_text.as_str());
}

/// Replace a real disposable path with the fixture root token.
pub fn normalize_root(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace(root_text.as_str(), "<root>");
}

/// Make one disposable case directory under the package target folder.
pub fn scratch_dir(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gate-live-pair-tests");
    fs::create_dir_all(base.as_path()).expect("gate live pair scratch base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("gate live pair scratch directory is made");
}

/// Insert one string into an environment map.
pub fn insert_environment(
    environment: &mut BTreeMap<String, String>,
    key: &str,
    value: &str,
) {
    environment.insert(key.to_string(), value.to_string());
}

/// Parse the checked container limits from one corpus input.
pub fn limits_from_input(input: &Value) -> GateLimits {
    let given_value = &input["limits"]["given"];
    let given = ContainerLimits {
        memory: given_value["memory"]
            .as_str()
            .expect("limits memory is a string")
            .to_string(),
        cpus: given_value["cpus"]
            .as_f64()
            .expect("limits cpus is a number"),
        pids_limit: given_value["pidsLimit"]
            .as_u64()
            .expect("limits pidsLimit is a whole number"),
    };
    let mut flags: Vec<ContainerLimitFlag> = Vec::new();
    for item in input["limits"]["givenFlags"]
        .as_array()
        .expect("givenFlags is an array")
    {
        let word: &str = item.as_str().expect("givenFlags item is a string");
        flags.push(
            ContainerLimitFlag::from_argument(word).expect("given flag is a known limit flag"),
        );
    }
    return gate_limits_from(&given, flags.as_slice());
}

/// Build the disk weight options that disable the host cgroup probe.
pub fn disabled_disk_weight_options<'options>(
    environment: &'options BTreeMap<String, String>
) -> DiskWeightOptions<'options> {
    return DiskWeightOptions {
        environment: Some(environment),
        control_group_root: Some(Path::new(MISSING_CGROUP_ROOT)),
        user_id: Some(1000),
        rootful: None,
        stderr: None,
    };
}

/// Build both gate container bounds from corpus inputs with disk weight off.
pub fn bounds_from_input(
    shared: &[String],
    limits: &GateLimits,
) -> GateContainerBounds {
    let disk_environment: BTreeMap<String, String> =
        BTreeMap::from([(DISK_WEIGHT_SWITCH.to_string(), DISK_WEIGHT_OFF.to_string())]);
    let mut disk_options = disabled_disk_weight_options(&disk_environment);
    return gate_container_bounds(
        shared,
        &limits.limits,
        &limits.clippy_limits,
        &mut disk_options,
    );
}

/// Build the manifest-facing record array from the child run containers.
pub fn run_records_value(
    run: &GateChildRunContainers,
    root: &Path,
) -> Value {
    let mut records: Vec<Value> = Vec::new();
    for record in run.records() {
        let mut object = Map::new();
        object.insert(
            "role".to_string(),
            Value::String(record.role.as_str().to_string()),
        );
        object.insert("name".to_string(), Value::String(record.name));
        object.insert("label".to_string(), Value::String(record.label));
        object.insert(
            "cidFile".to_string(),
            Value::String(normalize_root(record.cid_file.as_str(), root)),
        );
        if let Some(id) = record.id {
            object.insert("id".to_string(), Value::String(id));
        }
        records.push(Value::Object(object));
    }
    return Value::Array(records);
}

/// Read the recorded argument arrays from the stand-in log.
pub fn recorded_calls(
    log_path: &Path,
    root: &Path,
) -> Value {
    let text: String = fs::read_to_string(log_path).unwrap_or_default();
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let words: Vec<String> =
            serde_json::from_str(line).expect("stand-in logged a JSON argument array");
        let mut normalized: Vec<Value> = Vec::new();
        for word in words {
            normalized.push(Value::String(normalize_root(word.as_str(), root)));
        }
        calls.push(Value::Array(normalized));
    }
    return Value::Array(calls);
}

/// Build the printed lines JSON array from the collected lines.
pub fn printed_value(
    lines: &[String],
    root: &Path,
) -> Value {
    let mut values: Vec<Value> = Vec::new();
    for line in lines {
        values.push(Value::String(normalize_root(line.as_str(), root)));
    }
    return Value::Array(values);
}

/// Build the error JSON object from a caught pair refusal.
pub fn error_value(
    error: &git_policy_cli_container_tests::gate_checks_error::NativeVerificationError,
    root: &Path,
) -> Value {
    let mut object = Map::new();
    object.insert("name".to_string(), Value::String(error.name().to_string()));
    object.insert(
        "message".to_string(),
        Value::String(normalize_root(error.message(), root)),
    );
    return Value::Object(object);
}
