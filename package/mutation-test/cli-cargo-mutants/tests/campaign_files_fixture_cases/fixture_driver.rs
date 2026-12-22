//! What:
//!  The fixture case driver that compares one replayed operation with its captured outcome.
//! Why:
//!  Every fixture file shares setup materialization,
//!  result and error comparison and complete filesystem checking.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Import the case context and tree collection.
use super::fixture_context_and_tree::{
    CaseContext,
    TreeState,
};
/// Import value conversion,
///  normalization,
///  equality and fixture input helpers.
use super::fixture_value_helpers::{
    convert_serde_json,
    js_values_equal,
    normalize_js_value,
};
/// Import the unified error returned by ported operations.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_errors::CampaignFilesError;
/// Import ordered JSON values and their compact renderer for failure messages.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsValue;
/// Import the compact writer for readable assertion messages.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact;
/// Import serde JSON values for fixture documents.
use serde_json::Value;
/// Import filesystem metadata permissions for observed modes.
use std::fs;
use std::os::unix::fs::PermissionsExt;
/// Import path types for the disposable case base.
use std::path::Path;

/// What:
///  `OperationOutcome` is one replayed operation's returned JSON value or typed failure.
/// Why:
///  A fixture case compares either `expected.value` or `expected.error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: true; value: unknown } | { ok: false; error: Error };
/// ```
pub enum OperationOutcome {
    /// The operation returned a JSON value.
    Value(JsValue),
    /// The operation returned the unified typed failure.
    Error(CampaignFilesError),
}

/// What:
///  `FixtureOperation` is one named replay handler.
/// Why:
///  Each corpus operation maps to one production call with typed inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Operation = (input, context) => unknown;
/// ```
pub type FixtureOperation = fn(&Value, &CaseContext) -> OperationOutcome;

