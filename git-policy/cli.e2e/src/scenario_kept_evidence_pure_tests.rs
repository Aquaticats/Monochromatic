//! What:
//!  Captured-fixture controls for the pure kept-evidence readers and judgement.
//! Why:
//!  The TypeScript corpus pins names,
//!  tokens,
//!  log parsing,
//!  recovery lines and the judgement details.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // pure cases from fixtures/scenario-kept-evidence/pure_cases.json
//! ```

use crate::scenario_kept_evidence_constants::{
    KEPT_REFERENCE_NAMESPACE,
    KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH,
    KEPT_REFERENCE_RESCUE_SUFFIX,
    PRUNED_KEPT_REFERENCE_LOG_NAME,
    SCRATCH_REFERENCE_NAMESPACE,
};
use crate::scenario_kept_evidence_judge::judge_kept_references;
use crate::scenario_kept_evidence_names_and_tokens::{
    attempt_tokens_in_subject,
    is_kept_reference_name,
    subject_carries_one_of_attempt_tokens,
};
use crate::scenario_kept_evidence_pruned_log::parse_pruned_kept_references;
use crate::scenario_kept_evidence_recovery_log::{
    parse_kept_recovery_log,
    recovered_kept_reference_identities,
};
use crate::scenario_kept_evidence_types::{
    KeptReferenceVerdictInput,
    RecoveredKeptIdentityInput,
};
use serde::{
    Deserialize,
    Serialize,
};
use serde_json::Value;

/// The committed pure-case fixture document.
fn pure_cases_fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/scenario-kept-evidence/pure_cases.json"
    ))
    .expect("the kept-evidence pure reference fixture is JSON");
}

#[derive(Deserialize)]
struct NameInput {
    name: String,
}

#[derive(Deserialize)]
struct SubjectInput {
    subject: String,
}

#[derive(Deserialize)]
struct SubjectTokensInput {
    subject: String,
    tokens: Vec<String>,
}

#[derive(Deserialize)]
struct TextInput {
    text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ServiceLogInput {
    service_log: String,
}

/// Compare one successful value with the fixture's expected JSON.
fn assert_ok<T: Serialize>(
    actual: Result<T, String>,
    expected: &Value,
    name: &str,
) {
    let expected_value: &Value = expected.get("ok").expect("an accepted case carries ok");
    let actual_value: Value = match actual {
        Ok(value) => serde_json::to_value(value).expect("the actual value serializes as JSON"),
        Err(error) => panic!("{name}: expected success but got rejection {error}"),
    };
    assert_eq!(&actual_value, expected_value, "{name}");
}

/// Compare one rejection message with the fixture's expected error text.
fn assert_error(
    actual: Result<impl std::fmt::Debug, String>,
    expected: &Value,
    name: &str,
) {
    let expected_error: &str = expected
        .get("error")
        .and_then(Value::as_str)
        .expect("a rejected case carries error text");
    let actual_error: String = match actual {
        Ok(value) => panic!("{name}: expected rejection but got {value:?}"),
        Err(error) => error,
    };
    if expected_error == "invalid JSON" {
        assert!(
            actual_error.starts_with("invalid JSON"),
            "{name}: unexpected JSON rejection {actual_error}"
        );
        return;
    }
    assert_eq!(actual_error, expected_error, "{name}");
}

/// Check every pure fixture case against its operation.
#[test]
fn pure_cases_match_captured_fixture() {
    let document: Value = pure_cases_fixture();
    let cases: &Vec<Value> = document["cases"]
        .as_array()
        .expect("pure cases are an array");
    assert!(!cases.is_empty(), "the fixture holds pure cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case has a name");
        let operation: &str = case["operation"].as_str().expect("case has an operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        match operation {
            "constants" => {
                let ok: &Value = expected.get("ok").expect("constants case carries ok");
                assert_eq!(
                    ok["SCRATCH_REFERENCE_NAMESPACE"], SCRATCH_REFERENCE_NAMESPACE,
                    "{name}"
                );
                assert_eq!(
                    ok["KEPT_REFERENCE_NAMESPACE"], KEPT_REFERENCE_NAMESPACE,
                    "{name}"
                );
                assert_eq!(
                    ok["KEPT_REFERENCE_RESCUE_SUFFIX"], KEPT_REFERENCE_RESCUE_SUFFIX,
                    "{name}"
                );
                assert_eq!(
                    ok["PRUNED_KEPT_REFERENCE_LOG_NAME"], PRUNED_KEPT_REFERENCE_LOG_NAME,
                    "{name}"
                );
                assert_eq!(
                    ok["KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH"],
                    KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH,
                    "{name}"
                );
            }
            "isKeptReferenceName" => {
                let parsed: NameInput =
                    serde_json::from_value(input.clone()).expect("the name input parses");
                let actual: Value = Value::Bool(is_kept_reference_name(parsed.name.as_str()));
                assert_eq!(
                    &actual,
                    expected.get("ok").expect("ok is present"),
                    "{name}"
                );
            }
            "attemptTokensInSubject" => {
                let parsed: SubjectInput =
                    serde_json::from_value(input.clone()).expect("the subject input parses");
                let actual: Value =
                    serde_json::to_value(attempt_tokens_in_subject(parsed.subject.as_str()))
                        .expect("token list serializes");
                assert_eq!(
                    &actual,
                    expected.get("ok").expect("ok is present"),
                    "{name}"
                );
            }
            "subjectCarriesOneOfAttemptTokens" => {
                let parsed: SubjectTokensInput =
                    serde_json::from_value(input.clone()).expect("the token input parses");
                let actual: Value = Value::Bool(subject_carries_one_of_attempt_tokens(
                    parsed.subject.as_str(),
                    parsed.tokens.as_slice(),
                ));
                assert_eq!(
                    &actual,
                    expected.get("ok").expect("ok is present"),
                    "{name}"
                );
            }
            "parsePrunedKeptReferences" => {
                let parsed: TextInput =
                    serde_json::from_value(input.clone()).expect("the log text input parses");
                let outcome = parse_pruned_kept_references(parsed.text.as_str());
                if expected.get("ok").is_some() {
                    assert_ok(outcome, expected, name);
                } else {
                    assert_error(outcome, expected, name);
                }
            }
            "parseKeptRecoveryLog" => {
                let parsed: ServiceLogInput =
                    serde_json::from_value(input.clone()).expect("the service log input parses");
                let actual: Value =
                    serde_json::to_value(parse_kept_recovery_log(parsed.service_log.as_str()))
                        .expect("recovery entries serialize");
                assert_eq!(
                    &actual,
                    expected.get("ok").expect("ok is present"),
                    "{name}"
                );
            }
            "recoveredKeptReferenceIdentities" => {
                let parsed: RecoveredKeptIdentityInput =
                    serde_json::from_value(input.clone()).expect("the recovered input parses");
                let actual: Value =
                    serde_json::to_value(recovered_kept_reference_identities(&parsed))
                        .expect("recovered identities serialize");
                assert_eq!(
                    &actual,
                    expected.get("ok").expect("ok is present"),
                    "{name}"
                );
            }
            "judgeKeptReferences" => {
                let parsed: KeptReferenceVerdictInput =
                    serde_json::from_value(input.clone()).expect("the verdict input parses");
                let actual: Value = serde_json::to_value(judge_kept_references(&parsed))
                    .expect("judgement expectations serialize");
                assert_eq!(
                    &actual,
                    expected.get("ok").expect("ok is present"),
                    "{name}"
                );
            }
            other => panic!("unknown pure operation {other} in {name}"),
        }
    }
}
