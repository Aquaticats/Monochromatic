//! Replay the captured planted-controls proof lookup cases.
//!
//! What:
//!  Checks accepted records,
//!  pass-one records,
//!  limit comparisons and every rejected record shape.
//! Why:
//!  A record of another image,
//!  control table,
//!  judge or smaller bounds must never prove a campaign.

use crate::planted_evidence_support::{
    assert_json_matches,
    controls_of_value,
    error_value,
    fixture_cases,
    limits_of,
    load_fixture,
    materialize,
    normalize_string,
    scratch,
    string_field,
};
use git_policy_cli_mutation::planted_evidence_proof::passing_planted_controls_into;
use git_policy_cli_mutation::planted_evidence_record::controls_key_of;
use serde_json::{
    Map,
    Value,
};
use std::path::Path;

/// Collect actual stdout lines normalized and sorted as the fixture lists them.
///
/// What:
///  Splits buffer lines,
///  applies documented normalization and sorts them.
/// Why:
///  The TypeScript reference checks directories concurrently,
///  so fixtures sort proof stdout lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// captured.logs.map(line => normalize(line)).toSorted()
/// ```
fn normalized_stdout(
    root: &Path,
    bytes: &[u8],
) -> Vec<Value> {
    let text: String = String::from_utf8_lossy(bytes).into_owned();
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        lines.push(normalize_string(root, line));
    }
    lines.sort();
    let mut values: Vec<Value> = Vec::new();
    for line in lines.iter() {
        values.push(Value::String(line.clone()));
    }
    return values;
}

/// Build the fixture JSON shape of a successful or rejected proof lookup.
///
/// What:
///  Combines the lookup result or error with sorted captured stdout.
/// Why:
///  Proof fixture cases share this object shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { result: [...], stdout } | { error, stdout }
/// ```
fn proof_value(
    root: &Path,
    result: Result<
        Vec<String>,
        git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError,
    >,
    stdout_bytes: &[u8],
) -> Value {
    let mut object: Map<String, Value> = Map::new();
    match result {
        Ok(paths) => {
            let mut entries: Vec<Value> = Vec::new();
            for path in paths.iter() {
                entries.push(Value::String(path.clone()));
            }
            object.insert("result".to_string(), Value::Array(entries));
        }
        Err(error) => {
            object.insert("error".to_string(), error_value(&error));
        }
    }
    object.insert(
        "stdout".to_string(),
        Value::Array(normalized_stdout(root, stdout_bytes)),
    );
    return Value::Object(object);
}

#[test]
fn proof_fixture_matches_accepted_and_rejected_records() {
    let fixture: Value = load_fixture("proof");
    let cases: &Vec<Value> = fixture_cases(&fixture);
    assert!(!cases.is_empty(), "proof fixture holds cases");
    for case in cases.iter() {
        let name: String = string_field(case, "name");
        let input: &Value = &case["input"];
        let root = scratch("proof-");
        materialize(root.path(), input);
        let evidence_root_relative: String = string_field(input, "evidenceRoot");
        let evidence_root = root.path().join(evidence_root_relative.as_str());
        let evidence_prefix: String = string_field(input, "evidencePrefix");
        let image: String = string_field(input, "image");
        let limits = limits_of(&input["limits"]);
        let controls = controls_of_value(&input["controls"]);
        let key = controls_key_of(controls.as_slice());
        let harness: String = string_field(input, "harness");
        let mut stdout: Vec<u8> = Vec::new();
        let result = passing_planted_controls_into(
            evidence_root.to_string_lossy().as_ref(),
            evidence_prefix.as_str(),
            image.as_str(),
            &limits,
            &key,
            harness.as_str(),
            &mut stdout,
        );
        let actual: Value = proof_value(root.path(), result, stdout.as_slice());
        assert_json_matches(name.as_str(), root.path(), &actual, &case["expected"]);
    }
}
