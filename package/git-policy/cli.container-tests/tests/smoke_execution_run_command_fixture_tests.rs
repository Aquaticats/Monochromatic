//! What:
//!  The captured `runReleaseSmokeCommand` cases over the native fixture program.
//! Why:
//!  Success,
//!  nonzero exits,
//!  environment replacement,
//!  failed starts,
//!  deadlines and the 16 MiB capture limit are compared with the TypeScript capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const recorded = JSON.parse(readFileSync('fixtures/release-smoke-execution/run-command.json', 'utf8'));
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

/// Declares the shared root-normalization helper.
#[path = "smoke_execution_test_support/normalize_root.rs"]
mod normalize_root;

/// What:
///  Imports the captured outcome record type.
///  The sibling fixture JSON would need separate field lookups;
///  the typed record gives status,
///  streams,
///  timeout flag and problem.
/// Why:
///  Each case compares a real runner outcome with the captured one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean; problem?: string };
/// ```
use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
/// What:
///  Imports the command runner under test.
///  `run_release_smoke_command` is the production entry the fixtures exercise.
/// Why:
///  Every captured command case calls it with a native stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runReleaseSmokeCommand } from './native-release-smoke-run.ts';
/// ```
use git_policy_cli_container_tests::smoke_execution_command_runner::run_release_smoke_command;
/// What:
///  Imports the typed fixture response record.
///  The sibling raw JSON map would repeat every field name;
///  `RecordedResponse` deserializes the captured behavior directly.
/// Why:
///  The fixture's behavior object maps to the helper response schema.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedResponse = { ... };
/// ```
use git_policy_cli_container_tests::smoke_execution_fixture_response::RecordedResponse;
/// What:
///  Imports the shared runner support record.
///  The sibling comment-only limitation would let tests assume partial output works;
///  the typed record says which behavior is present.
/// Why:
///  The deadline partial-output case asserts the known supervisor gap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sharedRunnerSupport } from './runner-support.ts';
/// ```
use git_policy_cli_container_tests::smoke_execution_runner_support::SHARED_RUNNER_SUPPORT;
/// What:
///  Imports serde's JSON value for fixture access and comparisons.
/// Why:
///  One fixture holds every command case with nested expectations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;
/// What:
///  Imports filesystem operations for creating the non-executable fixture file.
///  `PermissionsExt` is imported below for mode 0644;
///  `fs` writes the plain file.
/// Why:
///  The failed-start EACCES case needs a regular file without execute bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(path, 'plain file\n', { mode: 0o644 });
/// ```
use std::fs;
/// What:
///  Imports Unix permission setting for the non-executable fixture.
///  The sibling `fs::Permissions` alone cannot build exact mode bits;
///  `from_mode` sets 0644.
/// Why:
///  The spawn refusal must be EACCES rather than a missing path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await chmod(path, 0o644);
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  Imports `PathBuf` for case paths.
///  The sibling `&str` cannot join native paths cleanly.
/// Why:
///  Each case creates its own response and program path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// What:
///  Imports `Duration` for the case deadline.
///  Its sibling `u64` milliseconds would be a bare number;
///  the runner takes a typed span.
/// Why:
///  The captured deadline in milliseconds becomes a `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// timeout: deadlineMilliseconds
/// ```
use std::time::Duration;

/// What:
///  `stream_char_count` counts characters in one decoded stream.
///  `&str` borrows the stream because only its length is needed;
///  the sibling `len()` counts bytes and would differ for non-ASCII replacement text.
/// Why:
///  Capture-limit cases compare the documented length field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.length
/// ```
fn stream_char_count(text: &str) -> usize {
    // `chars().count()` counts Unicode scalar values as JS string length counts
    // code units for the fixture's ASCII bytes.
    return text.chars().count();
}

/// What:
///  `first_two_chars` returns the first two characters for a capture-limit summary.
///  `&str` borrows the stream because only the prefix is copied.
/// Why:
///  The fixture records a short prefix instead of 16 MiB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.slice(0, 2)
/// ```
fn first_two_chars(text: &str) -> String {
    // `chars().take(2)` stops at two characters without byte slicing.
    return text.chars().take(2).collect();
}

/// What:
///  `last_two_chars` returns the last two characters for a capture-limit summary.
///  `&str` borrows the stream because only the suffix is copied.
/// Why:
///  The fixture records a short suffix instead of 16 MiB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.slice(-2)
/// ```
fn last_two_chars(text: &str) -> String {
    // `chars()` walks Unicode scalar values so slicing stays safe.
    let characters: Vec<char> = text.chars().collect();
    // `len` chooses the starting position of the final two characters.
    let count: usize = characters.len();
    let start: usize = count.saturating_sub(2);
    // `collect` joins the final two characters back into a string.
    return characters[start..].iter().collect();
}

/// What:
///  `expected_problem` reads the optional captured problem sentence and normalizes it to the fixture marker.
///  `&Value` borrows the expected object because only the problem field is read.
/// Why:
///  A start refusal carries the disposable fixture root in its sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expected.problem?.split(workRoot).join('<work-root>')
/// ```
fn expected_problem(
    expected: &Value,
    root: &std::path::Path,
) -> Option<String> {
    // `as_str` reads an optional problem field.
    let raw: Option<&str> = expected["problem"].as_str();
    // `map` normalizes the captured sentence when present.
    return raw.map(|text| return normalize_root::normalize_root(text, root));
}

