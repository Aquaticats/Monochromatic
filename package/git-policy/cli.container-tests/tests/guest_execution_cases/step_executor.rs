//! Compare the production step executor with the captured TypeScript cases.

use crate::support;

// Import the production runner and the step/host command helpers.
// Why: The fixture records their statuses, refusals and log files.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runStepCommand, runRequiredStepCommand, runQuietStepCommand, runVisibleStepCommand } from './mvm-guest-step-command.ts';
// ```
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    SupervisorProgramRunner,
};
use git_policy_cli_container_tests::guest_execution_step_commands::{
    answer_of_host_command,
    capture_host_command,
    read_log,
    run_quiet_step_command,
    run_required_step_command,
    run_step_command,
    run_visible_step_command,
    status_of,
};

// Import the existing typed request models.
// Why: The test builds the same records every guest step uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GuestStepCommandRequest } from './mvm-guest-step-command-the-step-ending.ts';
// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};

// Import the refusal type for outcome records.
// Why: Failed runs are compared by the captured error shape.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GuestScriptRefusal } from './mvm-guest-error.ts';
// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

// Import JSON value and filesystem helpers.
// Why: Each case's preexisting log and answers are materialized in a disposable folder.
//
// In TS you'd write (pseudocode):
// ```ts
// JSON.parse(readFileSync(path, 'utf8'));
// ```
use serde_json::Value;
use std::fs;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

// Import `Write` to write the preexisting log content.
// Why: Captured preexisting logs are written before the command runs.
//
// In TS you'd write (pseudocode):
// ```ts
// writeFileSync(logPath, content);
// ```
use std::io::Write;

/// Write one preexisting log with the captured owner-only mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(logPath, content, { mode: 0o600 });
/// ```
fn write_preexisting_log(
    case_dir: &Path,
    log: &str,
    content: &str,
) {
    // Create the log with explicit 0600 permissions so the recorded mode is stable.
    // Why: `fs::write` follows the process umask, which differs between machines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(caseDir, 'logs', log), content, { mode: 0o600 });
    // ```
    let path = case_dir.join("logs").join(log);
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true).mode(0o600);
    let mut file = options
        .open(path.as_path())
        .expect("preexisting log is opened");
    file.write_all(content.as_bytes())
        .expect("preexisting log is written");
}

/// Build the outcome JSON of one host answer result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ ok: true, value: { status, stdout, stderr, timedOut, ...(problem ? { problem } : {}) } });
/// ```
fn host_answer_outcome(result: Result<GuestHostCommandOutcome, GuestScriptRefusal>) -> Value {
    // Map the answer to the captured GateCommandOutcome shape.
    // Why: The fixture records status, both streams, timeout flag and start problem.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outcomeOf(() => answerOfHostCommand(request));
    // ```
    return match result {
        Ok(outcome) => {
            let mut fields: Vec<(&str, Value)> = vec![
                ("status", Value::from(outcome.status)),
                ("stdout", Value::String(outcome.stdout)),
                ("stderr", Value::String(outcome.stderr)),
                ("timedOut", Value::Bool(outcome.timed_out)),
            ];
            if let Some(problem) = outcome.problem {
                fields.push(("problem", Value::String(problem)));
            }
            support::object_of(vec![
                ("ok", Value::Bool(true)),
                ("value", support::object_of(fields)),
            ])
        }
        Err(refusal) => support::object_of(vec![
            ("ok", Value::Bool(false)),
            ("error", support::error_object(&refusal)),
        ]),
    };
}

/// Normalize the spawn-refusal message or problem field of one expected record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (expected.outcome.error?.message?.startsWith('spawn ')) expected.outcome.error.message = '<spawn-refusal>';
/// ```
fn normalized_expected(
    expected: &Value,
    name: &str,
) -> Value {
    // Copy the expected record and normalize only the documented OS sentence.
    // Why: The fixture records Node's `spawn ... ENOENT` text and Rust reports its own OS text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copy = structuredClone(expected); if (copy.outcome.error?.message?.startsWith('spawn ')) copy.outcome.error.message = '<spawn-refusal>'; return copy;
    // ```
    let mut copy: Value = expected.clone();
    if name == "step-start-refused" {
        let message: &mut Value = &mut copy["outcome"]["error"]["message"];
        *message = Value::String(String::from("<spawn-refusal>"));
    }
    if name == "answer-missing-program" {
        let problem: &mut Value = &mut copy["outcome"]["value"]["problem"];
        *problem = Value::String(String::from("<spawn-refusal>"));
    }
    return copy;
}

