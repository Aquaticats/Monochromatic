//! What:
//!  The captured host control runner cases over the native `pants` stand-in.
//! Why:
//!  Invocation arguments and nextest status levels,
//!  stderr capture,
//!  nonzero exits,
//!  signal endings and deadline stops are compared with the TypeScript capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const recorded = JSON.parse(readFileSync('fixtures/release-smoke-execution/host-control-run.json', 'utf8'));
//! ```

use monochromatic_empty_home as _;

/// What:
///  Declares the shared fixture helper module.
/// Why:
///  The test needs scratch folders,
///  fixture reading and helper symlinks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support.ts';
/// ```
#[path = "smoke_execution_test_support/mod.rs"]
mod support;

/// What:
///  Imports the typed response record for the fixture program.
///  The sibling raw map would repeat every camelCase field name.
/// Why:
///  Each case materializes one response file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedResponse = { ... };
/// ```
use git_policy_cli_container_tests::smoke_execution_fixture_response::RecordedResponse;
/// What:
///  Imports the typed ending and run records for comparison.
///  The sibling raw `Value` would require comparing every field manually;
///  the typed record names the captured ending.
/// Why:
///  Expected runs compare ending,
///  output and timeout flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HostControlRun } from './native-release-host-control-run.ts';
/// ```
use git_policy_cli_container_tests::smoke_execution_host_control_records::{
    HostControlEnding,
    HostControlRun,
};
/// What:
///  Imports the host control runner entry with an injectable program.
///  The sibling `run_host_controls_on_this_host` would search the host's PATH
///  for `pants`;
///  the injectable entry starts the fixture program directly.
/// Why:
///  Captured cases run a disposable program named `pants`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runHostControlsOnThisHost } from './native-release-host-control-run.ts';
/// ```
use git_policy_cli_container_tests::smoke_execution_host_control_run::run_host_controls_with_program;
/// What:
///  Imports the shared runner support record.
///  The sibling comment would let a deadline case assume partial output is available;
///  the typed record names the gap.
/// Why:
///  The partial-output deadline case asserts the known supervisor gap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sharedRunnerSupport } from './runner-support.ts';
/// ```
use git_policy_cli_container_tests::smoke_execution_runner_support::SHARED_RUNNER_SUPPORT;
/// What:
///  Imports serde's JSON value for fixture access and comparisons.
/// Why:
///  One fixture holds every host run case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;
/// What:
///  Imports filesystem reading for the recorded invocation file.
///  The sibling `serde_json::from_reader` would need a file handle;
///  `fs::read` reads the small record whole.
/// Why:
///  Each case compares the helper's recorded arguments and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(recordPath, 'utf8'))
/// ```
use std::fs;
/// What:
///  Imports `PathBuf` for case paths.
///  The sibling `&str` cannot join native paths cleanly.
/// Why:
///  Each case owns a folder,
///  response file and record file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// What:
///  Imports `Duration` for the run deadline.
///  Its sibling seconds as bare numbers would lose the unit;
///  the runner takes typed duration.
/// Why:
///  The captured deadline in seconds becomes a duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setTimeout(stop, limitSeconds * 1000)
/// ```
use std::time::Duration;

/// What:
///  `expected_ending` rebuilds the captured ending object.
///  `&Value` borrows the expectation because only ending fields are read.
/// Why:
///  The runner's typed ending compares with the fixture's kind,
///  status or signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostControlEnding = { kind: 'exited'; status: number } | { kind: 'stopped'; signal: string };
/// ```
fn expected_ending(value: &Value) -> HostControlEnding {
    // `as_str` reads the ending kind.
    let kind: &str = value["kind"].as_str().expect("ending kind is a string");
    // `match` rebuilds the captured ending variant.
    return match kind {
        "exited" => {
            // `as_i64` reads the exit status.
            let status: i64 = value["status"].as_i64().expect("exited status is a number");
            // `try_from` narrows the status to the record width.
            HostControlEnding::Exited {
                status: i32::try_from(status).expect("exited status fits i32"),
            }
        }
        "stopped" => {
            // `as_str` reads the signal name.
            let signal: &str = value["signal"]
                .as_str()
                .expect("stopped signal is a string");
            // `Stopped` carries the signal text.
            HostControlEnding::Stopped {
                signal: signal.to_owned(),
            }
        }
        other => {
            // `panic!` names an unknown ending shape.
            panic!("unknown expected host control ending {other}");
        }
    };
}

