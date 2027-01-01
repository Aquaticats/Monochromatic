//! Readers for fixture JSON values used by planted evidence tests.
//!
//! What:
//!  Converts fixture strings,
//!  limits,
//!  controls,
//!  obligations and errors into typed values and back.
//! Why:
//!  Every fixture replay reads the same captured shapes.

use git_policy_cli_container_tests::gate_proof::ExecutionLimits;
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
use git_policy_cli_mutation::planted_evidence_manifest::PlantedObligation;
use git_policy_cli_mutation::planted_evidence_record::{
    ControlsKey,
    PlantedControl,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
use serde_json::{
    Map,
    Value,
};

/// Build one error descriptor object matching the fixture shape.
///
/// What:
///  Emits name,
///  optional code and message fields.
/// Why:
///  Rejected fixture cases record caught errors this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: error.name, ...(error.code ? { code: error.code } : {}), message: error.message }
/// ```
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

/// Build one error descriptor from the shared tooling error type.
///
/// What:
///  Emits name and message from a `CargoMutantsToolingError`.
/// Why:
///  Key-parts rejected memory sizes return that shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: error.name, message: error.message }
/// ```
pub fn tooling_error_value(
    error: &monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError
) -> Value {
    let mut object: Map<String, Value> = Map::new();
    object.insert("name".to_string(), Value::String(error.name().to_string()));
    object.insert("message".to_string(), Value::String(error.to_string()));
    return Value::Object(object);
}

/// Read a required string field from a JSON value.
///
/// What:
///  Returns the text or panics naming the field.
/// Why:
///  Fixture inputs always hold the shape their operation declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key] as string
/// ```
pub fn string_field(
    value: &Value,
    key: &str,
) -> String {
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"))
        .to_string();
}

/// Read a required boolean field from a JSON value.
///
/// What:
///  Returns the bool or panics naming the field.
/// Why:
///  Ensure fixture inputs declare boolean switches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key] as boolean
/// ```
pub fn bool_field(
    value: &Value,
    key: &str,
) -> bool {
    return value[key]
        .as_bool()
        .unwrap_or_else(|| panic!("field {key} is a bool"));
}

/// Read a string list from one JSON array field.
///
/// What:
///  Returns owned texts in array order.
/// Why:
///  Limits and control names are string lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map(entry => String(entry))
/// ```
pub fn string_list(value: &Value) -> Vec<String> {
    let entries: &Vec<Value> = value.as_array().expect("expected string array");
    let mut texts: Vec<String> = Vec::new();
    for entry in entries.iter() {
        texts.push(entry.as_str().expect("entry is a string").to_string());
    }
    return texts;
}

/// Read one ExecutionLimits from a fixture object.
///
/// What:
///  Parses `memory` and the whole `pidsLimit`.
/// Why:
///  Key parts,
///  proof and ensure cases name campaign limits this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { memory: value.memory, pidsLimit: value.pidsLimit }
/// ```
pub fn limits_of(value: &Value) -> ExecutionLimits {
    return ExecutionLimits {
        memory: string_field(value, "memory"),
        pids_limit: value["pidsLimit"]
            .as_u64()
            .expect("limits pidsLimit is an unsigned whole number"),
    };
}

/// Read one controls key from a fixture object.
///
/// What:
///  Parses `sha256` and `names`.
/// Why:
///  Proof and key-parts cases pass their controls key directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { sha256: value.sha256, names: value.names }
/// ```
pub fn controls_key_of_value(value: &Value) -> ControlsKey {
    return ControlsKey {
        sha256: string_field(value, "sha256"),
        names: string_list(&value["names"]),
    };
}

/// Read one controls table from a fixture array.
///
/// What:
///  Parses every control's five text fields.
/// Why:
///  Digest,
///  record and ensure cases define planted controls this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map(control => ({ name: control.name, file: control.file, from: control.from, to: control.to, failing: control.failing }))
/// ```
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

/// Read one obligation from a fixture object.
///
/// What:
///  Parses every required field into the typed obligation.
/// Why:
///  Obligation fixture cases carry manifests and expected obligations as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// obligation as PlantedObligation
/// ```
pub fn obligation_of_value(value: &Value) -> PlantedObligation {
    return PlantedObligation {
        image: string_field(value, "image"),
        unit: string_field(value, "unit"),
        log: string_field(value, "log"),
        invocation: string_field(value, "invocation"),
        limits: limits_of(&value["limits"]),
        controls: controls_key_of_value(&value["controls"]),
        harness: string_field(value, "harness"),
    };
}

/// Build the fixture JSON value of one obligation.
///
/// What:
///  Writes image,
///  unit,
///  log,
///  invocation,
///  limits,
///  controls and harness.
/// Why:
///  Validation results serialize obligations for comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { image, unit, log, invocation, limits, controls, harness }
/// ```
pub fn obligation_value(obligation: &PlantedObligation) -> Value {
    let mut limits: Map<String, Value> = Map::new();
    limits.insert(
        "memory".to_string(),
        Value::String(obligation.limits.memory.clone()),
    );
    limits.insert(
        "pidsLimit".to_string(),
        Value::Number(serde_json::Number::from(obligation.limits.pids_limit)),
    );
    let mut controls: Map<String, Value> = Map::new();
    controls.insert(
        "sha256".to_string(),
        Value::String(obligation.controls.sha256.clone()),
    );
    controls.insert(
        "names".to_string(),
        Value::Array(
            obligation
                .controls
                .names
                .iter()
                .map(|name| return Value::String(name.clone()))
                .collect(),
        ),
    );
    let mut object: Map<String, Value> = Map::new();
    object.insert("image".to_string(), Value::String(obligation.image.clone()));
    object.insert("unit".to_string(), Value::String(obligation.unit.clone()));
    object.insert("log".to_string(), Value::String(obligation.log.clone()));
    object.insert(
        "invocation".to_string(),
        Value::String(obligation.invocation.clone()),
    );
    object.insert("limits".to_string(), Value::Object(limits));
    object.insert("controls".to_string(), Value::Object(controls));
    object.insert(
        "harness".to_string(),
        Value::String(obligation.harness.clone()),
    );
    return Value::Object(object);
}

/// Convert a fixture serde JSON value into the shared ordered JSON value.
///
/// What:
///  Walks primitives,
///  arrays and objects into `JsValue`.
/// Why:
///  The manifest reader takes the shared ordered tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as JsValue
/// ```
pub fn js_value_of(value: &Value) -> JsValue {
    match value {
        Value::Null => return JsValue::Null,
        Value::Bool(flag) => return JsValue::Bool(*flag),
        Value::Number(number) => {
            if let Some(integer) = number.as_i64() {
                return JsValue::number_from_integer(integer);
            }
            if let Some(unsigned) = number.as_u64() {
                return JsValue::number_from_f64(unsigned as f64);
            }
            return JsValue::number_from_f64(number.as_f64().expect("number is finite"));
        }
        Value::String(text) => return JsValue::string(text.as_str()),
        Value::Array(items) => {
            let mut converted: Vec<JsValue> = Vec::new();
            for item in items.iter() {
                converted.push(js_value_of(item));
            }
            return JsValue::array(converted);
        }
        Value::Object(object) => {
            let mut converted: JsObject = JsObject::new();
            for (key, item) in object.iter() {
                converted.set(key.clone(), js_value_of(item));
            }
            return JsValue::object(converted);
        }
    }
}
