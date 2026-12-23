//! What:
//!  Replays the captured controls outcomes and runner invocations against the Rust port.
//! Why:
//!  The nextest line parsing,
//!  failed name order,
//!  pass count,
//!  status absence,
//!  invocation and start refusal must match TypeScript.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) compare(await controls({ root }), testCase.expected);
//! ```

use crate::fuzz_controls_support::{
    array,
    boolean,
    disposable,
    field,
    fixture,
    object_of,
    path_text,
    replace_strings,
    string,
};
use crate::fuzz_controls_support_fixtures::{
    read_invocations,
    write_stand_in,
};
use git_policy_cli_container_tests::fuzz_controls_outcome::{
    ControlsOutcome,
    NextestResultKind,
    controls_noticed,
    parse_controls_outcome,
    result_lines_of,
};
use git_policy_cli_container_tests::fuzz_controls_runner::{
    GeneratorControlsError,
    run_generator_controls,
    run_generator_controls_with_program,
};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

/// What:
///  `outcome_json` builds the captured JSON shape of one `ControlsOutcome`.
///  `status` is omitted when absent,
///  as JSON.stringify omits an undefined field.
/// Why:
///  The fixture compares the four typed fields against the live TypeScript result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outcomeJson(outcome: ControlsOutcome): object { ... }
/// ```
fn outcome_json(outcome: &ControlsOutcome) -> Value {
    let mut object = serde_json::Map::new();
    if let Some(status) = outcome.status {
        object.insert(String::from("status"), Value::from(status));
    }
    let mut failed: Vec<Value> = Vec::<Value>::new();
    for name in &outcome.failed {
        failed.push(Value::from(name.clone()));
    }
    object.insert(String::from("failed"), Value::Array(failed));
    object.insert(
        String::from("passed"),
        Value::from(outcome.passed as u64),
    );
    object.insert(
        String::from("output"),
        Value::from(outcome.output.clone()),
    );
    return Value::Object(object);
}

#[test]
fn fuzz_controls_outcome_cases_match_capture() {
    // What: `fixture_value` holds every captured controls outcome case.
    // Why:  Accepted and rejected runs are compared with the live TypeScript capture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(readFileSync('fixtures/fuzz-controls/outcome-cases.json', 'utf8'));
    // ```
    let fixture_value: Value = fixture("outcome-cases.json");
    let parent = disposable("fuzz-controls-outcomes-");
    for case_value in array(field(&fixture_value, "cases")) {
        let case_id: &str = string(field(case_value, "id"));
        let root_exists: bool = boolean(field(case_value, "rootExists"));
        // What: `root` is the disposable copy root handed to the runner.
        // Why:  Its package folder holds the fuzz sidecar working directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = join(scratch, id);
        // ```
        let root: PathBuf = parent.path().join(format!("{case_id}-root"));
        if root_exists {
            let fuzz_folder: PathBuf = root
                .join("package")
                .join("git-policy")
                .join("cli.fuzz");
            if let Err(error) = fs::create_dir_all(fuzz_folder.as_path()) {
                panic!("create outcome cwd {}: {error}", fuzz_folder.display());
            }
        }
        // What: `program_directory` holds this case's stand-in executable and outcomes.
        // Why:  Each case gets its own invocation log and outcome array.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const programDirectory = join(scratch, `${id}-bin`);
        // ```
        let program_directory: PathBuf =
            parent.path().join(format!("{case_id}-bin"));
        let result: Result<ControlsOutcome, GeneratorControlsError> = if root_exists {
            let program: PathBuf = write_stand_in(
                program_directory.as_path(),
                &Value::Array(vec![field(case_value, "outcome").clone()]),
            );
            let program_text: &str = match program.to_str() {
                Some(text) => text,
                None => panic!("stand-in path is UTF-8"),
            };
            run_generator_controls_with_program(
                root.as_path(),
                program_text,
                Duration::from_secs(10),
            )
        } else {
            // What: A missing working directory makes the production word fail to start.
            // Why:  The captured refusal names "cargo nextest".
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await controls({ root });
            // ```
            run_generator_controls(root.as_path(), Duration::from_secs(10))
        };
        let expected: &Value = field(case_value, "expected");
        if boolean(field(expected, "ok")) {
            // What: Accepted cases compare the typed outcome and recorded invocation.
            // Why:  The invocation pins arguments,
            //  cwd and CARGO_TARGET_DIR.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assert.deepEqual(actual, expected.value);
            // ```
            let actual: ControlsOutcome = match result {
                Ok(outcome) => outcome,
                Err(error) => panic!("{case_id} must succeed, got {error}"),
            };
            assert_eq!(
                outcome_json(&actual),
                *field(expected, "value"),
                "{case_id}"
            );
            let invocations: Vec<Value> =
                read_invocations(program_directory.as_path());
            let root_text: String = path_text(root.as_path());
            let replacements: Vec<(String, String)> =
                vec![(root_text, String::from("<root>"))];
            let mut normalized: Vec<Value> = Vec::<Value>::new();
            for invocation in &invocations {
                normalized.push(replace_strings(invocation, &replacements));
            }
            assert_eq!(
                Value::Array(normalized),
                *field(case_value, "invocations"),
                "{case_id}"
            );
        } else {
            // What: Rejected cases compare error class name and sentence.
            // Why:  Start refusals are user-facing negative paths.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assert.equal(error.name, expected.error.name);
            // assert.equal(error.message, expected.error.message);
            // ```
            let error: GeneratorControlsError = match result {
                Ok(_) => panic!("{case_id} must be rejected"),
                Err(caught) => caught,
            };
            let expected_error: &Value = field(expected, "error");
            assert_eq!(
                error.name(),
                string(field(expected_error, "name")),
                "{case_id}"
            );
            assert_eq!(
                error.to_string(),
                string(field(expected_error, "message")),
                "{case_id}"
            );
        }
    }
}

