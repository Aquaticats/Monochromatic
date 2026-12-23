//! Replay the captured obligation validation and finalization cases.
//!
//! What:
//!  Checks manifest validation,
//!  record appearance between inspections,
//!  pass-one directories,
//!  descriptions and finalization refusals.
//! Why:
//!  An obligation that is lost or unmet must stop finalization.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use crate::planted_evidence_support::{
    assert_json_matches,
    error_value,
    fixture_cases,
    listing_or_absent,
    load_fixture,
    materialize,
    obligation_of_value,
    obligation_value,
    scratch,
    string_field,
};
use serde_json::{
    Map,
    Value,
};
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
use git_policy_cli_mutation::planted_evidence_obligation::{
    Validation,
    assert_not_unmet,
    describe_validation,
};
use git_policy_cli_mutation::planted_evidence_obligation_validation::{
    earlier_pass_owes,
    validate_planted_into,
};

/// Build the fixture JSON shape of one validation.
///
/// What:
///  Writes directory and state plus obligation,
///  record or reason.
/// Why:
///  Captured validation arrays use the TypeScript object shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// validation as object
/// ```
fn validation_value(validation: &Validation) -> Value {
    let mut object: Map<String, Value> = Map::new();
    object.insert(
        "directory".to_string(),
        Value::String(validation.directory().to_string()),
    );
    object.insert(
        "state".to_string(),
        Value::String(validation.state_name().to_string()),
    );
    if let Some(obligation) = validation.obligation() {
        object.insert("obligation".to_string(), obligation_value(obligation));
    }
    if let Some(record) = validation.record() {
        object.insert("record".to_string(), Value::String(record.to_string()));
    }
    if let Some(reason) = validation.reason() {
        object.insert("reason".to_string(), Value::String(reason.to_string()));
    }
    return Value::Object(object);
}

/// Read one fixture validation back into the typed validation.
///
/// What:
///  Branches on the reference state word and parses its payload.
/// Why:
///  Finalization fixture cases pass validation arrays as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as Validation
/// ```
fn validation_of_value(value: &Value) -> Validation {
    let directory: String = string_field(value, "directory");
    let state: String = string_field(value, "state");
    match state.as_str() {
        "validated" => {
            return Validation::Validated {
                directory,
                obligation: obligation_of_value(&value["obligation"]),
                record: string_field(value, "record"),
            };
        }
        "pending" => {
            return Validation::Pending {
                directory,
                obligation: obligation_of_value(&value["obligation"]),
            };
        }
        "unvalidated" => {
            return Validation::Unvalidated {
                directory,
                obligation: obligation_of_value(&value["obligation"]),
            };
        }
        "invalid" => {
            return Validation::Invalid {
                directory,
                reason: string_field(value, "reason"),
            };
        }
        other => panic!("unknown validation state {other}"),
    }
}

/// Run one validate-planted case with its inspector responses.
///
/// What:
///  Materializes files,
///  publishes requested records during inspection and compares all validations and descriptions.
/// Why:
///  A record appearing between lookups must still validate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// validatePlanted({ evidence, evidenceRoot, evidencePrefix, inspect })
/// ```
fn run_validate_case(name: &str, input: &Value, expected: &Value) {
    let root = scratch("obligation-validate-");
    materialize(root.path(), input);
    let responses: Vec<Value> = input["inspect"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mut index: usize = 0;
    let mut inspect = |_unit: &str| -> Result<UnitState, PlantedEvidenceError> {
        let response: &Value = if responses.is_empty() {
            &Value::Null
        } else {
            &responses[index.min(responses.len() - 1)]
        };
        index += 1;
        if let Some(publish) = response.get("publish") {
            let relative: String = string_field(publish, "path");
            let target: PathBuf = root.path().join(relative.as_str());
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).expect("published record parent exists");
            }
            let text: String = string_field(publish, "text");
            fs::write(target.as_path(), text).expect("published record is written");
        }
        let state: String = match response.get("state") {
            Some(found) => found.as_str().unwrap_or("").to_string(),
            None => String::new(),
        };
        let invocation: String = match response.get("invocation") {
            Some(found) => found.as_str().unwrap_or("").to_string(),
            None => String::new(),
        };
        return Ok(UnitState {
            state,
            invocation,
        });
    };
    let evidence_relative: String = string_field(input, "evidence");
    let evidence: PathBuf = root.path().join(evidence_relative.as_str());
    let prefix: String = string_field(input, "evidencePrefix");
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let validations = validate_planted_into(
        evidence.to_string_lossy().as_ref(),
        root.path().to_string_lossy().as_ref(),
        prefix.as_str(),
        &mut inspect,
        &mut stdout,
        &mut stderr,
    )
    .expect("validation returns entries");
    let mut validation_values: Vec<Value> = Vec::new();
    let mut descriptions: Vec<Value> = Vec::new();
    for validation in validations.iter() {
        validation_values.push(validation_value(validation));
        descriptions.push(Value::String(describe_validation(validation)));
    }
    let mut actual: Map<String, Value> = Map::new();
    actual.insert("validations".to_string(), Value::Array(validation_values));
    actual.insert("descriptions".to_string(), Value::Array(descriptions));
    if expected.get("entries").is_some() {
        // What: Record the directory listing after validation when the case asserts it wrote nothing.
        // Why: A validation that creates a file where none belongs must fail this case.
        let entries: Vec<String> =
            listing_or_absent(root.path(), evidence_relative.as_str()).unwrap_or_default();
        let entry_values: Vec<Value> = entries
            .into_iter()
            .map(|entry| return Value::String(entry))
            .collect();
        actual.insert("entries".to_string(), Value::Array(entry_values));
    }
    assert_json_matches(
        name,
        root.path(),
        &Value::Object(actual),
        expected,
    );
}