/// What:
///  `captured_host_control_run_cases_match` replays every captured run case through the native stand-in.
/// Why:
///  Arguments,
///  environment,
///  captured stream,
///  signal ending and deadline timeout are held by the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases) { ... }
/// ```
#[test]
fn captured_host_control_run_cases_match() {
    // `support::read_fixture` loads the committed host run fixture.
    let recorded: Value = support::read_fixture("host-control-run.json");
    // `cases` lists every host run case.
    let cases: &Vec<Value> = recorded["cases"].as_array().expect("cases are a list");
    for test_case in cases {
        // `as_str` names the case in assertion messages.
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        // `input` holds filters, limit and stand-in response.
        let input: &Value = &test_case["input"];
        // `expected` holds the captured run and recorded invocation.
        let expected: &Value = &test_case["expected"];
        // `case_root` gives this case one disposable folder.
        let case_root = support::scratch_root(format!("host-run-{name}").as_str());
        // `record_path` is where the stand-in writes its invocation record.
        let record_path: PathBuf = case_root.path().join("record.json");
        // `from_value` deserializes the captured stand-in response.
        let mut response: RecordedResponse = serde_json::from_value(input["response"].clone())
            .expect("host run response deserializes");
        // `record_path` tells the helper where to write the invocation record.
        response.record_path = Some(record_path.to_string_lossy().into_owned());
        // `write_response` writes response.json beside the stand-in symlink.
        support::write_response(case_root.path().join("response.json").as_path(), &response);
        // `program_path` points the case program at the native helper.
        let program_path: PathBuf = support::symlink_helper(case_root.path(), "pants");
        // `filter_words` holds the captured test filter words.
        let filter_words: Vec<String> = support::string_list(&input["filters"]);
        // `as_f64` reads the captured limit in seconds.
        let limit_seconds: f64 = input["limitSeconds"]
            .as_f64()
            .expect("limitSeconds is a number");
        // `run_result` executes the host run through the production runner.
        let run_result: Result<HostControlRun, git_policy_cli_container_tests::smoke_execution_host_control_records::HostControlRunError> =
            run_host_controls_with_program(
                program_path.to_string_lossy().as_ref(),
                filter_words.as_slice(),
                Duration::from_secs_f64(limit_seconds),
            );
        // `expect` states the captured run must start and finish.
        let run: HostControlRun =
            run_result.unwrap_or_else(|error| panic!("{name}: runner failed: {error}"));
        // `wanted_run` is the captured run record.
        let wanted_run: &Value = &expected["run"];
        assert_eq!(run.ending, expected_ending(&wanted_run["ending"]), "{name}");
        // `as_bool` reads the captured timeout flag.
        let timed_out: bool = wanted_run["timedOut"]
            .as_bool()
            .expect("timedOut is a boolean");
        assert_eq!(run.timed_out, timed_out, "{name}");
        // `as_str` reads the captured output text.
        let wanted_output: &str = wanted_run["output"].as_str().expect("output is a string");
        if timed_out && !wanted_output.is_empty() {
            // The shared supervisor returns no output on its ceiling error;
            // the fixture keeps the TypeScript partial-output expectation as the gap.
            let keeps_partial_output: bool = SHARED_RUNNER_SUPPORT.keeps_output_on_deadline;
            assert!(!keeps_partial_output, "{name}");
            assert!(
                run.output.is_empty(),
                "{name}: supervisor gap is represented"
            );
        } else {
            assert_eq!(run.output, wanted_output, "{name}");
        }
        // `read` loads the helper's invocation record bytes.
        let record_bytes: Vec<u8> =
            fs::read(record_path.as_path()).expect("invocation record is readable");
        // `from_slice` parses the recorded JSON.
        let actual_record: Value = serde_json::from_slice(record_bytes.as_slice())
            .expect("invocation record is valid JSON");
        assert_eq!(actual_record, expected["recorded"], "{name}");
    }
}
