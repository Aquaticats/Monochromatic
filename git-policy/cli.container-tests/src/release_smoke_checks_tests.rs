//! Sidecar tests for the captured pure release smoke check cases.
//! Each case replays one TypeScript control over line matching,
//! constants,
//! route construction and finding text.

use super::*;
use serde_json::Value;
use std::path::{
    Path,
    PathBuf,
};

/// Reads the committed checks reference fixture.
pub(super) fn fixture() -> Value {
    let path: PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/release-smoke-arguments/checks.json");
    // `read` returns the fixture bytes or panics with the path.
    let bytes: Vec<u8> = std::fs::read(path.as_path()).expect("checks fixture is readable");
    // `from_slice` parses the fixture JSON.
    return serde_json::from_slice(&bytes).expect("checks fixture is valid JSON");
}

/// Reads a JSON string array into an owned list of words.
fn string_list(value: &Value) -> Vec<String> {
    // `as_array` checks the fixture's list shape.
    let items: &Vec<Value> = value.as_array().expect("list is an array");
    // `Vec::new` collects the owned strings.
    let mut strings: Vec<String> = Vec::new();
    for item in items {
        // `as_str` requires each item to be text.
        strings.push(item.as_str().expect("list item is a string").to_owned());
    }
    // `strings` is the owned word list.
    return strings;
}

/// Rebuilds one outcome record from its JSON fixture shape.
fn outcome_from_json(value: &Value) -> CommandOutcome {
    // `as_i64` reads the optional status; the line-matching cases carry no status.
    let status: i64 = value["status"].as_i64().unwrap_or(0);
    // `as_str` requires the captured stdout field.
    let stdout: &str = value["stdout"].as_str().expect("stdout is a string");
    // `as_str` requires the captured stderr field.
    let stderr: &str = value["stderr"].as_str().expect("stderr is a string");
    // `as_bool` reads the optional timeout flag; absent means the route did not time out.
    let timed_out: bool = value["timedOut"].as_bool().unwrap_or(false);
    // `get` reads the optional start problem field.
    let problem: Option<String> = value["problem"].as_str().map(str::to_owned);
    // `CommandOutcome` returns the record the checks read.
    return CommandOutcome {
        status: status as i32,
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
        timed_out,
        problem,
    };
}

/// Rebuilds one route record from its JSON fixture shape.
fn check_from_json(value: &Value) -> SmokeCheck {
    // `as_str` reads the route name.
    let name: &str = value["name"].as_str().expect("route name is a string");
    // `as_str` reads the route's program.
    let program: &str = value["program"]
        .as_str()
        .expect("route program is a string");
    // `string_list` reads the route argument vector.
    let arguments: Vec<String> = string_list(&value["arguments"]);
    // `as_str` reads the required line prefix.
    let required_line_prefix: &str = value["requiredLinePrefix"]
        .as_str()
        .expect("requiredLinePrefix is a string");
    // `get` reads the optional whole required line.
    let required_line: Option<String> = value["requiredLine"].as_str().map(str::to_owned);
    // `SmokeCheck` returns the reconstructed route.
    return SmokeCheck {
        name: name.to_owned(),
        program: program.to_owned(),
        arguments,
        required_line_prefix: required_line_prefix.to_owned(),
        required_line,
    };
}

/// Asserts one Rust route equals one expected fixture object.
fn assert_check_equals(
    check: &SmokeCheck,
    expected: &Value,
    name: &str,
) {
    assert_eq!(
        check.name,
        expected["name"].as_str().expect("name is a string"),
        "{name}"
    );
    assert_eq!(
        check.program,
        expected["program"].as_str().expect("program is a string"),
        "{name}"
    );
    assert_eq!(
        check.arguments,
        string_list(&expected["arguments"]),
        "{name}"
    );
    assert_eq!(
        check.required_line_prefix,
        expected["requiredLinePrefix"]
            .as_str()
            .expect("prefix is a string"),
        "{name}"
    );
    assert_eq!(
        check.required_line.as_deref(),
        expected["requiredLine"].as_str(),
        "{name}"
    );
}

/// Asserts a Rust finding list equals the expected fixture list.
pub(super) fn assert_findings_equal(
    findings: &[SmokeFinding],
    expected: &Value,
    name: &str,
) {
    // `as_array` checks the expected finding list.
    let items: &Vec<Value> = expected.as_array().expect("findings are a list");
    assert_eq!(findings.len(), items.len(), "{name}");
    for (found, wanted) in findings.iter().zip(items) {
        assert_eq!(
            found.name,
            wanted["name"].as_str().expect("finding name"),
            "{name}"
        );
        assert_eq!(
            found.reason,
            wanted["reason"].as_str().expect("finding reason"),
            "{name}"
        );
    }
}

