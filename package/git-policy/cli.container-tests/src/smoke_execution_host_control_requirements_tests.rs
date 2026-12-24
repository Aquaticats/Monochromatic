//! What:
//!  The captured host control requirement cases:
//!  the constants,
//!  nextest status readers,
//!  not-run lines and last lines.
//! Why:
//!  The release gate's parsing and required table are compared with the committed TypeScript capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const recorded = JSON.parse(readFileSync('fixtures/release-smoke-execution/host-control-requirements.json', 'utf8'));
//! ```

/// What:
///  Imports the module under test.
///  `super::*` brings its constants and functions into this sibling test file.
/// Why:
///  Each fixture operation calls one exported reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as requirements from './native-release-host-control-requirements.ts';
/// ```
use super::*;
/// What:
///  Imports serde's JSON value for reading the committed fixture.
///  The sibling `serde_json::from_str::<Struct>` would need one struct per operation case;
///  a `Value` keeps the shared case list shape.
/// Why:
///  One JSON file holds every captured reader branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;
/// What:
///  Imports `PathBuf` for the fixture path.
///  The sibling `&str` cannot be joined with the manifest folder cleanly;
///  `PathBuf` owns the built path.
/// Why:
///  Tests read the fixture beside the package manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new URL('./fixtures/release-smoke-execution/host-control-requirements.json', import.meta.url)
/// ```
use std::path::PathBuf;

/// What:
///  `fixture` reads and parses the committed requirement fixture.
///  The `Value` owns the parsed JSON for the test body;
///  the sibling typed structs would need one for each operation's input.
/// Why:
///  Every case in the file runs against the same parsed document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recorded = JSON.parse(readFileSync(path, 'utf8'));
/// ```
fn fixture() -> Value {
    // `join` locates the fixture under this crate's manifest directory.
    let path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/release-smoke-execution/host-control-requirements.json");
    // `read` loads the fixture bytes or panics naming the path.
    let bytes: Vec<u8> =
        std::fs::read(path.as_path()).expect("host control requirements fixture is readable");
    // `from_slice` parses the fixture JSON.
    return serde_json::from_slice(bytes.as_slice())
        .expect("host control requirements fixture is valid JSON");
}

/// What:
///  `string_list` converts a JSON string array into owned strings.
///  `&Value` borrows the parsed fixture item;
///  the sibling direct `as_array` chain would repeat error messages.
/// Why:
///  Notices,
///  lines and last-line expectations are string arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as string[]
/// ```
fn string_list(value: &Value) -> Vec<String> {
    // `as_array` checks the expected list shape.
    let items: &Vec<Value> = value.as_array().expect("string list is an array");
    // `Vec::new` collects the owned strings.
    let mut strings: Vec<String> = Vec::new();
    for item in items {
        // `as_str` requires each list item to be text.
        strings.push(item.as_str().expect("list item is a string").to_owned());
    }
    // `strings` is the decoded list.
    return strings;
}

/// What:
///  `names_from_json` converts an expected `HostControlName` array.
///  `Vec` owns the copied names for direct comparison;
///  the sibling borrowed slice would borrow one JSON value for the assertion.
/// Why:
///  Status readers return pairs that the fixture stores as objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// items.map(item => ({ suite: item.suite, test: item.test }))
/// ```
fn names_from_json(value: &Value) -> Vec<HostControlName> {
    // `as_array` checks the expected list shape.
    let items: &Vec<Value> = value.as_array().expect("names are an array");
    // `Vec::new` collects the expected pairs.
    let mut names: Vec<HostControlName> = Vec::new();
    for item in items {
        // `push` adds one owned pair from its JSON fields.
        names.push(HostControlName {
            // `as_str` reads the expected binary name.
            suite: item["suite"]
                .as_str()
                .expect("suite is a string")
                .to_owned(),
            // `as_str` reads the expected test name.
            test: item["test"].as_str().expect("test is a string").to_owned(),
        });
    }
    // `names` holds the expected pairs in fixture order.
    return names;
}

