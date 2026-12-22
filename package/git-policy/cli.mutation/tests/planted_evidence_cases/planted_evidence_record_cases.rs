//! Replay the captured planted-controls record and sync cases.
//!
//! What:
//!  Checks digest and key ordering,
//!  passed record shape and field order,
//!  atomic writes,
//!  temporary cleanup and sync refusals.
//! Why:
//!  Records must stay byte-compatible and rejection paths must leave no partial file.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use crate::planted_evidence_support::{
    assert_json_matches,
    controls_of_value,
    error_value,
    fixture_cases,
    load_fixture,
    materialize,
    scratch,
    string_field,
    string_list,
};
use serde_json::{
    Map,
    Value,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact;
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
use git_policy_cli_mutation::planted_evidence_record::{
    PLANTED_CONTROLS_RECORD_NAME,
    controls_key_of,
    planted_controls_digest,
    planted_controls_passed_record,
};
use git_policy_cli_mutation::planted_evidence_record_write::{
    SYNC_DEADLINE_MILLISECONDS,
    sync_command_for,
    write_file_atomically_with_sync,
    write_planted_controls_record,
};

/// Build a compact JSON text of a fixture value.
///
/// What:
///  Renders a serde JSON value compactly for ordered field comparison.
/// Why:
///  Expected record fields keep their TypeScript insertion order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value)
/// ```
fn compact_value(value: &Value) -> String {
    return serde_json::to_string(value).expect("value serializes compactly");
}

/// Build the ordered record value from one fixture input record.
///
/// What:
///  Reads known fields in the passed record insertion order.
/// Why:
///  The writer must preserve the record's field order in its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record as Record<string, unknown>
/// ```
fn record_js_value(record: &Value) -> JsValue {
    let object: &Map<String, Value> = match record.as_object() {
        Some(found) => found,
        None => return JsValue::object(JsObject::new()),
    };
    if object.is_empty() {
        return JsValue::object(JsObject::new());
    }
    let mut built: JsObject = JsObject::new();
    if let Some(flag) = object.get("plantedControls").and_then(Value::as_bool) {
        built.set("plantedControls".to_string(), JsValue::Bool(flag));
    }
    if let Some(image) = object.get("image").and_then(Value::as_str) {
        built.set("image".to_string(), JsValue::string(image));
    }
    if let Some(limits) = object.get("limits").and_then(Value::as_array) {
        let texts: Vec<String> = string_list(&Value::Array(limits.clone()));
        built.set("limits".to_string(), JsValue::strings(texts.as_slice()));
    }
    if let Some(controls) = object.get("controls").and_then(Value::as_array) {
        let texts: Vec<String> = string_list(&Value::Array(controls.clone()));
        built.set("controls".to_string(), JsValue::strings(texts.as_slice()));
    }
    if let Some(digest) = object.get("controlsSha256").and_then(Value::as_str) {
        built.set("controlsSha256".to_string(), JsValue::string(digest));
    }
    if let Some(harness) = object.get("harnessId").and_then(Value::as_str) {
        built.set("harnessId".to_string(), JsValue::string(harness));
    }
    return JsValue::object(built);
}

#[test]
fn record_constants_match_the_captured_values() {
    let fixture: Value = load_fixture("record");
    assert_eq!(
        fixture["constants"]["plantedControlsRecordName"],
        Value::String(PLANTED_CONTROLS_RECORD_NAME.to_string())
    );
    assert_eq!(
        fixture["constants"]["syncDeadlineMilliseconds"],
        Value::Number(serde_json::Number::from(SYNC_DEADLINE_MILLISECONDS))
    );
}

#[test]
fn record_fixture_matches_digest_key_shape_writer_and_sync_rejections() {
    let fixture: Value = load_fixture("record");
    let cases: &Vec<Value> = fixture_cases(&fixture);
    assert!(!cases.is_empty(), "record fixture holds cases");
    for case in cases.iter() {
        let name: String = string_field(case, "name");
        let operation: String = string_field(case, "operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        match operation.as_str() {
            "planted-controls-digest" => {
                let controls = controls_of_value(&input["controls"]);
                let actual: Value = Value::String(planted_controls_digest(controls.as_slice()));
                let empty_root: &Path = Path::new("");
                assert_json_matches(name.as_str(), empty_root, &actual, expected);
            }
            "controls-key" => {
                let controls = controls_of_value(&input["controls"]);
                let key = controls_key_of(controls.as_slice());
                let value = controls_key_value(&key);
                let empty_root: &Path = Path::new("");
                assert_json_matches(name.as_str(), empty_root, &value, expected);
            }
            "planted-controls-passed-record" => {
                let controls = controls_of_value(&input["controls"]);
                let limits: Vec<String> = string_list(&input["limits"]);
                let image: String = string_field(input, "image");
                let harness: String = string_field(input, "harness");
                let record: JsValue = planted_controls_passed_record(
                    image.as_str(),
                    limits.as_slice(),
                    controls.as_slice(),
                    harness.as_str(),
                );
                let expected_text: String = format!(
                    "{{\"plantedControls\":{},\"image\":{},\"limits\":{},\"controls\":{},\"controlsSha256\":{},\"harnessId\":{}}}",
                    compact_value(&expected["plantedControls"]),
                    compact_value(&expected["image"]),
                    compact_value(&expected["limits"]),
                    compact_value(&expected["controls"]),
                    compact_value(&expected["controlsSha256"]),
                    compact_value(&expected["harnessId"]),
                );
                assert_eq!(
                    stringify_compact(&record),
                    expected_text,
                    "case {name}: passed record field order or values differ"
                );
            }
            "write-planted-controls-record" => {
                let root = scratch("record-write-");
                materialize(root.path(), input);
                let evidence_relative: String = string_field(input, "evidence");
                let evidence: PathBuf = root.path().join(evidence_relative.as_str());
                let record: JsValue = record_js_value(&input["record"]);
                match write_planted_controls_record(evidence.as_path(), &record) {
                    Ok(path) => {
                        let text: String =
                            fs::read_to_string(path.as_path()).expect("written record is readable");
                        let mut actual: Map<String, Value> = Map::new();
                        actual.insert(
                            "path".to_string(),
                            Value::String(path.to_string_lossy().into_owned()),
                        );
                        actual.insert("text".to_string(), Value::String(text));
                        actual.insert(
                            "entries".to_string(),
                            listing_value(root.path(), "evidence"),
                        );
                        assert_json_matches(
                            name.as_str(),
                            root.path(),
                            &Value::Object(actual),
                            expected,
                        );
                    }
                    Err(error) => {
                        let mut actual: Map<String, Value> = Map::new();
                        actual.insert("error".to_string(), error_value(&error));
                        actual.insert(
                            "entries".to_string(),
                            listing_value(root.path(), ""),
                        );
                        assert_json_matches(
                            name.as_str(),
                            root.path(),
                            &Value::Object(actual),
                            expected,
                        );
                    }
                }
            }
            "write-file-atomically" => {
                run_atomic_case(&name, input, expected);
            }
            other => panic!("record fixture operation {other} is not known"),
        }
    }
}

/// Build the fixture JSON shape of a controls key.
///
/// What:
///  Uses names from the key and digest text.
/// Why:
///  The captured key object has `sha256` and sorted `names`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { sha256: key.sha256, names: key.names }
/// ```
fn controls_key_value(
    key: &git_policy_cli_mutation::planted_evidence_record::ControlsKey,
) -> Value {
    let mut object: Map<String, Value> = Map::new();
    object.insert("sha256".to_string(), Value::String(key.sha256.clone()));
    let mut names: Vec<Value> = Vec::new();
    for name in key.names.iter() {
        names.push(Value::String(name.clone()));
    }
    object.insert("names".to_string(), Value::Array(names));
    return Value::Object(object);
}

/// Build a fixture listing value for one relative directory,
/// absent directory becoming an empty list.
///
/// What:
///  Converts the listing helper result to JSON.
/// Why:
///  Error and write cases record the entries left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readdir(dir)
/// ```
fn listing_value(root: &Path, relative: &str) -> Value {
    let names: Vec<String> = crate::planted_evidence_support::listing_or_absent(root, relative)
        .unwrap_or_default();
    let mut items: Vec<Value> = Vec::new();
    for name in names.iter() {
        items.push(Value::String(name.clone()));
    }
    return Value::Array(items);
}

/// Run one captured atomic write case with its injected sync behavior.
///
/// What:
///  Materializes inputs,
///  records the sync callback arguments and compares the resulting file or refusal.
/// Why:
///  Makes the temporary path,
///  `--data --` arguments and cleanup observable without shell programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileAtomically({ file, text, runSync })
/// ```
fn run_atomic_case(name: &str, input: &Value, expected: &Value) {
    let root = scratch("record-atomic-");
    materialize(root.path(), input);
    let relative: String = string_field(input, "fileRelative");
    let file: PathBuf = root.path().join(relative.as_str());
    let text: String = string_field(input, "text");
    let sync_mode: String = string_field(input, "syncMode");
    let mut sync_path: Option<PathBuf> = None;
    let mut sync_deadline: Option<u64> = None;
    let result: Result<(), PlantedEvidenceError> = if sync_mode == "inspect" {
        let mut callback = |path: &Path, deadline: u64| {
            sync_path = Some(path.to_path_buf());
            sync_deadline = Some(deadline);
            return Ok(());
        };
        write_file_atomically_with_sync(file.as_path(), text.as_str(), &mut callback)
    } else {
        let detail: String = string_field(input, "syncDetail");
        let mut callback = |_path: &Path, _deadline: u64| {
            return Err(PlantedEvidenceError::verification(detail.clone()));
        };
        write_file_atomically_with_sync(file.as_path(), text.as_str(), &mut callback)
    };
    let mut actual: Map<String, Value> = Map::new();
    match result {
        Ok(()) => {
            let written: String = fs::read_to_string(file.as_path())
                .expect("atomic destination is readable");
            actual.insert(
                "entries".to_string(),
                listing_value(root.path(), parent_relative(relative.as_str()).as_str()),
            );
            actual.insert("text".to_string(), Value::String(written));
            if expected.get("invocation").is_some() {
                let captured_path: PathBuf =
                    sync_path.expect("sync callback received the temporary path");
                let deadline: u64 = sync_deadline.expect("sync callback received the deadline");
                let command = sync_command_for(captured_path.as_path());
                let program: String = command
                    .get_program()
                    .to_string_lossy()
                    .into_owned();
                let mut args: Vec<Value> = Vec::new();
                for argument in command.get_args() {
                    args.push(Value::String(argument.to_string_lossy().into_owned()));
                }
                let mut invocation: Map<String, Value> = Map::new();
                invocation.insert("command".to_string(), Value::String(program));
                invocation.insert("args".to_string(), Value::Array(args));
                invocation.insert("capture".to_string(), Value::Bool(true));
                invocation.insert(
                    "deadlineMilliseconds".to_string(),
                    Value::Number(serde_json::Number::from(deadline)),
                );
                actual.insert("invocation".to_string(), Value::Object(invocation));
            }
        }
        Err(error) => {
            actual.insert("error".to_string(), error_value(&error));
            actual.insert(
                "entries".to_string(),
                listing_value(root.path(), parent_relative(relative.as_str()).as_str()),
            );
            if expected.get("priorText").is_some() {
                let prior: String = fs::read_to_string(file.as_path())
                    .expect("prior destination is readable");
                actual.insert("priorText".to_string(), Value::String(prior));
            }
        }
    }
    assert_json_matches(
        name,
        root.path(),
        &Value::Object(actual),
        expected,
    );
}

/// Return the parent directory spelling of one relative fixture path.
///
/// What:
///  Splits at the last slash and leaves the text before it.
/// Why:
///  Fixture listings are relative to the disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// relative.slice(0, relative.lastIndexOf('/'))
/// ```
fn parent_relative(relative: &str) -> String {
    return match relative.rfind('/') {
        Some(position) => relative[..position].to_string(),
        None => String::new(),
    };
}
