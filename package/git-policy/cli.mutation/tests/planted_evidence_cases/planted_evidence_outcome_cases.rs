//! Replay the captured planted run judge cases.
//!
//! What:
//!  Checks every outcome fixture case against `judge_planted_run`.
//! Why:
//!  Noticed,
//!  unnoticed and build-failed verdicts,
//!  including rejected line shapes,
//!  stay fixed before any removal.

use crate::planted_evidence_support::{
    assert_json_matches,
    fixture_cases,
    load_fixture,
    string_field,
};
use git_policy_cli_mutation::planted_evidence_outcome::{
    PlantedRunInput,
    PlantedRunVerdict,
    judge_planted_run,
};
use serde_json::{
    Map,
    Value,
};

/// Build the fixture JSON shape of one verdict.
///
/// What:
///  Converts the typed verdict into the captured object.
/// Why:
///  Fixture expected values use the TypeScript object shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'noticed' } | { kind: 'not-noticed' } | { kind: 'build-failed', detail }
/// ```
fn verdict_value(verdict: &PlantedRunVerdict) -> Value {
    let mut object: Map<String, Value> = Map::new();
    match verdict {
        PlantedRunVerdict::Noticed => {
            object.insert("kind".to_string(), Value::String("noticed".to_string()));
        }
        PlantedRunVerdict::NotNoticed => {
            object.insert("kind".to_string(), Value::String("not-noticed".to_string()));
        }
        PlantedRunVerdict::BuildFailed {
            detail,
        } => {
            object.insert(
                "kind".to_string(),
                Value::String("build-failed".to_string()),
            );
            object.insert("detail".to_string(), Value::String(detail.clone()));
        }
    }
    return Value::Object(object);
}

#[test]
fn outcome_fixture_matches_every_captured_verdict() {
    let fixture: Value = load_fixture("outcome");
    let cases: &Vec<Value> = fixture_cases(&fixture);
    assert!(!cases.is_empty(), "outcome fixture holds cases");
    for case in cases.iter() {
        let name: String = string_field(case, "name");
        let input: &Value = &case["input"];
        let output: String = string_field(input, "output");
        let failing: String = string_field(input, "failing");
        let status: Option<i32> = input.get("status").map(|value| {
            return value
                .as_i64()
                .expect("status is a whole number")
                .try_into()
                .expect("status fits i32");
        });
        let verdict: PlantedRunVerdict = judge_planted_run(&PlantedRunInput {
            output: output.as_str(),
            status,
            failing: failing.as_str(),
        });
        let root: &std::path::Path = std::path::Path::new("");
        assert_json_matches(
            name.as_str(),
            root,
            &verdict_value(&verdict),
            &case["expected"],
        );
    }
}