/// What:
///  `constants_match_the_captured_values` compares every exported constant and
///  the required control table with the fixture.
/// Why:
///  A changed task,
///  deadline,
///  tag or required control refuses or misreads a run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(hostControlTask).toBe('...');
/// ```
#[test]
fn constants_match_the_captured_values() {
    // `fixture` loads the captured constants and cases.
    let recorded: Value = fixture();
    // `constants` holds the expected fixed values.
    let expected: &Value = &recorded["constants"];
    assert_eq!(
        HOST_CONTROL_TASK,
        expected["hostControlTask"]
            .as_str()
            .expect("hostControlTask")
    );
    assert_eq!(
        HOST_CONTROL_LIMIT_SECONDS,
        expected["hostControlLimitSeconds"]
            .as_u64()
            .expect("hostControlLimitSeconds")
    );
    assert_eq!(
        MEASURED_FULL_RUN_SECONDS,
        expected["measuredFullRunSeconds"]
            .as_u64()
            .expect("measuredFullRunSeconds")
    );
    assert_eq!(
        MEASURED_FULL_RUN_DATE,
        expected["measuredFullRunDate"]
            .as_str()
            .expect("measuredFullRunDate")
    );
    assert_eq!(
        MILLISECONDS_PER_SECOND,
        expected["millisecondsPerSecond"]
            .as_u64()
            .expect("millisecondsPerSecond")
    );
    assert_eq!(
        PASSING_TAG,
        expected["passingTag"].as_str().expect("passingTag")
    );
    assert_eq!(
        FAILING_TAG,
        expected["failingTag"].as_str().expect("failingTag")
    );
    // `names_from_json` reads the required control table.
    let expected_controls: Vec<HostControlName> =
        names_from_json(&expected["requiredHostControls"]);
    assert_eq!(required_host_controls(), expected_controls);
}

/// What:
///  `captured_requirement_reader_cases_match` replays every captured operation over the pure readers.
/// Why:
///  Every accepted and rejected parsing branch is held by the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases) { ... }
/// ```
#[test]
fn captured_requirement_reader_cases_match() {
    // `fixture` loads the captured cases.
    let recorded: Value = fixture();
    // `cases` lists every reader operation case.
    let cases: &Vec<Value> = recorded["cases"].as_array().expect("cases are a list");
    for test_case in cases {
        // `as_str` names the case in assertion messages.
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        // `operation` selects the reader under test.
        let operation: &str = test_case["operation"]
            .as_str()
            .expect("operation is a string");
        // `input` carries the reader arguments.
        let input: &Value = &test_case["input"];
        // `expected` carries the captured answer.
        let expected: &Value = &test_case["expected"];
        // `match` dispatches each operation to its Rust reader.
        match operation {
            "statusNamesOf" => {
                // `as_str` reads the status line.
                let line: &str = input["line"].as_str().expect("line is a string");
                // `as_str` reads the tag searched for.
                let tag: &str = input["tag"].as_str().expect("tag is a string");
                // `status_names_of` parses the line for that tag.
                let parsed: Vec<HostControlName> = status_names_of(line, tag);
                assert_eq!(parsed, names_from_json(expected), "{name}");
            }
            "namesIn" => {
                // `as_str` reads the captured output.
                let output: &str = input["output"].as_str().expect("output is a string");
                // `as_str` reads the tag searched for.
                let tag: &str = input["tag"].as_str().expect("tag is a string");
                // `names_in` collects every matching status pair.
                let parsed: Vec<HostControlName> = names_in(output, tag);
                assert_eq!(parsed, names_from_json(expected), "{name}");
            }
            "notRunLines" => {
                // `as_str` reads the captured output.
                let output: &str = input["output"].as_str().expect("output is a string");
                // `not_run_lines` filters and trims the control lines.
                let parsed: Vec<String> = not_run_lines(output);
                assert_eq!(parsed, string_list(expected), "{name}");
            }
            "needsAnotherFilesystem" => {
                // `as_str` reads the captured not-run line.
                let line: &str = input["line"].as_str().expect("line is a string");
                // `needs_another_filesystem` tests the reason substring.
                let parsed: bool = needs_another_filesystem(line);
                assert_eq!(Value::from(parsed), *expected, "{name}");
            }
            "lastLines" => {
                // `as_str` reads the captured output.
                let output: &str = input["output"].as_str().expect("output is a string");
                // `last_lines` keeps the last ten non-empty trimmed lines.
                let parsed: Vec<String> = last_lines(output);
                assert_eq!(parsed, string_list(expected), "{name}");
            }
            other => {
                // `panic!` names an operation this port did not capture.
                panic!("{name}: unknown requirement operation {other}");
            }
        }
    }
}