#[test]
fn obligation_fixture_matches_validation_descriptions_and_finalization() {
    let fixture: Value = load_fixture("obligation");
    let cases: &Vec<Value> = fixture_cases(&fixture);
    assert!(!cases.is_empty(), "obligation fixture holds cases");
    for case in cases.iter() {
        let name: String = string_field(case, "name");
        let operation: String = string_field(case, "operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        match operation.as_str() {
            "validate-planted" => run_validate_case(name.as_str(), input, expected),
            "earlier-pass-owes" => {
                let root = scratch("obligation-earlier-");
                materialize(root.path(), input);
                let evidence_relative: String = string_field(input, "evidence");
                let evidence: PathBuf = root.path().join(evidence_relative.as_str());
                let owes: bool = earlier_pass_owes(evidence.to_string_lossy().as_ref())
                    .expect("earlier pass check succeeds");
                assert_json_matches(
                    name.as_str(),
                    root.path(),
                    &Value::Bool(owes),
                    expected,
                );
            }
            "assert-not-unmet" => {
                let validations_input: &Vec<Value> = input["validations"]
                    .as_array()
                    .expect("validations is an array");
                let mut validations: Vec<Validation> = Vec::new();
                for entry in validations_input.iter() {
                    validations.push(validation_of_value(entry));
                }
                let expected_input: &Vec<Value> = input["expected"]
                    .as_array()
                    .expect("expected obligations is an array");
                let mut obligations = Vec::new();
                for entry in expected_input.iter() {
                    obligations.push(obligation_of_value(entry));
                }
                let result = assert_not_unmet(validations.as_slice(), obligations.as_slice());
                let actual: Value = match result {
                    Ok(()) => {
                        let mut object: Map<String, Value> = Map::new();
                        object.insert("ok".to_string(), Value::Bool(true));
                        Value::Object(object)
                    }
                    Err(error) => {
                        let mut object: Map<String, Value> = Map::new();
                        object.insert("error".to_string(), error_value(&error));
                        Value::Object(object)
                    }
                };
                let mut expected_clean: Value = expected.clone();
                let throws_contains: Option<String> = expected
                    .get("throwsContains")
                    .and_then(Value::as_str)
                    .map(|text| return text.to_string());
                if let Some(object) = expected_clean.as_object_mut() {
                    object.remove("throwsContains");
                }
                let empty_root: &Path = Path::new("");
                assert_json_matches(name.as_str(), empty_root, &actual, &expected_clean);
                if let Some(needle) = throws_contains {
                    let message: String = match &actual {
                        Value::Object(object) => object
                            .get("error")
                            .and_then(|entry| return entry.get("message"))
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        _other => String::new(),
                    };
                    assert!(
                        message.contains(needle.as_str()),
                        "case {name}: message {message:?} lacks {needle:?}"
                    );
                }
            }
            other => panic!("obligation fixture operation {other} is not known"),
        }
    }
}
