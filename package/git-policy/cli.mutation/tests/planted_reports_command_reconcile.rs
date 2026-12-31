//! Replay the captured planted reports command cases against the Rust port.
//!
//! What:
//!  Runs every captured case through the reusable operation with an injected inspector,
//!  runs the isolated cases through the real binary,
//!  and checks a record published during inspection still validates.
//! Why:
//!  The captured TypeScript behavior is the durable oracle for the port.

use monochromatic_empty_home as _;

/// Import the shared fixture readers and disposable-tree helpers.
#[path = "planted_reports_command_support/planted_reports_command_fixture.rs"]
mod planted_reports_command_fixture;

/// Import the operation and binary runners with documented normalization.
#[path = "planted_reports_command_support/planted_reports_command_observe.rs"]
mod planted_reports_command_observe;

/// Import the fixture readers and disposable-tree helpers.
use crate::planted_reports_command_fixture::{
    cases,
    first_obligation_manifest_text,
    first_passing_record_text,
    fixture,
    scratch,
    text,
};
/// Import the runners and normalized observation record.
use crate::planted_reports_command_observe::{
    ObservedCase,
    observe_binary,
    observe_operation,
};
/// Import the shared unit state record used by the late-record inspector.
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
/// Import the planted-evidence refusal type used by the late-record inspector.
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
/// Import the reusable reconcile operation used by the late-record test.
use git_policy_cli_mutation::planted_reports_command_reconcile::reconcile_planted_controls_into;
/// Import the parsed JSON value type.
use serde_json::Value;
/// Import the file operations used by the late-record test.
use std::fs;

/// Names of the captured cases the real binary can run through the inert `systemctl` stand-in.
///
/// What:
///  Every selected case either needs no unit inspection or expects an ended or empty answer.
/// Why:
///  The native `/bin/true` symlink answers empty state and invocation,
///  so pending cases stay with the injected-inspector replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const binaryCaseNames: readonly string[] = [...];
/// ```
const BINARY_CASE_NAMES: [&str; 15] = [
    "accepted-empty-evidence-root",
    "rejected-absent-evidence-root",
    "rejected-unreadable-evidence-root",
    "accepted-ignores-unrelated-and-non-directory-prefix-names",
    "rejected-nothing-recognized-prints-the-empty-line",
    "accepted-validated-with-proof",
    "rejected-unvalidated-after-unit-ended",
    "rejected-reused-unit-invocation-is-not-pending",
    "rejected-invalid-torn-manifest",
    "rejected-invalid-missing-manifest-after-container-started",
    "rejected-invalid-malformed-obligation",
    "rejected-corrupted-proof-torn-record",
    "rejected-corrupted-proof-wrong-controls",
    "rejected-corrupted-proof-larger-limits",
    "accepted-all-validated-exits-zero",
];

/// Compare one observed run with the case's captured expectation.
///
/// What:
///  Asserts status,
///  normalized stdout and normalized stderr while naming the case on failure.
/// Why:
///  Operation and binary replays share one comparison rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(observed, { status: expected.status, stdout: expected.stdout, stderr: expected.stderr });
/// ```
fn assert_case_matches(
    case_name: &str,
    observed: &ObservedCase,
    expected: &Value,
) {
    let expected_status: i64 = expected["status"]
        .as_i64()
        .expect("expected status is a whole number");
    let expected_stdout: String = text(expected, "stdout");
    let expected_stderr: String = text(expected, "stderr");
    assert_eq!(
        observed.status, expected_status,
        "case {case_name}: exit status differs"
    );
    assert_eq!(
        observed.stdout, expected_stdout,
        "case {case_name}: stdout differs"
    );
    assert_eq!(
        observed.stderr, expected_stderr,
        "case {case_name}: stderr differs"
    );
}