/// What:
///  `replay_fixture(fixture_text, operations)` replays every case of one corpus file.
/// Why:
///  The nextest suite calls one entry point per committed fixture group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // for (const testCase of fixture.cases) await replay(testCase);
/// ```
pub fn replay_fixture(
    fixture_text: &str,
    operations: &[(&str, FixtureOperation)],
) {
    let fixture: Value = serde_json::from_str(fixture_text).expect("fixture is valid JSON");
    let cases = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("fixture holds cases");
    assert!(!cases.is_empty(), "fixture must hold captured cases");
    let base: &Path = Path::new(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(base).expect("Cargo target temporary directory exists");
    for case in cases {
        let case_id: String = case
            .get("id")
            .and_then(Value::as_str)
            .expect("case holds an id")
            .to_owned();
        let operation_name: String = case
            .get("operation")
            .and_then(Value::as_str)
            .expect("case holds an operation")
            .to_owned();
        let setup: &Value = case.get("setup").expect("case holds setup");
        let input_value: &Value = case.get("input").expect("case holds input");
        let expected: &Value = case.get("expected").expect("case holds expected");
        let directory = tempfile::Builder::new()
            .prefix("campaign-files-case-")
            .tempdir_in(base)
            .expect("fixture case directory is created");
        let context = CaseContext::new(directory.path());
        context.materialize_setup(setup);
        let expanded_input: Value = context.expand_value(input_value);
        let operation = operations
            .iter()
            .find(|(name, _handler)| return *name == operation_name);
        let Some((_name, handler)) = operation else {
            panic!("case {case_id} names an unregistered operation {operation_name}");
        };
        let outcome: OperationOutcome = handler(&expanded_input, &context);
        match expected.get("error") {
            Some(expected_error) => {
                compare_error(&case_id, &context, expected_error, &outcome);
            }
            None => {
                compare_value(&case_id, &context, expected, &outcome);
            }
        }
        let tree: TreeState = context.collect_tree();
        compare_filesystem(&case_id, &tree, expected);
    }
}

/// What:
///  `compare_error` checks one expected error name,
///  Node code and normalized message.
/// Why:
///  Rejected inputs must stay byte-exact apart from documented placeholder messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(actual.name, expected.name); assert.equal(actual.message, expected.message);
/// ```
fn compare_error(
    case_id: &str,
    context: &CaseContext,
    expected_error: &Value,
    outcome: &OperationOutcome,
) {
    let OperationOutcome::Error(actual_error) = outcome else {
        panic!("case {case_id} should reject");
    };
    let expected_name: &str = expected_error
        .get("name")
        .and_then(Value::as_str)
        .expect("expected error holds a name");
    assert_eq!(
        actual_error.name(),
        expected_name,
        "error name differs in {case_id}"
    );
    let expected_code: Option<&str> = expected_error.get("code").and_then(Value::as_str);
    assert_eq!(
        actual_error.code(),
        expected_code,
        "error code differs in {case_id}"
    );
    let expected_message: &str = expected_error
        .get("message")
        .and_then(Value::as_str)
        .expect("expected error holds a message");
    let actual_message: String = context.normalize_text(actual_error.to_string().as_str());
    if expected_message == "<system error message>" || expected_message == "<JSON.parse error>" {
        assert!(
            !actual_message.is_empty(),
            "normalized error message must be nonempty in {case_id}"
        );
    } else {
        assert_eq!(
            actual_message, expected_message,
            "error message differs in {case_id}"
        );
    }
}

/// What:
///  `compare_value` checks one expected returned JSON value after normalization.
/// Why:
///  Captured return values keep paths and identity as tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(actual, expected.value);
/// ```
fn compare_value(
    case_id: &str,
    context: &CaseContext,
    expected: &Value,
    outcome: &OperationOutcome,
) {
    let OperationOutcome::Value(actual_value) = outcome else {
        let actual_error = match outcome {
            OperationOutcome::Error(error) => error,
            OperationOutcome::Value(_value) => unreachable!(),
        };
        panic!("case {case_id} should return a value but failed: {actual_error}");
    };
    let expected_value: JsValue =
        convert_serde_json(expected.get("value").expect("expected case holds a value"));
    let normalized: JsValue = normalize_js_value(context, actual_value);
    assert!(
        js_values_equal(&normalized, &expected_value),
        "value differs in {case_id}: actual {} expected {}",
        stringify_compact(&normalized),
        stringify_compact(&expected_value)
    );
}

/// What:
///  `compare_filesystem` compares every file,
///  directory,
///  FIFO and requested mode under the case root.
/// Why:
///  Each case freezes the complete inert filesystem result of its operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(files, expected.files); assert.deepEqual(dirs, expected.dirs);
/// ```
fn compare_filesystem(
    case_id: &str,
    tree: &TreeState,
    expected: &Value,
) {
    let expected_files = expected
        .get("files")
        .and_then(Value::as_object)
        .expect("expected files is an object");
    assert_eq!(
        tree.files.len(),
        expected_files.len(),
        "file count differs in {case_id}: {:?}",
        tree.files
    );
    for (path, content_value) in expected_files {
        let expected_content: &str = content_value
            .as_str()
            .expect("expected file content is a string");
        match tree.files.get(path) {
            Some(actual_content) => assert_eq!(
                actual_content, expected_content,
                "file {path} differs in {case_id}"
            ),
            None => panic!("case {case_id} did not write {path}"),
        }
    }
    let mut expected_dirs: Vec<String> = expected
        .get("dirs")
        .and_then(Value::as_array)
        .expect("expected dirs is an array")
        .iter()
        .map(|value| return value.as_str().expect("expected dir is text").to_owned())
        .collect();
    expected_dirs.sort();
    assert_eq!(
        tree.dirs, expected_dirs,
        "directory list differs in {case_id}"
    );
    let mut expected_fifos: Vec<String> = expected
        .get("fifos")
        .and_then(Value::as_array)
        .expect("expected fifos is an array")
        .iter()
        .map(|value| return value.as_str().expect("expected fifo is text").to_owned())
        .collect();
    expected_fifos.sort();
    assert_eq!(tree.fifos, expected_fifos, "fifo list differs in {case_id}");
    if let Some(modes) = expected.get("modes").and_then(Value::as_object) {
        for (path, mode_value) in modes {
            let actual_path = tree
                .paths
                .get(path)
                .unwrap_or_else(|| panic!("case {case_id} did not write mode path {path}"));
            let actual_mode: u32 = fs::metadata(actual_path)
                .expect("observed mode path exists")
                .permissions()
                .mode()
                & 0o777;
            let expected_mode: u64 = mode_value.as_u64().expect("expected mode is a number");
            assert_eq!(
                u64::from(actual_mode),
                expected_mode,
                "mode of {path} differs in {case_id}"
            );
        }
    }
}
