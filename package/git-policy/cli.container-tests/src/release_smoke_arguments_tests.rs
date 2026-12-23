//! Sidecar tests for the captured release smoke option parsing cases.
//! Each accepted form and rejection branch of the TypeScript commandLine is compared here.

use super::*;
use crate::release_smoke_error::ReleaseSmokeErrorKind;
use serde_json::Value;
use std::path::PathBuf;

/// Reads the committed arguments reference fixture.
fn fixture() -> Value {
    let path: PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/release-smoke-arguments/arguments.json");
    // `read` returns the fixture bytes or a panic explaining the path.
    let text: String =
        std::fs::read_to_string(path.as_path()).expect("arguments fixture is readable");
    // Only the program's name in the usage line is translated.
    // The recorded text stays as the TypeScript printed it.
    let named: String = text.replace("usage: native-release-smoke.ts ", "usage: release_smoke ");
    // `from_str` parses the fixture JSON.
    return serde_json::from_str(named.as_str()).expect("arguments fixture is valid JSON");
}

/// Converts a JSON string array into the owned argument vector under test.
fn string_list(value: &Value) -> Vec<String> {
    // `as_array` checks the fixture's list shape.
    let items: &Vec<Value> = value.as_array().expect("argv is a list");
    // `Vec::new` collects the owned strings.
    let mut strings: Vec<String> = Vec::new();
    for item in items {
        // `as_str` requires each argument to be text.
        strings.push(item.as_str().expect("argument is a string").to_owned());
    }
    // `strings` is the argument vector.
    return strings;
}

/// Every captured accepted and rejected call is reproduced by the Rust parser.
#[test]
fn captured_argument_cases_match() {
    // `fixture` loads the captured TypeScript cases.
    let recorded: Value = fixture();
    // `as_array` returns the case list.
    let cases: &Vec<Value> = recorded["cases"].as_array().expect("cases are a list");
    for test_case in cases {
        // `as_str` names the case in assertion messages.
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        // `argv` is the words after the program name.
        let argv: Vec<String> = string_list(&test_case["input"]["argv"]);
        // `expected` holds either the accepted input or the refusal text.
        let expected: &Value = &test_case["expected"];
        // `as_bool` distinguishes the accepted branch.
        let accepted: bool = expected["accepted"]
            .as_bool()
            .expect("accepted is a boolean");
        if accepted {
            // `expect` states the captured accepted call must parse.
            let parsed: SmokeInput = command_line(argv.as_slice())
                .unwrap_or_else(|error| panic!("{name}: unexpected refusal: {error}"));
            // `as_str` reads the expected kind word.
            let kind: &str = expected["value"]["kind"]
                .as_str()
                .expect("kind is a string");
            // `match` maps the kind word to the typed variant.
            let expected_kind: SmokeInputKind = match kind {
                "binary" => SmokeInputKind::Binary,
                "archive" => SmokeInputKind::Archive,
                other => panic!("{name}: unknown kind {other}"),
            };
            assert_eq!(parsed.kind, expected_kind, "{name}");
            assert_eq!(
                parsed.path,
                expected["value"]["path"]
                    .as_str()
                    .expect("path is a string"),
                "{name}"
            );
            // `get` reads the optional expected version.
            let expected_version: Option<&str> = expected["value"]["expectedVersion"].as_str();
            assert_eq!(
                parsed.expected_version.as_deref(),
                expected_version,
                "{name}"
            );
            continue;
        }
        // `expect_err` states the captured rejected call must be refused.
        let error: ReleaseSmokeError =
            command_line(argv.as_slice()).expect_err("a captured rejected call is refused");
        assert_eq!(
            error.typescript_name(),
            expected["errorName"]
                .as_str()
                .expect("error name is a string"),
            "{name}"
        );
        assert_eq!(
            error.message(),
            expected["message"].as_str().expect("message is a string"),
            "{name}"
        );
        assert_eq!(error.to_string(), error.message(), "{name}");
    }
}

/// An ended option terminator after a valid way in still parses that way in.
#[test]
fn a_terminator_with_no_positional_keeps_the_one_way_in() {
    let argv: Vec<String> = vec![
        String::from("--binary"),
        String::from("/a"),
        String::from("--"),
    ];
    let parsed: SmokeInput = command_line(argv.as_slice()).expect("terminator alone is no misuse");
    assert_eq!(parsed.kind, SmokeInputKind::Binary);
    assert_eq!(parsed.path, "/a");
    assert_eq!(parsed.expected_version, None);
}

/// A call repeating a way in names the one-way message with usage.
#[test]
fn a_repeated_way_in_is_a_misuse_with_the_usage_line() {
    let argv: Vec<String> = vec![
        String::from("--binary"),
        String::from("/a"),
        String::from("--binary"),
        String::from("/b"),
    ];
    let error: ReleaseSmokeError =
        command_line(argv.as_slice()).expect_err("repeated way in refused");
    assert_eq!(error.kind(), ReleaseSmokeErrorKind::Misuse);
    assert!(
        error
            .message()
            .contains("name one of --binary and --archive, and one only")
    );
    assert!(error.message().ends_with(
        "usage: release_smoke (--binary <path> | --archive <path>) [--version <release>]"
    ));
}
