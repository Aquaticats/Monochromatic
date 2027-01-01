//! What:
//!  Captured-fixture controls for the push rejection surfacing decision.
//! Why:
//!  The committed cases cover every case of `push-rejection.unit.test.ts`
//!  and the rejection text boundaries of both wrapper failure lines.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // push-rejection.unit.test.ts cases
//! ```

use crate::concurrent_git_read_push_rejection::{
    NON_FAST_FORWARD,
    PUSH_FAILED_NOTE,
    RECONCILE_FAILED_LINE,
    rejection_reached_person,
};
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    AuxiliaryRecord,
};
use serde_json::Value;

/// What:
///  Read the committed push rejection fixture document.
/// Why:
///  One file holds the captured constants and every decision case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('push-rejection-cases.json', 'utf8'))
/// ```
fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-git-read/push-rejection-cases.json"
    ))
    .expect("the push rejection reference fixture is JSON");
}

/// What:
///  Check constants and every captured rejection decision case.
/// Why:
///  Own stderr,
///  later non-foreign attempts,
///  wrapper auxiliaries and partial notes must match the TypeScript answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(rejectionReachedPerson(input)).toBe(expected)
/// ```
#[test]
fn push_rejection_cases_match_captured_fixture() {
    let root: Value = fixture();
    assert_eq!(
        root["constants"]["nonFastForward"].as_str(),
        Some(NON_FAST_FORWARD)
    );
    assert_eq!(
        root["constants"]["pushFailedNote"].as_str(),
        Some(PUSH_FAILED_NOTE)
    );
    assert_eq!(
        root["constants"]["reconcileFailedLine"].as_str(),
        Some(RECONCILE_FAILED_LINE)
    );
    let cases: &Vec<Value> = root["cases"]
        .as_array()
        .expect("rejection cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case has a name");
        let attempt: AttemptRecord = serde_json::from_value(test_case["input"]["attempt"].clone())
            .expect("attempt record parses");
        let attempts: Vec<AttemptRecord> =
            serde_json::from_value(test_case["input"]["attempts"].clone())
                .expect("attempt records parse");
        let auxiliaries: Vec<AuxiliaryRecord> =
            serde_json::from_value(test_case["input"]["auxiliaries"].clone())
                .expect("auxiliary records parse");
        let expected: bool = test_case["expected"]
            .as_bool()
            .expect("expected answer is a boolean");
        let actual: bool =
            rejection_reached_person(&attempt, attempts.as_slice(), auxiliaries.as_slice());
        assert_eq!(actual, expected, "{name}");
    }
}
