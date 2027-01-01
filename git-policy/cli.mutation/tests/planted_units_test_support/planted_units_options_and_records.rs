//! Typed fixture readers for options,
//! controls,
//! plans and planted units.
//!
//! What:
//!  Converts captured fixture objects into the shared records the ported functions take,
//!  and converts ported answers back into fixture JSON shapes.
//! Why:
//!  Every replay test reads the same captured shapes.

use crate::planted_units_fixture_io::{
    expand_value,
    optional_string,
    string_field,
    string_list,
};
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
use git_policy_cli_mutation::planted_evidence_record::PlantedControl;
use git_policy_cli_mutation::planted_units_control_units::PlantedUnit;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::{
    Environment,
    LauncherOptions,
    LauncherOptionsError,
    LauncherParseInput,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_options::parse_launcher_options;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_unit_plan::UnitPlan;
use serde_json::{
    Map,
    Value,
};
use std::collections::BTreeMap;

/// Parse options from one fixture options spec with the concrete work root.
pub fn options_of(
    spec: &Value,
    root: &str,
) -> LauncherOptions {
    let raw_argv: Vec<String> = string_list(&spec["argv"]);
    let mut argv: Vec<String> = Vec::new();
    for argument in raw_argv.iter() {
        argv.push(crate::planted_units_fixture_io::expand_root(
            argument.as_str(),
            root,
        ));
    }
    let mut environment: Environment = BTreeMap::new();
    let entries = spec["environment"]
        .as_object()
        .expect("options environment is an object");
    for (name, value) in entries.iter() {
        environment.insert(
            name.clone(),
            value
                .as_str()
                .expect("environment value is text")
                .to_string(),
        );
    }
    let home: String = string_field(spec, "home");
    let package_directory: String = string_field(spec, "packageDirectory");
    let working_directory: String = string_field(spec, "workingDirectory");
    let input: LauncherParseInput<'_> = LauncherParseInput {
        argv: argv.as_slice(),
        environment: &environment,
        home: home.as_str(),
        package_directory: package_directory.as_str(),
        working_directory: working_directory.as_str(),
    };
    let mut options: LauncherOptions = match parse_launcher_options(&input) {
        Ok(parsed) => parsed,
        Err(error) => panic!(
            "fixture options parse failed: {}",
            options_error_message(&error)
        ),
    };
    if let Some(overrides) = spec.get("overrides") {
        apply_overrides(&mut options, overrides);
    }
    return options;
}

/// Render a launcher option parser error as its message.
pub fn options_error_message(error: &LauncherOptionsError) -> String {
    return error.message().to_string();
}

/// Apply captured field overrides after parsing options.
fn apply_overrides(
    options: &mut LauncherOptions,
    overrides: &Value,
) {
    let entries = match overrides.as_object() {
        Some(found) => found,
        None => return,
    };
    for (key, value) in entries.iter() {
        match key.as_str() {
            "memory" => {
                options.memory = match value {
                    Value::Null => None,
                    Value::String(text) => Some(text.clone()),
                    _other => panic!("memory override is a string or null"),
                };
            }
            "cpus" => {
                options.cpus = match value {
                    Value::Null => None,
                    Value::String(text) => Some(text.clone()),
                    _other => panic!("cpus override is a string or null"),
                };
            }
            "files" => {
                options.files = string_list(value);
            }
            "gateSlotPath" => {
                options.gate_slot_path = match value {
                    Value::String(text) => text.clone(),
                    _other => panic!("gateSlotPath override is a string"),
                };
            }
            other => panic!("unsupported fixture option override {other}"),
        }
    }
}

/// Read one controls table from a fixture array.
pub fn controls_of_value(value: &Value) -> Vec<PlantedControl> {
    let entries: &Vec<Value> = value.as_array().expect("controls is an array");
    let mut controls: Vec<PlantedControl> = Vec::new();
    for entry in entries.iter() {
        controls.push(PlantedControl {
            name: string_field(entry, "name"),
            file: string_field(entry, "file"),
            from: string_field(entry, "from"),
            to: string_field(entry, "to"),
            failing: string_field(entry, "failing"),
        });
    }
    return controls;
}

/// Read one unit plan list from a fixture array.
pub fn plans_of_value(
    value: &Value,
    root: &str,
) -> Vec<UnitPlan> {
    let expanded: Value = expand_value(value, root);
    let entries: &Vec<Value> = expanded.as_array().expect("plans is an array");
    let mut plans: Vec<UnitPlan> = Vec::new();
    for entry in entries.iter() {
        plans.push(UnitPlan {
            file: string_field(entry, "file"),
            unit: string_field(entry, "unit"),
            log_base: string_field(entry, "logBase"),
            tag: string_field(entry, "tag"),
            systemd_run_arguments: string_list(&entry["systemdRunArguments"]),
        });
    }
    return plans;
}

/// Read one planted unit from a fixture object.
pub fn planted_unit_of_value(value: &Value) -> PlantedUnit {
    return PlantedUnit {
        image: string_field(value, "image"),
        unit: string_field(value, "unit"),
        log: string_field(value, "log"),
        invocation: string_field(value, "invocation"),
    };
}

/// Read one planted unit list from a fixture array.
pub fn planted_units_of_value(value: &Value) -> Vec<PlantedUnit> {
    let entries: &Vec<Value> = value.as_array().expect("entries is an array");
    let mut units: Vec<PlantedUnit> = Vec::new();
    for entry in entries.iter() {
        units.push(planted_unit_of_value(entry));
    }
    return units;
}

/// Render one planted unit as its fixture JSON object.
pub fn planted_unit_value(unit: &PlantedUnit) -> Value {
    let mut object: Map<String, Value> = Map::new();
    object.insert("image".to_string(), Value::String(unit.image.clone()));
    object.insert("unit".to_string(), Value::String(unit.unit.clone()));
    object.insert("log".to_string(), Value::String(unit.log.clone()));
    object.insert(
        "invocation".to_string(),
        Value::String(unit.invocation.clone()),
    );
    return Value::Object(object);
}

/// Render one planted unit list as a JSON array.
pub fn planted_units_value(units: &[PlantedUnit]) -> Value {
    let mut items: Vec<Value> = Vec::new();
    for unit in units.iter() {
        items.push(planted_unit_value(unit));
    }
    return Value::Array(items);
}

/// Read one unit state from a fixture object.
pub fn unit_state_of_value(value: &Value) -> UnitState {
    return UnitState {
        state: string_field(value, "state"),
        invocation: string_field(value, "invocation"),
    };
}

/// Render one ported error as its fixture object.
pub fn error_value(error: &PlantedEvidenceError) -> Value {
    let mut object: Map<String, Value> = Map::new();
    object.insert("name".to_string(), Value::String(error.name().to_string()));
    if let Some(code) = error.code() {
        object.insert("code".to_string(), Value::String(code.to_string()));
    }
    object.insert(
        "message".to_string(),
        Value::String(error.message().to_string()),
    );
    return Value::Object(object);
}

/// Read one optional string key from a fixture object.
pub fn optional_text(
    value: &Value,
    key: &str,
) -> Option<String> {
    return optional_string(value, key);
}
