//! What:
//!  Shared replay types and the fixture case driver.
//! Why:
//!  Every fixture file runs through one driver that compares values,
//!  errors and filesystem state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) await replay(testCase);
//! ```

/// What:
///  `CampaignRecordError` is the error returned by the production operations under replay.
/// Why:
///  Rejected cases compare its JavaScript class name,
///  Node code and exact message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expect(error).toBeInstanceOf(CargoMutantsToolingError);
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_error::CampaignRecordError;
/// What:
///  `JsValue` is the ordered JSON result tree the driver compares.
/// Why:
///  Successful cases compare returned values against captured expected values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // assert.deepEqual(actual, expected)
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsValue;
/// What:
///  `compare_filesystem` compares observed files,
///  directories and modes with the fixture outcome.
/// Why:
///  Every case asserts the complete filesystem state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // assert.deepEqual(files, expected.files)
/// ```
use super::filesystem_state_comparison::{
    compare_filesystem,
    setup_case,
};
/// What:
///  `convert_serde_json`,
///  `js_values_equal`,
///  `normalize_root` and `root_text` convert and compare fixture values.
/// Why:
///  The driver reads serde_json fields and compares ordered values with root normalization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // assert.deepEqual(normalized, expected)
/// ```
use super::json_value_comparison::{
    convert_serde_json,
    js_values_equal,
    normalize_root,
    root_text,
};
/// What:
///  `Path` names the disposable case root.
/// Why:
///  Each case runs in its own temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const root = await mkdtempDisposable(...);
/// ```
use std::path::Path;
/// What:
///  `fs` creates the shared temporary parent directory.
/// Why:
///  Cargo's target temporary folder must exist before a case directory is created inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await mkdir(targetTmp, { recursive: true });
/// ```
use std::fs;

/// What:
///  `OperationOutcome` is one production operation's result for a fixture case.
/// Why:
///  Fixture cases compare either a returned JSON value or a typed failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OperationOutcome = { ok: true; value: unknown } | { ok: false; error: Error };
/// ```
pub enum OperationOutcome {
    /// The operation returned a JSON value.
    Value(JsValue),
    /// The operation failed with the shared record error.
    Error(CampaignRecordError),
}

/// What:
///  `FixtureOperation` is one operation name in the committed corpus.
/// Why:
///  Replay selects the production function matching that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Operation = (input: Record<string, unknown>, root: Path) => Promise<unknown>;
/// ```
pub type FixtureOperation =
    fn(&serde_json::Value, &Path) -> OperationOutcome;

/// What:
///  `require_string` borrows a required string field from a fixture object.
/// Why:
///  Every fixture case names its id and operation,
///  and an absent field is a fixture defect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requireString(object, key): string { if (typeof object[key] !== 'string') throw ...; return object[key]; }
/// ```
pub fn require_string<'a>(
    object: &'a serde_json::Value,
    key: &str,
) -> &'a str {
    match object.get(key).and_then(serde_json::Value::as_str) {
        Some(text) => {
            return text;
        }
        None => {
            panic!("fixture field {key} must be a string");
        }
    }
}

/// What:
///  `replay_fixture(fixture_text: &str, operations: &[(&str, FixtureOperation)])` runs every case of one fixture file.
/// Why:
///  Each committed fixture file is one test over its captured cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // for (const testCase of fixture.cases) await replayCase(testCase);
/// ```
pub fn replay_fixture(
    fixture_text: &str,
    operations: &[(&str, FixtureOperation)],
) {
    // What: Parse the fixture file with serde_json for lookup by field name.
    // Why:
    //  The case driver reads setup,
    //  input,
    //  expected and id from the fixture document.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(fixtureText);
    // ```
    let fixture: serde_json::Value = serde_json::from_str(fixture_text)
        .expect("committed fixture is valid JSON");
    let cases = fixture
        .get("cases")
        .and_then(serde_json::Value::as_array)
        .expect("fixture holds cases");
    assert!(!cases.is_empty(), "fixture must hold captured cases");
    let base: &Path = Path::new(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(base).expect("Cargo target temporary directory exists");
    for case in cases {
        let case_id = require_string(case, "id");
        let operation_name = require_string(case, "operation");
        let setup = case.get("setup").expect("case holds setup");
        let input = case.get("input").expect("case holds input");
        let expected = case.get("expected").expect("case holds expected");
        let directory = tempfile::tempdir_in(base).expect("fixture case directory is created");
        let root = directory.path();
        setup_case(root, setup);
        let operation = operations
            .iter()
            .find(|(name, _handler)| return *name == operation_name);
        let Some((_name, handler)) = operation else {
            panic!("case {case_id} names an unregistered operation {operation_name}");
        };
        let outcome = handler(input, root);
        let root_string = root_text(root);
        match expected.get("error") {
            Some(expected_error) => {
                let Some(actual_error) = (match &outcome {
                    OperationOutcome::Error(error) => Some(error),
                    OperationOutcome::Value(_value) => None,
                }) else {
                    panic!("case {case_id} should reject");
                };
                let expected_name = require_string(expected_error, "name");
                assert_eq!(
                    actual_error.name(),
                    expected_name,
                    "error name differs in {case_id}"
                );
                let expected_code = expected_error
                    .get("code")
                    .and_then(serde_json::Value::as_str);
                assert_eq!(
                    actual_error.code(),
                    expected_code,
                    "error code differs in {case_id}"
                );
                let expected_message = require_string(expected_error, "message");
                let actual_message = actual_error.to_string();
                // What: Compare the message verbatim unless the corpus normalized it.
                // Why:
                //  System and JSON.parse messages were normalized at capture.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (expectedMessage.startsWith('<')) assert.ok(actualMessage); else assert.equal(actualMessage, expectedMessage);
                // ```
                if expected_message == "<system error message>"
                    || expected_message == "<JSON.parse error>"
                {
                    assert!(
                        !actual_message.is_empty(),
                        "normalized message must be nonempty in {case_id}"
                    );
                } else {
                    let normalized_message = actual_message.replace(&root_string, "<root>");
                    assert_eq!(
                        normalized_message, expected_message,
                        "error message differs in {case_id}"
                    );
                }
            }
            None => {
                let Some(actual_value) = (match &outcome {
                    OperationOutcome::Value(value) => Some(value),
                    OperationOutcome::Error(_error) => None,
                }) else {
                    let error = match &outcome {
                        OperationOutcome::Error(error) => error,
                        OperationOutcome::Value(_value) => unreachable!(),
                    };
                    panic!("case {case_id} should return a value but failed: {error}");
                };
                let expected_value = convert_serde_json(
                    expected.get("value").expect("case holds expected value"),
                );
                let normalized_value = normalize_root(actual_value, &root_string);
                assert!(
                    js_values_equal(&normalized_value, &expected_value),
                    "value differs in {case_id}: actual {} expected {}",
                    monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact(&normalized_value),
                    monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact(&expected_value)
                );
            }
        }
        compare_filesystem(root, expected, case_id);
    }
}