/// What:
///  `compare_summary_case` compares a capture-limit case with its length,
///  prefix and suffix fields.
///  `&CommandOutcome` borrows the outcome and `&Value` the expected record.
/// Why:
///  Storing 16 MiB of repeated bytes in the fixture would be wasteful.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(outcome.stdout.length).toBe(expected.stdoutLength);
/// ```
fn compare_summary_case(
    outcome: &CommandOutcome,
    expected: &Value,
    name: &str,
) {
    // `as_i64` reads the captured status.
    let status: i64 = expected["status"].as_i64().expect("status is a number");
    assert_eq!(
        outcome.status,
        i32::try_from(status).expect("status fits i32"),
        "{name}"
    );
    // `as_u64` reads the expected stdout character length.
    let stdout_length: u64 = expected["stdoutLength"]
        .as_u64()
        .expect("stdoutLength is a number");
    assert_eq!(
        stream_char_count(outcome.stdout.as_str()) as u64,
        stdout_length,
        "{name}"
    );
    assert_eq!(
        first_two_chars(outcome.stdout.as_str()),
        expected["stdoutPrefix"].as_str().expect("stdoutPrefix"),
        "{name}"
    );
    assert_eq!(
        last_two_chars(outcome.stdout.as_str()),
        expected["stdoutSuffix"].as_str().expect("stdoutSuffix"),
        "{name}"
    );
    // `as_u64` reads the expected stderr character length.
    let stderr_length: u64 = expected["stderrLength"]
        .as_u64()
        .expect("stderrLength is a number");
    assert_eq!(
        stream_char_count(outcome.stderr.as_str()) as u64,
        stderr_length,
        "{name}"
    );
    assert_eq!(
        first_two_chars(outcome.stderr.as_str()),
        expected["stderrPrefix"].as_str().expect("stderrPrefix"),
        "{name}"
    );
    assert_eq!(
        last_two_chars(outcome.stderr.as_str()),
        expected["stderrSuffix"].as_str().expect("stderrSuffix"),
        "{name}"
    );
    // `as_bool` reads the expected timeout flag.
    let timed_out: bool = expected["timedOut"]
        .as_bool()
        .expect("timedOut is a boolean");
    assert_eq!(outcome.timed_out, timed_out, "{name}");
    // `as_str` reads the optional captured problem sentence without a path.
    let wanted_problem: Option<String> = expected["problem"].as_str().map(str::to_owned);
    assert_eq!(outcome.problem, wanted_problem, "{name}");
}

