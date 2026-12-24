//! What:
//!  The captured host control judgement and gate cases.
//! Why:
//!  Every passing,
//!  notice,
//!  refusal and runner-error gate branch is compared with the committed TypeScript capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const recorded = JSON.parse(readFileSync('fixtures/release-smoke-execution/host-controls.json', 'utf8'));
//! ```

/// What:
///  Imports the module under test and its shared records.
///  `super::*` brings the judgement and gate functions into this test file.
/// Why:
///  Each fixture operation calls one exported function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { judgeHostControlRun, runHostControlGate } from './native-release-host-controls.ts';
/// ```
use super::*;
/// What:
///  Imports the run records for rebuilding fixture inputs.
///  The sibling types are the requirement strings and verdict lines;
///  neither holds one run's ending and output.
/// Why:
///  The judge input is a `HostControlRun` rebuilt from the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostControlRun = { ending: HostControlEnding; output: string; timedOut: boolean };
/// ```
use crate::smoke_execution_host_control_records::{
    HostControlEnding,
    HostControlRun,
    HostControlRunError,
};
/// What:
///  Imports serde's JSON value for reading the fixture and comparing nested arrays.
/// Why:
///  One fixture holds judge and gate cases with nested expected lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;
/// What:
///  Imports `BTreeSet` for the distinct required suite question.
///  Its sibling `HashSet` also deduplicates,
///  but `BTreeSet` needs no hasher state.
/// Why:
///  The TypeScript test asserts more than one suite holds required controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Set(requiredHostControls.map(c => c.suite)).size
/// ```
use std::collections::BTreeSet;
/// What:
///  Imports `PathBuf` for the fixture path.
///  The sibling `&str` cannot be joined with the manifest folder cleanly.
/// Why:
///  Tests read the fixture beside the package manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new URL('./fixtures/release-smoke-execution/host-controls.json', import.meta.url)
/// ```
use std::path::PathBuf;

/// What:
///  `fixture` reads and parses the committed host controls fixture.
/// Why:
///  Both judge and gate tests read the same case list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recorded = JSON.parse(readFileSync(path, 'utf8'));
/// ```
fn fixture() -> Value {
    // `join` locates the fixture under this crate's manifest directory.
    let path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/release-smoke-execution/host-controls.json");
    // `read` loads the fixture bytes or panics naming the path.
    let bytes: Vec<u8> = std::fs::read(path.as_path()).expect("host controls fixture is readable");
    // `from_slice` parses the fixture JSON.
    return serde_json::from_slice(bytes.as_slice()).expect("host controls fixture is valid JSON");
}

/// What:
///  `string_list` converts a JSON string array into owned strings.
///  `&Value` borrows the parsed fixture item;
///  the sibling direct `as_array` chain would repeat error messages.
/// Why:
///  Refusal lines and notice lists are string arrays.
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
///  `run_from_json` rebuilds one `HostControlRun` fixture input.
///  `&Value` borrows the fixture object;
///  the sibling owned `Value` would clone the JSON for no gain.
/// Why:
///  The judge and gate runner inputs are captured run records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runFromJson(value) { ... }
/// ```
fn run_from_json(value: &Value) -> HostControlRun {
    // `ending` holds the exited or stopped object.
    let ending: &Value = &value["ending"];
    // `kind` selects the ending variant.
    let kind: &str = ending["kind"].as_str().expect("ending kind is a string");
    // `match` rebuilds the ending the fixture captured.
    let parsed_ending: HostControlEnding = match kind {
        "exited" => {
            // `as_i64` reads the exit status.
            let status: i64 = ending["status"]
                .as_i64()
                .expect("exited status is a number");
            // `try_from` narrows the captured status to the record width.
            HostControlEnding::Exited {
                status: i32::try_from(status).expect("exited status fits i32"),
            }
        }
        "stopped" => {
            // `as_str` reads the signal name.
            let signal: &str = ending["signal"]
                .as_str()
                .expect("stopped signal is a string");
            // `Stopped` carries the signal text.
            HostControlEnding::Stopped {
                signal: signal.to_owned(),
            }
        }
        other => {
            // `panic!` names an unknown ending shape.
            panic!("unknown host control ending {other}");
        }
    };
    // `as_str` reads the captured output text.
    let output: &str = value["output"].as_str().expect("run output is a string");
    // `as_bool` reads the timeout flag.
    let timed_out: bool = value["timedOut"]
        .as_bool()
        .expect("run timedOut is a boolean");
    // `HostControlRun` owns the rebuilt run.
    return HostControlRun {
        ending: parsed_ending,
        output: output.to_owned(),
        timed_out,
    };
}

/// What:
///  `assert_verdict_matches` compares a judged verdict with the fixture's green or refused shape.
///  `&HostControlVerdict` borrows the verdict because only its fields are read;
///  the sibling consuming the verdict would prevent further checks.
/// Why:
///  Every judge case compares exact kind,
///  test count,
///  notices or refusal lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(verdict.kind).toBe(expected.kind);
/// ```
fn assert_verdict_matches(
    verdict: &HostControlVerdict,
    expected: &Value,
    name: &str,
) {
    // `as_str` reads the expected verdict kind.
    let kind: &str = expected["kind"].as_str().expect("verdict kind is a string");
    // `match` compares the green or refused shape.
    match verdict {
        HostControlVerdict::Green {
            tests_run,
            notices,
        } => {
            assert_eq!(kind, "green", "{name}");
            assert_eq!(
                Value::from(*tests_run as u64),
                expected["testsRun"],
                "{name}"
            );
            assert_eq!(notices, &string_list(&expected["notices"]), "{name}");
        }
        HostControlVerdict::Refused {
            lines,
        } => {
            assert_eq!(kind, "refused", "{name}");
            assert_eq!(lines, &string_list(&expected["lines"]), "{name}");
        }
    }
}