/// Runs the fixture's captured pure operations over the Rust module.
#[test]
fn captured_pure_check_cases_match() {
    // `fixture` loads the captured cases.
    let recorded: Value = fixture();
    // `as_array` returns the case list.
    let cases: &Vec<Value> = recorded["cases"].as_array().expect("cases are a list");
    for test_case in cases {
        // `as_str` names the case in messages.
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        // `as_str` selects the operation under test.
        let operation: &str = test_case["operation"]
            .as_str()
            .expect("operation is a string");
        // `input` carries the operation's inputs.
        let input: &Value = &test_case["input"];
        // `expected` carries the captured output.
        let expected: &Value = &test_case["expected"];
        // `match` dispatches each captured operation to its typed Rust call.
        match operation {
            "carriesLine" => {
                // `outcome_from_json` rebuilds the outcome record.
                let outcome: CommandOutcome = outcome_from_json(&input["outcome"]);
                // `as_str` reads the required prefix.
                let prefix: &str = input["prefix"].as_str().expect("prefix is a string");
                assert_eq!(
                    Value::from(carries_line(&outcome, prefix)),
                    *expected,
                    "{name}"
                );
            }
            "carriesExactLine" => {
                // `outcome_from_json` rebuilds the outcome record.
                let outcome: CommandOutcome = outcome_from_json(&input["outcome"]);
                // `as_str` reads the required whole line.
                let line: &str = input["line"].as_str().expect("line is a string");
                assert_eq!(
                    Value::from(carries_exact_line(&outcome, line)),
                    *expected,
                    "{name}"
                );
            }
            "routeNames" => {
                // `route_names` derives the three names from the constants.
                let names: RouteNames = route_names();
                assert_eq!(
                    names.help,
                    expected["help"].as_str().expect("help name"),
                    "{name}"
                );
                assert_eq!(
                    names.zedlet_name,
                    expected["zedletName"].as_str().expect("zedlet name"),
                    "{name}"
                );
                assert_eq!(
                    names.root_mode_words,
                    expected["rootModeWords"].as_str().expect("words name"),
                    "{name}"
                );
            }
            "constants" => {
                assert_eq!(
                    COMMAND_WORD,
                    expected["commandWord"].as_str().expect("commandWord"),
                    "{name}"
                );
                assert_eq!(
                    ROOT_MODE_GROUP_WORD,
                    expected["rootModeGroupWord"]
                        .as_str()
                        .expect("rootModeGroupWord"),
                    "{name}"
                );
                assert_eq!(
                    VERSION_WORD,
                    expected["versionWord"].as_str().expect("versionWord"),
                    "{name}"
                );
                assert_eq!(
                    HELP_WORD,
                    expected["helpWord"].as_str().expect("helpWord"),
                    "{name}"
                );
                assert_eq!(
                    HELP_LINE_PREFIX,
                    expected["helpLinePrefix"].as_str().expect("helpLinePrefix"),
                    "{name}"
                );
                assert_eq!(
                    ROOT_MODE_VERSION_LINE_PREFIX,
                    expected["rootModeVersionLinePrefix"]
                        .as_str()
                        .expect("rootModeVersionLinePrefix"),
                    "{name}"
                );
                assert_eq!(
                    ZEDLET_START_NAME,
                    expected["zedletStartName"]
                        .as_str()
                        .expect("zedletStartName"),
                    "{name}"
                );
            }
            "smokeChecks" => {
                // `as_str` reads the program path.
                let program: &str = input["programPath"].as_str().expect("programPath");
                // `as_str` reads the link path.
                let link: &str = input["linkPath"].as_str().expect("linkPath");
                // `as_str` reads the optional expected version.
                let version: Option<&str> = input["expectedVersion"].as_str();
                // `smoke_checks` builds the three routes.
                let checks: Vec<SmokeCheck> =
                    smoke_checks(Path::new(program), Path::new(link), version);
                // `as_array` checks the expected route list.
                let expected_checks: &Vec<Value> = expected.as_array().expect("checks are a list");
                assert_eq!(checks.len(), expected_checks.len(), "{name}");
                for (check, wanted) in checks.iter().zip(expected_checks) {
                    assert_check_equals(check, wanted, name);
                }
            }
            "checkFindings" => {
                // `check_from_json` rebuilds the route under judgement.
                let check: SmokeCheck = check_from_json(&input["check"]);
                // `outcome_from_json` rebuilds the route answer.
                let outcome: CommandOutcome = outcome_from_json(&input["outcome"]);
                // `check_findings` judges the route.
                let findings: Vec<SmokeFinding> = check_findings(&check, &outcome);
                assert_findings_equal(findings.as_slice(), expected, name);
            }
            "answerTextOf" => {
                // `outcome_from_json` rebuilds the outcome record.
                let outcome: CommandOutcome = outcome_from_json(&input["outcome"]);
                assert_eq!(Value::from(answer_text_of(&outcome)), *expected, "{name}");
            }
            _ => {}
        }
    }
}