#[test]
fn fuzz_controls_runner_deadline_stops_the_stand_in() {
    // What: `parent` holds the disposable root and stand-in for the bound test.
    // Why:  No real program runs and the child sleeps only long enough to cross the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = mkdtemp(join(scratchParent, 'fuzz-controls-deadline-'));
    // ```
    let parent = disposable("fuzz-controls-deadline-");
    let root: PathBuf = parent.path().join("root");
    let fuzz_folder: PathBuf = root
        .join("package")
        .join("git-policy")
        .join("cli.fuzz");
    if let Err(error) = fs::create_dir_all(fuzz_folder.as_path()) {
        panic!("create deadline cwd {}: {error}", fuzz_folder.display());
    }
    let program_directory: PathBuf = parent.path().join("bin");
    let outcome: Value = object_of(vec![
        ("stdout", Value::from("")),
        ("stderr", Value::from("")),
        ("status", Value::from(0)),
        ("sleepMilliseconds", Value::from(500)),
    ]);
    let program: PathBuf = write_stand_in(
        program_directory.as_path(),
        &Value::Array(vec![outcome]),
    );
    let program_text: &str = match program.to_str() {
        Some(text) => text,
        None => panic!("stand-in path is UTF-8"),
    };
    // What: Run with a short deadline against the sleeping stand-in.
    // Why:  The shared supervisor must return the typed deadline failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await controls({ root, deadlineMilliseconds: 50 });
    // ```
    let result: Result<ControlsOutcome, GeneratorControlsError> =
        run_generator_controls_with_program(
            root.as_path(),
            program_text,
            Duration::from_millis(50),
        );
    let error: GeneratorControlsError = match result {
        Ok(_) => panic!("sleeping child must reach deadline"),
        Err(caught) => caught,
    };
    assert_eq!(error.name(), "NativeVerificationError");
    let message: String = error.to_string();
    assert!(!message.is_empty(), "deadline error names its bound");
}

#[test]
fn fuzz_controls_result_lines_keep_only_prefixed_bracket_lines() {
    // What: `lines` is a direct exercise of the result-line filter.
    // Why:  It checks fail and pass prefixes,
    //  JavaScript trim and bracket presence independently of a child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = resultLines({ output, keyword: 'FAIL' });
    // ```
    let output: &str = "\tFAIL [ 0.1s] one\nFAIL missing bracket\nPASS [ 0.2s] two\n\u{FEFF}PASS [ 0.3s] three\n";
    assert_eq!(
        result_lines_of(output, NextestResultKind::Fail),
        vec![String::from("FAIL [ 0.1s] one")]
    );
    assert_eq!(
        result_lines_of(output, NextestResultKind::Pass),
        vec![
            String::from("PASS [ 0.2s] two"),
            String::from("PASS [ 0.3s] three"),
        ]
    );
    // What: Parse a direct outcome with an empty status to check the optional field.
    // Why:  A signaled command has no status and notice still depends on failures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parseControlsOutcome(undefined, 'FAIL [ 0.1s] x\n', '');
    // ```
    let parsed: ControlsOutcome =
        parse_controls_outcome(None, "FAIL [ 0.1s] x\n", "");
    assert_eq!(parsed.status, None);
    assert_eq!(parsed.failed, vec![String::from("x")]);
    assert_eq!(parsed.passed, 0);
}

#[test]
fn fuzz_controls_noticed_truth_table() {
    // What: Check the notice condition for every status presence and failure emptiness.
    // Why:  Notice requires both a nonzero-or-absent status and one failing name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const status of [undefined, 0, 1, 2]) for (const failed of [[], ['x']]) assert.equal(noticed(status, failed), status !== 0 && failed.length > 0);
    // ```
    let statuses: [Option<i32>; 4] = [None, Some(0), Some(1), Some(2)];
    let failed_sets: [Vec<String>; 2] = [
        Vec::<String>::new(),
        vec![String::from("controls::tests::x")],
    ];
    for status in statuses {
        for failed in &failed_sets {
            let outcome: ControlsOutcome = ControlsOutcome {
                status,
                failed: failed.clone(),
                passed: 0,
                output: String::new(),
            };
            let expected: bool = status != Some(0) && !failed.is_empty();
            assert_eq!(
                controls_noticed(&outcome),
                expected,
                "status {status:?}, failed {failed:?}"
            );
        }
    }
}