/// Replay every captured reconcile case through the reusable operation.
///
/// What:
///  Materializes each case under a disposable root,
///  injects its unit answers and compares status and both streams.
/// Why:
///  Captured cases with pending units must run without asking a host unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.cases) assert.deepEqual(await run(testCase), testCase.expected);
/// ```
#[test]
fn planted_reports_command_fixture_matches_captured_cases() {
    let fixture_value: Value = fixture();
    let all_cases: &Vec<Value> = cases(&fixture_value);
    assert!(!all_cases.is_empty(), "the reconcile fixture holds cases");
    for case in all_cases.iter() {
        let case_name: String = text(case, "name");
        assert_eq!(
            text(case, "operation"),
            "reconcile-planted-controls",
            "case {case_name}: operation is the reconcile operation"
        );
        let observed: ObservedCase = observe_operation(case);
        let expected: &Value = &case["expected"];
        assert_case_matches(case_name.as_str(), &observed, expected);
    }
}

/// Run the selectable captured cases through the real reconcile binary.
///
/// What:
///  Uses a disposable working directory,
///  an isolated home and runtime directory,
///  and a native `systemctl` symlink to `/bin/true`.
/// Why:
///  The binary's path resolution and exit status must agree with the captured command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const name of binaryCaseNames) assert.deepEqual(runBinary(caseOf(name)), caseOf(name).expected);
/// ```
#[test]
fn planted_reports_command_binary_matches_isolated_cases() {
    let fixture_value: Value = fixture();
    let all_cases: &Vec<Value> = cases(&fixture_value);
    let mut ran: usize = 0;
    for case in all_cases.iter() {
        let case_name: String = text(case, "name");
        if !BINARY_CASE_NAMES.contains(&case_name.as_str()) {
            continue;
        }
        let observed: ObservedCase = observe_binary(case);
        let expected: &Value = &case["expected"];
        assert_case_matches(case_name.as_str(), &observed, expected);
        ran += 1;
    }
    assert_eq!(
        ran,
        BINARY_CASE_NAMES.len(),
        "every named binary case exists in the fixture"
    );
}

/// Show that a proof record published during unit inspection validates the obligation.
///
/// What:
///  Writes the captured manifest beside an absent record,
///  publishes the captured record inside the inspector callback,
///  and checks the operation reports the obligation validated.
/// Why:
///  The shared validator looks for proof again after the unit is seen to have ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inspect = async () => { await writeFile(recordPath, recordText); return goneUnit; };
/// expect((await validatePlanted({ ..., inspect })).map((v) => v.state)).toEqual(['validated']);
/// ```
#[test]
fn planted_reports_command_validates_a_record_published_during_inspection() {
    let fixture_value: Value = fixture();
    let manifest_text: String = first_obligation_manifest_text(&fixture_value);
    let record_text: String = first_passing_record_text(&fixture_value);
    let root = scratch("reconcile-late-record-");
    let campaign: std::path::PathBuf = root
        .path()
        .join("target")
        .join("verification")
        .join("native-mutation-campaign");
    fs::create_dir_all(campaign.as_path()).expect("the campaign directory is made");
    fs::write(campaign.join("manifest.json"), manifest_text).expect("the manifest is written");
    let record_path: std::path::PathBuf = campaign.join("planted-controls-passed.json");
    let mut inspect = |_unit: &str| -> Result<UnitState, PlantedEvidenceError> {
        fs::write(record_path.as_path(), record_text.as_str()).expect("the late record is written");
        return Ok(UnitState {
            state: String::new(),
            invocation: String::new(),
        });
    };
    let evidence_root: std::path::PathBuf = root.path().join("target").join("verification");
    let evidence_root_text: String = evidence_root.to_string_lossy().into_owned();
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let outcome = reconcile_planted_controls_into(
        evidence_root_text.as_str(),
        "native-mutation-",
        &mut inspect,
        &mut stdout,
        &mut stderr,
    )
    .expect("reconciliation returns validations");
    assert_eq!(outcome.exit_code(), 0, "the late record validates");
    assert_eq!(outcome.validations.len(), 1, "one validation is reported");
    assert_eq!(
        outcome.validations[0].state_name(),
        "validated",
        "the obligation state is validated"
    );
}