/// What:
///  `captured_host_control_judgement_cases_match` replays every captured judge case and the distinct-suite question.
/// Why:
///  The gate's decision on each ending and notice branch is held by the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases) { ... }
/// ```
#[test]
fn captured_host_control_judgement_cases_match() {
    // `fixture` loads the captured cases.
    let recorded: Value = fixture();
    // `cases` lists every judge operation case.
    let cases: &Vec<Value> = recorded["cases"].as_array().expect("cases are a list");
    for test_case in cases {
        // `as_str` names the case in assertion messages.
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        // `operation` selects the judge operation.
        let operation: &str = test_case["operation"]
            .as_str()
            .expect("operation is a string");
        // `input` carries the run-shaped inputs.
        let input: &Value = &test_case["input"];
        // `expected` carries the captured verdict.
        let expected: &Value = &test_case["expected"];
        match operation {
            "judgeHostControlRun" => {
                // `run_from_json` rebuilds the captured run.
                let run: HostControlRun = run_from_json(&input["run"]);
                // `judge_host_control_run` decides the run.
                let verdict: HostControlVerdict = judge_host_control_run(&run);
                assert_verdict_matches(&verdict, expected, name);
            }
            "requiredSuitesDistinct" => {
                // `required_host_controls` supplies the required suites.
                let required = required_host_controls();
                // `BTreeSet::new` collects distinct suite names.
                let mut suites: BTreeSet<String> = BTreeSet::new();
                for entry in required {
                    suites.insert(entry.suite);
                }
                // `Value::from` compares the boolean answer with the fixture.
                assert_eq!(Value::from(suites.len() > 1), *expected, "{name}");
            }
            "runHostControlGate" => {
                // The gate cases run in their own test below.
            }
            other => {
                // `panic!` names an operation this test does not handle.
                panic!("{name}: unknown judge operation {other}");
            }
        }
    }
}

/// What:
///  `captured_host_control_gate_cases_match` replays every captured gate case through an injected runner and printer.
/// Why:
///  The waiting line,
///  notices,
///  refusal lines,
///  exit status,
///  filters and runner-error path are held by the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases) { ... }
/// ```
#[test]
fn captured_host_control_gate_cases_match() {
    // `fixture` loads the captured cases.
    let recorded: Value = fixture();
    // `cases` lists every gate operation case.
    let cases: &Vec<Value> = recorded["cases"].as_array().expect("cases are a list");
    for test_case in cases {
        // `as_str` names the case in assertion messages.
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        // `operation` selects the gate operation.
        let operation: &str = test_case["operation"]
            .as_str()
            .expect("operation is a string");
        if operation != "runHostControlGate" {
            continue;
        }
        // `input` carries filters, run and optional error.
        let input: &Value = &test_case["input"];
        // `expected` carries status, printed lines and recorded filters.
        let expected: &Value = &test_case["expected"];
        // `filters` are the borrowed gate filter words.
        let filters: Vec<String> = string_list(&input["filters"]);
        // `error_text` is the runner failure message, when the case throws.
        let error_text: Option<String> = input["error"].as_str().map(str::to_owned);
        // `captured_run` rebuilds the run the fake runner returns.
        let captured_run: Option<HostControlRun> = if error_text.is_some() {
            None
        } else {
            Some(run_from_json(&input["run"]))
        };
        // `printed` collects every line the gate prints.
        let mut printed: Vec<String> = Vec::new();
        // `recorded_filters` collects every filter list the runner receives.
        let mut recorded_filters: Vec<Vec<String>> = Vec::new();
        // `run_status` calls the gate with the fake runner and printer.
        let run_status: i32 = {
            // `runner` borrows the recorded lists and captured run for this call.
            let mut runner = |given: &[String]| -> Result<HostControlRun, HostControlRunError> {
                recorded_filters.push(given.to_vec());
                if let Some(message) = error_text.as_deref() {
                    // `Err` returns the captured runner failure sentence.
                    return Err(HostControlRunError::new(message));
                }
                // `clone` returns a copy of the captured run for each call.
                let value: HostControlRun = captured_run
                    .as_ref()
                    .expect("a non-error case has a captured run")
                    .clone();
                return Ok(value);
            };
            // `printer` collects one printed line per gate call.
            let mut printer = |line: &str| {
                printed.push(line.to_owned());
            };
            // `run_host_control_gate` prints the wait and verdicts the run.
            run_host_control_gate(filters.as_slice(), &mut runner, &mut printer)
        };
        // `as_i64` reads the expected exit status.
        let expected_status: i64 = expected["status"]
            .as_i64()
            .expect("gate status is a number");
        assert_eq!(i64::from(run_status), expected_status, "{name}");
        assert_eq!(printed, string_list(&expected["printed"]), "{name}");
        // `expected_filters` lists each recorded filter list.
        let expected_filter_lists: &Vec<Value> = expected["recordedFilters"]
            .as_array()
            .expect("recordedFilters is a list");
        assert_eq!(
            recorded_filters.len(),
            expected_filter_lists.len(),
            "{name}"
        );
        for (actual_filters, wanted) in recorded_filters.iter().zip(expected_filter_lists) {
            assert_eq!(actual_filters, &string_list(wanted), "{name}");
        }
    }
}
