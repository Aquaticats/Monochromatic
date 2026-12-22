//! Replay the captured manifest obligation and start-evidence cases.
//!
//! What:
//!  Checks obligation parsing and identity,
//!  manifested record states,
//!  start evidence decisions and file existence.
//! Why:
//!  Incomplete or torn evidence must stay invalid or absent rather than proof.

use std::path::{
    Path,
    PathBuf,
};
use crate::planted_evidence_support::{
    assert_json_matches,
    error_value,
    fixture_cases,
    js_value_of,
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
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_constants::{
    ATTEMPT_PROTOCOL_FILE_NAME,
    STARTED_MARKER_PROTOCOL_VERSION,
};
use git_policy_cli_mutation::planted_evidence_manifest::{
    CONTAINER_STARTED_FILE_NAME,
    Manifested,
    OBLIGATION_FIELD,
    PASS_ONE_DIRECTORY_NAME,
    StartEvidence,
    exists,
    manifested_into,
    obligation_identity,
    obligation_of_into,
    start_evidence_of,
};

/// Split captured diagnostic bytes into lines without the final newline.
///
/// What:
///  Returns one string per `writeln!` line.
/// Why:
///  Fixture stderr expectations are string arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split('\n').slice(0, -1)
/// ```
fn lines_of_bytes(bytes: &[u8]) -> Vec<Value> {
    let text: String = String::from_utf8_lossy(bytes).into_owned();
    let mut lines: Vec<Value> = Vec::new();
    for line in text.lines() {
        lines.push(Value::String(line.to_string()));
    }
    return lines;
}

/// Build the fixture JSON shape of one manifested answer.
///
/// What:
///  Converts absent,
///  obligations or invalid into the captured object.
/// Why:
///  Manifested fixture cases compare this object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'absent' } | { kind: 'obligations', list } | { kind: 'invalid', reason }
/// ```
fn manifested_value(manifested: &Manifested) -> Value {
    let mut object: Map<String, Value> = Map::new();
    match manifested {
        Manifested::Absent => {
            object.insert("kind".to_string(), Value::String("absent".to_string()));
        }
        Manifested::Obligations { list } => {
            object.insert(
                "kind".to_string(),
                Value::String("obligations".to_string()),
            );
            let mut entries: Vec<Value> = Vec::new();
            for obligation in list.iter() {
                entries.push(obligation_value(obligation));
            }
            object.insert("list".to_string(), Value::Array(entries));
        }
        Manifested::Invalid { reason } => {
            object.insert("kind".to_string(), Value::String("invalid".to_string()));
            object.insert("reason".to_string(), Value::String(reason.clone()));
        }
    }
    return Value::Object(object);
}

#[test]
fn manifest_constants_match_the_captured_values() {
    let fixture: Value = load_fixture("manifest");
    assert_eq!(
        fixture["constants"]["obligationField"],
        Value::String(OBLIGATION_FIELD.to_string())
    );
    assert_eq!(
        fixture["constants"]["passOneDirectoryName"],
        Value::String(PASS_ONE_DIRECTORY_NAME.to_string())
    );
    assert_eq!(
        fixture["constants"]["attemptProtocolFile"],
        Value::String(ATTEMPT_PROTOCOL_FILE_NAME.to_string())
    );
    assert_eq!(
        fixture["constants"]["containerStartedFile"],
        Value::String(CONTAINER_STARTED_FILE_NAME.to_string())
    );
    assert_eq!(
        fixture["constants"]["startedMarkerProtocolVersion"],
        Value::Number(serde_json::Number::from(u64::from(STARTED_MARKER_PROTOCOL_VERSION)))
    );
}

#[test]
fn manifest_fixture_matches_obligations_identities_manifests_and_start_evidence() {
    let fixture: Value = load_fixture("manifest");
    let cases: &Vec<Value> = fixture_cases(&fixture);
    assert!(!cases.is_empty(), "manifest fixture holds cases");
    for case in cases.iter() {
        let name: String = string_field(case, "name");
        let operation: String = string_field(case, "operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        match operation.as_str() {
            "obligation-of" => {
                let value = js_value_of(&input["value"]);
                let mut stderr: Vec<u8> = Vec::new();
                let parsed =
                    obligation_of_into(&value, &mut stderr);
                let mut result_items: Vec<Value> = Vec::new();
                if let Some(obligation) = parsed {
                    result_items.push(obligation_value(&obligation));
                }
                let mut actual: Map<String, Value> = Map::new();
                actual.insert("result".to_string(), Value::Array(result_items));
                actual.insert("stderr".to_string(), Value::Array(lines_of_bytes(&stderr)));
                let root: &Path = Path::new("");
                assert_json_matches(
                    name.as_str(),
                    root,
                    &Value::Object(actual),
                    expected,
                );
            }
            "obligation-identity" => {
                let obligation = obligation_of_value(&input["obligation"]);
                let actual: Value = Value::String(obligation_identity(&obligation));
                let root: &Path = Path::new("");
                assert_json_matches(name.as_str(), root, &actual, expected);
            }
            "manifested" => {
                let root = scratch("manifest-read-");
                materialize(root.path(), input);
                let directory_relative: String = string_field(input, "directory");
                let directory: PathBuf = root.path().join(directory_relative.as_str());
                let mut stderr: Vec<u8> = Vec::new();
                let read = manifested_into(
                    directory.to_string_lossy().as_ref(),
                    &mut stderr,
                )
                .expect("manifested returns a state");
                assert_json_matches(
                    name.as_str(),
                    root.path(),
                    &manifested_value(&read),
                    expected,
                );
            }
            "start-evidence-of" => {
                let root = scratch("manifest-start-");
                materialize(root.path(), input);
                let directory: PathBuf = root.path().join("campaign");
                let actual: Value = match start_evidence_of(
                    directory.to_string_lossy().as_ref(),
                ) {
                    Ok(StartEvidence::Started) => {
                        let mut object: Map<String, Value> = Map::new();
                        object.insert(
                            "result".to_string(),
                            Value::String("started".to_string()),
                        );
                        Value::Object(object)
                    }
                    Ok(StartEvidence::NotStarted) => {
                        let mut object: Map<String, Value> = Map::new();
                        object.insert(
                            "result".to_string(),
                            Value::String("not-started".to_string()),
                        );
                        Value::Object(object)
                    }
                    Ok(StartEvidence::Unknown) => {
                        let mut object: Map<String, Value> = Map::new();
                        object.insert(
                            "result".to_string(),
                            Value::String("unknown".to_string()),
                        );
                        Value::Object(object)
                    }
                    Err(error) => {
                        let mut object: Map<String, Value> = Map::new();
                        object.insert("error".to_string(), error_value(&error));
                        Value::Object(object)
                    }
                };
                assert_json_matches(name.as_str(), root.path(), &actual, expected);
            }
            "exists" => {
                let root = scratch("manifest-exists-");
                materialize(root.path(), input);
                let relative: String = string_field(input, "relative");
                let file: PathBuf = root.path().join(relative.as_str());
                let found: bool = exists(file.to_string_lossy().as_ref())
                    .expect("exists returns a bool");
                let actual: Value = Value::Bool(found);
                assert_json_matches(name.as_str(), root.path(), &actual, expected);
            }
            other => panic!("manifest fixture operation {other} is not known"),
        }
    }
}
