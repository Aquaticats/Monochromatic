//! Shared fixture readers and outcome builders for the gate argument replays.

use git_policy_cli_container_tests::gate_arguments_error::{
    NativeGateError,
    NativeVerificationError,
};
use git_policy_cli_container_tests::gate_arguments_caps::GateCaps;
use serde_json::Map;
use serde_json::Value;
use serde_json::Number;

/// Parse the committed gate-arguments corpus.
pub fn load_corpus() -> Value {
    let text: &str = include_str!("../../fixtures/gate-arguments/cases.json");
    return serde_json::from_str(text).expect("the gate-arguments corpus is JSON");
}

/// Borrow one fixture case's list.
pub fn cases_of(corpus: &Value) -> &Vec<Value> {
    return corpus["cases"]
        .as_array()
        .expect("the corpus has a cases array");
}

/// Read one required string field.
pub fn text_at<'value>(
    value: &'value Value,
    key: &str,
) -> &'value str {
    return value[key]
        .as_str()
        .expect("the fixture field is a string");
}

/// Read one string array field.
pub fn string_list(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("the value is an array");
    let mut words: Vec<String> = Vec::new();
    for item in items {
        words.push(item.as_str().expect("the item is a string").to_string());
    }
    return words;
}

/// Read an optional string array field.
pub fn optional_string_list(
    value: &Value,
    key: &str,
) -> Vec<String> {
    return match value.get(key) {
        Some(field) => string_list(field),
        None => Vec::new(),
    };
}

/// Build a JSON string array from owned words.
pub fn string_array(words: &[String]) -> Value {
    let mut items: Vec<Value> = Vec::new();
    for word in words {
        items.push(Value::String(word.clone()));
    }
    return Value::Array(items);
}

/// Build a JSON object from key and value pairs.
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// Build a JSON number from an unsigned whole number.
pub fn whole_number_value(value: u64) -> Value {
    return Value::Number(Number::from(value));
}

/// Build an accepted outcome.
pub fn ok_outcome(value: Value) -> Value {
    return object_of(vec![
        ("kind", Value::String(String::from("ok"))),
        ("value", value),
    ]);
}

/// Build a refused outcome from one named error sentence.
pub fn error_outcome(
    name: &str,
    message: &str,
) -> Value {
    return object_of(vec![
        ("kind", Value::String(String::from("error"))),
        ("name", Value::String(name.to_string())),
        ("message", Value::String(message.to_string())),
    ]);
}

/// Build a refused outcome from a gate refusal.
pub fn gate_error_outcome(error: &NativeGateError) -> Value {
    return error_outcome(error.name(), error.message());
}

/// Build a refused outcome from a verification refusal.
pub fn verification_error_outcome(error: &NativeVerificationError) -> Value {
    return error_outcome(error.name(), error.message());
}

/// Parse a `GateCaps` fixture record.
pub fn gate_caps_of(value: &Value) -> GateCaps {
    return serde_json::from_value::<GateCaps>(value.clone())
        .expect("the fixture gate caps match GateCaps");
}

/// Render one number the way JavaScript JSON serialization spells it.
fn number_value(value: f64) -> Value {
    if value.is_finite() && value.fract() == 0.0 && value >= 0.0 {
        return Value::Number(Number::from(value as u64));
    }
    if value.is_finite() && value.fract() == 0.0 {
        return Value::Number(Number::from(value as i64));
    }
    return Value::Number(
        Number::from_f64(value).expect("a finite number is JSON-representable"),
    );
}

/// Render a `GateCaps` record as the fixture JSON shape.
pub fn gate_caps_value(caps: &GateCaps) -> Value {
    let mut pairs: Vec<(&str, Value)> = vec![
        (
            "unitCpuQuota",
            Value::String(caps.unit_cpu_quota.clone()),
        ),
        (
            "unitMemoryMax",
            Value::String(caps.unit_memory_max.clone()),
        ),
        ("unitTasksMax", number_value(caps.unit_tasks_max)),
        ("unitIoWeight", number_value(caps.unit_io_weight)),
        ("containerPidsLimit", number_value(caps.container_pids_limit)),
    ];
    if let Some(memory) = caps.container_memory.as_ref() {
        pairs.push(("containerMemory", Value::String(memory.clone())));
    }
    return object_of(pairs);
}