#[test]
fn step_executor_cases_match_calls_outcomes_and_logs() {
    let document: Value = support::fixture("step-executor.json");
    for test_case in support::cases(&document) {
        let name: &str = support::field(test_case, "name");
        let scratch: tempfile::TempDir = support::fresh_case("step");
        let case_dir: &Path = scratch.path();
        let input: Value = support::materialize(&test_case["input"], case_dir);
        let operation: &str = support::field(&input, "operation");
        let program: String = support::field(&input, "program").to_owned();
        let argument_words: Vec<String> = support::string_list(&input["argumentWords"]);
        let log: String = support::field(&input, "log").to_owned();
        let timeout_milliseconds: i64 = support::integer(&input, "timeoutMilliseconds");
        if let Some(existing) = input["preexistingLog"].as_str() {
            write_preexisting_log(case_dir, log.as_str(), existing);
        }
        let answers: &Value = &input["answers"];
        if answers
            .as_array()
            .map(|items| return !items.is_empty())
            .unwrap_or(false)
        {
            let materialized: Value = support::materialized_answers(answers, case_dir);
            support::write_stand_in(case_dir, program.as_str(), &materialized);
        }
        let runner: SupervisorProgramRunner =
            SupervisorProgramRunner::with_environment(support::environment_for(case_dir));
        let mut active_runner = runner;
        let log_path: String = case_dir
            .join("logs")
            .join(log.as_str())
            .to_string_lossy()
            .into_owned();
        let mut actual: Value = match operation {
            "runStepCommand" => {
                let request: GuestStepCommandRequest = GuestStepCommandRequest {
                    log_directory: case_dir.join("logs").to_string_lossy().into_owned(),
                    program: program.clone(),
                    argument_words,
                    log: log.clone(),
                    timeout_milliseconds,
                };
                let result: Result<i32, GuestScriptRefusal> =
                    run_step_command(&mut active_runner, &request);
                support::object_of(vec![
                    (
                        "outcome",
                        support::normalize(&support::status_outcome(&result), case_dir),
                    ),
                    ("calls", support::read_calls(case_dir)),
                    (
                        "logFile",
                        support::file_record(case_dir, format!("logs/{log}").as_str()),
                    ),
                ])
            }
            "runRequiredStepCommand" => {
                let request: GuestStepCommandRequest = GuestStepCommandRequest {
                    log_directory: case_dir.join("logs").to_string_lossy().into_owned(),
                    program: program.clone(),
                    argument_words,
                    log: log.clone(),
                    timeout_milliseconds,
                };
                let result: Result<(), GuestScriptRefusal> =
                    run_required_step_command(&mut active_runner, &request);
                support::object_of(vec![
                    (
                        "outcome",
                        support::normalize(&support::void_outcome(&result), case_dir),
                    ),
                    ("calls", support::read_calls(case_dir)),
                    (
                        "logFile",
                        support::file_record(case_dir, format!("logs/{log}").as_str()),
                    ),
                    (
                        "failedFile",
                        support::file_record(case_dir, format!("logs/{log}.failed").as_str()),
                    ),
                ])
            }
            "runQuietStepCommand" | "runVisibleStepCommand" => {
                let request: GuestQuietCommandRequest = GuestQuietCommandRequest {
                    program: program.clone(),
                    argument_words,
                    timeout_milliseconds,
                };
                let result: Result<i32, GuestScriptRefusal> = if operation == "runQuietStepCommand"
                {
                    run_quiet_step_command(&mut active_runner, &request)
                } else {
                    run_visible_step_command(&mut active_runner, &request)
                };
                support::object_of(vec![
                    (
                        "outcome",
                        support::normalize(&support::status_outcome(&result), case_dir),
                    ),
                    ("calls", support::read_calls(case_dir)),
                    (
                        "logFile",
                        support::file_record(case_dir, format!("logs/{log}").as_str()),
                    ),
                ])
            }
            "statusOf" => {
                let request: GuestHostCommandRequest = GuestHostCommandRequest {
                    program: program.clone(),
                    args: argument_words,
                    timeout_milliseconds,
                };
                let result: Result<i32, GuestScriptRefusal> =
                    status_of(&mut active_runner, &request);
                support::object_of(vec![
                    (
                        "outcome",
                        support::normalize(&support::status_outcome(&result), case_dir),
                    ),
                    ("calls", support::read_calls(case_dir)),
                ])
            }
            "answerOfHostCommand" => {
                let request: GuestHostCommandRequest = GuestHostCommandRequest {
                    program: program.clone(),
                    args: argument_words,
                    timeout_milliseconds,
                };
                let result: Result<GuestHostCommandOutcome, GuestScriptRefusal> =
                    answer_of_host_command(&mut active_runner, &request);
                let mut outcome: Value = support::normalize(&host_answer_outcome(result), case_dir);
                if name == "answer-missing-program" {
                    outcome["value"]["problem"] = Value::String(String::from("<spawn-refusal>"));
                }
                support::object_of(vec![
                    ("outcome", outcome),
                    ("calls", support::read_calls(case_dir)),
                ])
            }
            "captureHostCommand" => {
                let request: GuestHostCommandRequest = GuestHostCommandRequest {
                    program: program.clone(),
                    args: argument_words,
                    timeout_milliseconds,
                };
                let result: Result<String, GuestScriptRefusal> =
                    capture_host_command(&mut active_runner, &request);
                support::object_of(vec![
                    (
                        "outcome",
                        support::normalize(&support::string_outcome(&result), case_dir),
                    ),
                    ("calls", support::read_calls(case_dir)),
                ])
            }
            "readLog" => {
                let result: Result<String, GuestScriptRefusal> = read_log(log_path.as_str());
                support::object_of(vec![
                    (
                        "outcome",
                        support::normalize(&support::string_outcome(&result), case_dir),
                    ),
                    ("calls", support::read_calls(case_dir)),
                    (
                        "file",
                        support::file_record(case_dir, format!("logs/{log}").as_str()),
                    ),
                ])
            }
            other => panic!("{name}: unknown operation {other}"),
        };
        if name == "step-start-refused" {
            actual["outcome"]["error"]["message"] = Value::String(String::from("<spawn-refusal>"));
        }
        assert_eq!(
            actual,
            normalized_expected(&test_case["expected"], name),
            "{name} record"
        );
    }
}