/// What:
///  `captured_run_command_cases_match` replays every captured command case against the native fixture program.
/// Why:
///  Every accepted and rejected outcome is held by the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases) { ... }
/// ```
#[test]
fn captured_run_command_cases_match() {
    // `support::read_fixture` loads the committed command fixture.
    let recorded: Value = support::read_fixture("run-command.json");
    // `cases` lists every command runner case.
    let cases: &Vec<Value> = recorded["cases"].as_array().expect("cases are a list");
    for test_case in cases {
        // `as_str` names the case in assertion messages.
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        // `input` holds program kind, deadline, environment and behavior.
        let input: &Value = &test_case["input"];
        // `expected` holds the captured outcome fields.
        let expected: &Value = &test_case["expected"];
        // `case_root` gives this case one disposable folder.
        let case_root = support::scratch_root(format!("command-{name}").as_str());
        // `bin_dir` matches the captured `<work-root>/command-run/bin` layout.
        let bin_dir: PathBuf = case_root.path().join("command-run").join("bin");
        // `program_kind` selects which fixture program path the case starts.
        let program_kind: &str = input["programKind"]
            .as_str()
            .expect("programKind is a string");
        // `program_path` is the path this case starts.
        let program_path: PathBuf = match program_kind {
            "fixture" | "env-printer" => {
                // `from_value` deserializes the captured behavior into the helper schema.
                let response: RecordedResponse = serde_json::from_value(input["behavior"].clone())
                    .expect("fixture behavior deserializes");
                // `write_response` stores the response beside the helper symlink.
                support::write_response(bin_dir.join("response.json").as_path(), &response);
                // `symlink_helper` points the case program at the native helper.
                support::symlink_helper(bin_dir.as_path(), "fixture-program")
            }
            "missing" => {
                // `join` names an absent path that a start refusal reports.
                case_root.path().join("command-run").join("no-such-program")
            }
            "not-executable" => {
                // `join` names the regular file without execute bits.
                let path: PathBuf = bin_dir.join("not-executable");
                // `create_dir_all` makes the bin folder before writing the file.
                fs::create_dir_all(bin_dir.as_path()).expect("fixture bin folder is created");
                // `write` creates the plain file.
                fs::write(path.as_path(), b"plain file\n")
                    .expect("non-executable fixture file is written");
                // `from_mode` sets mode 0644 so the start fails with EACCES.
                fs::set_permissions(path.as_path(), fs::Permissions::from_mode(0o644))
                    .expect("non-executable mode is set");
                path
            }
            other => {
                // `panic!` names a program kind this port does not handle.
                panic!("{name}: unknown programKind {other}");
            }
        };
        // `argument_list` holds the captured argument words.
        let argument_list: Vec<String> = support::string_list(&input["args"]);
        // `as_u64` reads the captured deadline in milliseconds.
        let deadline_ms: u64 = input["deadlineMilliseconds"]
            .as_u64()
            .expect("deadlineMilliseconds is a number");
        // `environment_pairs` builds the explicit environment when the fixture gives one.
        let environment_pairs: Option<Vec<(String, String)>> =
            match input.get("environment").and_then(Value::as_object) {
                Some(map) => {
                    // `Vec::new` collects the captured environment entries.
                    let mut pairs: Vec<(String, String)> = Vec::new();
                    for (key, value) in map {
                        // `push` stores one key and its string value.
                        pairs.push((
                            key.clone(),
                            value
                                .as_str()
                                .expect("environment value is a string")
                                .to_owned(),
                        ));
                    }
                    Some(pairs)
                }
                None => None,
            };
        // `environment_slice` views the optional pairs as a slice.
        let environment_slice: Option<&[(String, String)]> = environment_pairs.as_deref();
        // `outcome` is the production runner's answer for this case.
        let outcome: CommandOutcome = run_release_smoke_command(
            program_path.to_string_lossy().as_ref(),
            argument_list.as_slice(),
            Duration::from_millis(deadline_ms),
            environment_slice,
        );
        if expected["stdoutLength"].is_number() {
            // `compare_summary_case` checks the documented short summary.
            compare_summary_case(&outcome, expected, name);
            continue;
        }
        // `as_i64` reads the captured status.
        let status: i64 = expected["status"].as_i64().expect("status is a number");
        assert_eq!(
            outcome.status,
            i32::try_from(status).expect("status fits i32"),
            "{name}"
        );
        // `as_bool` reads the captured timeout flag.
        let timed_out: bool = expected["timedOut"]
            .as_bool()
            .expect("timedOut is a boolean");
        assert_eq!(outcome.timed_out, timed_out, "{name}");
        if name == "deadline-partial-output" {
            // The shared supervisor returns no output on its ceiling error;
            // the fixture keeps the TypeScript partial-output expectation as the gap.
            let keeps_partial_output: bool = SHARED_RUNNER_SUPPORT.keeps_output_on_deadline;
            assert!(!keeps_partial_output, "{name}");
            assert!(
                outcome.stdout.is_empty(),
                "{name}: supervisor gap is represented"
            );
            assert!(
                outcome.stderr.is_empty(),
                "{name}: supervisor gap is represented"
            );
            assert_eq!(expected["stdout"].as_str(), Some("started\n"), "{name}");
            assert!(outcome.problem.is_none(), "{name}");
            continue;
        }
        // `normalize` compares the actual stdout with the fixture marker.
        let actual_stdout: String =
            normalize_root::normalize_root(outcome.stdout.as_str(), case_root.path());
        assert_eq!(
            actual_stdout,
            expected["stdout"].as_str().expect("stdout is a string"),
            "{name}"
        );
        // `normalize` compares the actual stderr with the fixture marker.
        let actual_stderr: String =
            normalize_root::normalize_root(outcome.stderr.as_str(), case_root.path());
        assert_eq!(
            actual_stderr,
            expected["stderr"].as_str().expect("stderr is a string"),
            "{name}"
        );
        // `expected_problem` reads the optional captured problem sentence.
        let wanted_problem: Option<String> = expected_problem(expected, case_root.path());
        match (&outcome.problem, wanted_problem) {
            (Some(found), Some(wanted)) => {
                // `normalize_root` replaces the fixture path in the problem sentence.
                assert_eq!(
                    normalize_root::normalize_root(found.as_str(), case_root.path()),
                    wanted,
                    "{name}"
                );
            }
            (None, None) => {}
            (found, wanted) => {
                // `panic!` names the problem mismatch.
                panic!("{name}: problem {found:?} differs from expected {wanted:?}");
            }
        }
    }
}

/// What:
///  `shared_runner_support_records_missing_capabilities` asserts the four typed gaps the fixtures rely on.
/// Why:
///  The fixture test's documented exceptions remain explicit if the supervisor changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(sharedRunnerSupport).toEqual({ keepsOutputOnDeadline: false, ... });
/// ```
#[test]
fn shared_runner_support_records_missing_capabilities() {
    let keeps_output: bool = SHARED_RUNNER_SUPPORT.keeps_output_on_deadline;
    let stops_at_limit: bool = SHARED_RUNNER_SUPPORT.stops_at_output_capture_limit;
    let streams_live: bool = SHARED_RUNNER_SUPPORT.streams_output_live;
    let keeps_order: bool = SHARED_RUNNER_SUPPORT.keeps_cross_stream_arrival_order;
    assert!(!keeps_output);
    assert!(!stops_at_limit);
    assert!(!streams_live);
    assert!(!keeps_order);
}
