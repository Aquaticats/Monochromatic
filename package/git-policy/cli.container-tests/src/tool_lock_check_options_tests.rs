//! What:
//!  Sidecar tests for the captured pure reader cases of the tool lock check.
//! Why:
//!  The fixture freezes the first error line,
//!  the locked and unlocked metadata arguments and the recorded manifest directories.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // native-lock-check.unit.test.ts cases for firstErrorLine, metadataArguments and recordedManifestDirectories
//! ```

/// Import the readers under test from this module.
use super::{
    first_error_line,
    metadata_arguments,
    recorded_manifest_directories,
};
/// Import JSON values for the captured fixture records.
use serde_json::Value;
/// Import path types for the fixture location.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The path of one fixture file beside this crate.
/// Why:
///  Tests read the committed corpus from the crate's fixture folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixturePath = join(import.meta.dirname, 'fixtures/tool-lock-check', name);
/// ```
fn fixture_path(name: &str) -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/tool-lock-check")
        .join(name);
}

/// What:
///  Reads the captured pure cases document.
/// Why:
///  Each test compares one reader against every case of its operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(await readFile(pureCasesPath, 'utf8'));
/// ```
fn read_pure_cases() -> Value {
    let bytes: Vec<u8> =
        std::fs::read(fixture_path("pure-cases.json")).expect("pure fixture is readable");
    return serde_json::from_slice(&bytes).expect("pure fixture is JSON");
}

/// What:
///  The cases of one operation in the pure fixture.
/// Why:
///  Each reader test selects only the cases that name its operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function casesOf(fixture, operation) { return fixture.cases.filter((c) => c.operation === operation); }
/// ```
fn cases_of<'fixture>(
    fixture: &'fixture Value,
    operation: &str,
) -> Vec<&'fixture Value> {
    let Some(cases) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("pure fixture holds a cases array");
    };
    let mut selected: Vec<&Value> = Vec::new();
    for case in cases {
        if case.get("operation").and_then(Value::as_str) == Some(operation) {
            selected.push(case);
        }
    }
    assert!(!selected.is_empty(), "pure fixture holds {operation} cases");
    return selected;
}

/// What:
///  The expected value of one pure fixture case.
/// Why:
///  Every case stores its expected result under `expected.value`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return testCase.expected.value;
/// ```
fn expected_value(case: &Value) -> &Value {
    return case
        .get("expected")
        .and_then(|expected| -> Option<&Value> {
            return expected.get("value");
        })
        .expect("pure case holds an expected value");
}

/// What:
///  The case identifier used in assertion messages.
/// Why:
///  A mismatch names the frozen case that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const id = testCase.id;
/// ```
fn case_id(case: &Value) -> &str {
    return case
        .get("id")
        .and_then(Value::as_str)
        .expect("pure case holds an id");
}

/// Matches every captured first error line case.
#[test]
fn first_error_line_matches_captured_cases() {
    let fixture: Value = read_pure_cases();
    let cases: Vec<&Value> = cases_of(&fixture, "firstErrorLine");
    for case in cases {
        let stderr: &str = case
            .get("input")
            .and_then(|input| -> Option<&Value> {
                return input.get("stderr");
            })
            .and_then(Value::as_str)
            .expect("first error line case holds stderr");
        let actual: String = first_error_line(stderr);
        assert_eq!(
            actual,
            expected_value(case).as_str().expect("expected text"),
            "{}",
            case_id(case)
        );
    }
}

/// Matches every captured metadata argument case.
#[test]
fn metadata_arguments_match_captured_cases() {
    let fixture: Value = read_pure_cases();
    let cases: Vec<&Value> = cases_of(&fixture, "metadataArguments");
    for case in cases {
        let locked: bool = case
            .get("input")
            .and_then(|input| -> Option<&Value> {
                return input.get("locked");
            })
            .and_then(Value::as_bool)
            .expect("metadata argument case holds locked");
        let actual: Value =
            serde_json::to_value(metadata_arguments(locked)).expect("arguments serialize");
        assert_eq!(&actual, expected_value(case), "{}", case_id(case));
    }
}

/// Matches the captured recorded manifest directory list.
#[test]
fn recorded_manifest_directories_match_captured_case() {
    let fixture: Value = read_pure_cases();
    let cases: Vec<&Value> = cases_of(&fixture, "recordedManifestDirectories");
    for case in cases {
        let actual: Value =
            serde_json::to_value(recorded_manifest_directories()).expect("directories serialize");
        assert_eq!(&actual, expected_value(case), "{}", case_id(case));
    }
}
