//! Replay of the workflow gate proof baseline cases.
//!
//! What:
//!  Runs the baseline proof decision on disposable gate evidence and compares the decision and error mapping.
//! Why:
//!  The workflow must accept,
//!  reject and refuse gate proof through the shared reader exactly as the captured script does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases.filter((c) => c.operation === 'baseline')) compare(await definition.baselineProof(testCase), testCase.expected);
//! ```

/// Import the recording effects setup and workflow builder.
use crate::run_git_container_campaign_case_workflow::{
    build_case_workflow,
    recording_effects,
};
/// Import fixture readers and comparison helpers.
use crate::run_git_container_campaign_fixture_values::{
    assert_json_equal,
    materialize_case,
    normalize_value,
    repository_root_text,
    strings,
    text,
};
/// Import JSON values and maps.
use serde_json::{
    Map,
    Value,
};

/// Convert a text list to a JSON array value.
fn strings_json(items: &[String]) -> Value {
    return Value::Array(
        items
            .iter()
            .map(|item| return Value::String(item.clone()))
            .collect(),
    );
}

/// Build the captured value of one baseline proof result.
fn result_value(
    outcome: Result<
        Vec<String>,
        git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError,
    >,
    lines: &[String],
    errors: &[String],
) -> Value {
    let mut value: Map<String, Value> = Map::new();
    value.insert(String::from("lines"), strings_json(lines));
    value.insert(String::from("stderr"), strings_json(errors));
    match outcome {
        Ok(found) => {
            value.insert(String::from("ok"), Value::Bool(true));
            value.insert(String::from("value"), strings_json(found.as_slice()));
        }
        Err(error) => {
            value.insert(String::from("ok"), Value::Bool(false));
            let mut error_object: Map<String, Value> = Map::new();
            error_object.insert(
                String::from("name"),
                Value::String(String::from(error.name())),
            );
            error_object.insert(
                String::from("message"),
                Value::String(String::from(error.message())),
            );
            if let Some(code) = error.code() {
                error_object.insert(String::from("code"), Value::String(String::from(code)));
            }
            value.insert(String::from("error"), Value::Object(error_object));
        }
    }
    return Value::Object(value);
}

/// Replay every baseline proof case.
pub fn replay(fixture: &Value) {
    let cases = fixture["cases"]
        .as_array()
        .expect("fixture cases are an array");
    for test_case in cases {
        if text(test_case, "operation") != "baseline" {
            continue;
        }
        let id: &str = text(test_case, "id");
        let case_input: &Value = &test_case["input"];
        let folder = materialize_case(case_input);
        let root_text: String = folder.path().to_string_lossy().into_owned();
        let repo_root: String = repository_root_text();
        let (state, effects) = recording_effects(fixture, case_input);
        let workflow = build_case_workflow(case_input, folder.path(), effects)
            .expect("a baseline case composes");
        let outcome = workflow
            .hooks
            .baseline_proof_decision(text(case_input, "baseImage"));
        let actual = result_value(
            outcome,
            state.lines_snapshot().as_slice(),
            state.errors_snapshot().as_slice(),
        );
        let normalized: Value = normalize_value(&actual, root_text.as_str(), repo_root.as_str());
        let mut expected: Value = test_case["expected"].clone();
        let expected_lines = strings(&expected["lines"]);
        let mut actual_compare: Value = normalized.clone();
        if !expected_lines.is_empty() {
            if let Some(map) = actual_compare.as_object_mut() {
                map.remove("lines");
            }
            if let Some(map) = expected.as_object_mut() {
                map.remove("lines");
            }
        }
        assert_json_equal(&actual_compare, &expected, id);
    }
}
