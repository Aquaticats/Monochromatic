//! Compare the guest CLI hooks with captured cases and cover the Runner completion path.

use crate::support;

// Import the hooks under test.
// Why: The fixture covers selection, script, shared folder and completion.
//
// In TS you'd write (pseudocode):
// ```ts
// import { guestDriverOptions, resolveGuestBackend, guest, ensureTheGuestSharedFolder, awaitDetachedGuestScript } from './mvm-guest-*.ts';
// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    complete_detached_guest_script,
    ensure_guest_shared_folder,
    execution_backend_words_of,
    run_guest_script,
    run_guest_script_with_words,
    select_guest_cli,
};

// Import the production runner and host outcome.
// Why: Script and shared-folder cases run real native stand-ins through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { spawn } from 'node:child_process';
// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;

// Import the existing option, backend, script and refusal models.
// Why: The hooks preserve and consume these shared types.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GuestBackend } from './mvm-guest-backend.ts';
// ```
use git_policy_cli_container_tests::guest_options_backend::{
    guest_backend_of,
    kind_of,
    kind_word,
};
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

// Import JSON and cell types for closure recordings.
// Why: Completion readers record their calls with scripted answers.
//
// In TS you'd write (pseudocode):
// ```ts
// JSON.parse(readFileSync(path, 'utf8'));
// ```
use serde_json::Value;
use std::cell::{
    Cell,
    RefCell,
};
use std::path::Path;

/// Build the fixture JSON of one parsed options record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ step, name, logDir, keepGuest });
/// ```
fn options_value(options: &GuestDriverOptions) -> Value {
    // Map the snake-case Rust fields back to the captured field names.
    // Why: The fixture records the TypeScript option object shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { step: options.step, name: options.name, logDir: options.logDir, keepGuest: options.keepGuest };
    // ```
    return support::object_of(vec![
        ("step", Value::from(options.step.as_str())),
        ("name", Value::from(options.name.as_str())),
        ("logDir", Value::from(options.log_dir.as_str())),
        ("keepGuest", Value::Bool(options.keep_guest)),
    ]);
}

/// Build the fixture JSON of one backend words list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...backend.mvmArgumentWords];
/// ```
fn words_value(words: &[String]) -> Value {
    // Build a JSON array of argument words.
    // Why: Resolved backend expectations compare the selected words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...words];
    // ```
    let mut values: Vec<Value> = Vec::new();
    for word in words {
        values.push(Value::String(word.clone()));
    }
    return Value::Array(values);
}

/// Build the fixture JSON of one selection result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ options, backendWord, resolved });
/// ```
fn selection_value(
    selection: &git_policy_cli_container_tests::guest_execution_guest_cli_hooks::GuestCliSelection
) -> Value {
    // Project options, backend word and resolved backend or refusal.
    // Why: The captured case compares those three values together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { options, backendWord, resolved };
    // ```
    let resolved: Value = match &selection.backend {
        Ok(backend) => support::object_of(vec![
            ("ok", Value::Bool(true)),
            (
                "value",
                support::object_of(vec![
                    ("kind", Value::from(kind_word(backend.kind))),
                    (
                        "mvmArgumentWords",
                        words_value(backend.mvm_argument_words.as_slice()),
                    ),
                ]),
            ),
        ]),
        Err(error) => support::object_of(vec![
            ("ok", Value::Bool(false)),
            (
                "error",
                support::object_of(vec![
                    ("name", Value::from(error.name())),
                    ("message", Value::from(error.message())),
                ]),
            ),
        ]),
    };
    return support::object_of(vec![
        ("options", options_value(&selection.options)),
        ("backendWord", Value::String(selection.backend_word.clone())),
        ("resolved", resolved),
    ]);
}

/// Build the fixture JSON of one chosen guest record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ name: chosen.name, logDir: chosen.logDir });
/// ```
fn chosen_value(chosen: &GuestChosen) -> Value {
    // Map the chosen guest fields back to the fixture names.
    // Why: Completion call records include the chosen guest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: chosen.name, logDir: chosen.logDir };
    // ```
    return support::object_of(vec![
        ("name", Value::String(chosen.name.clone())),
        ("logDir", Value::String(chosen.log_dir.clone())),
    ]);
}

/// Build the fixture JSON of one completion reader call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ chosen, file, ...(pullLog ? { log: pullLog } : {}) });
/// ```
fn reader_call(
    chosen: &GuestChosen,
    file: &str,
    pull_log: Option<&str>,
) -> Value {
    // Build one last-line or pull call record.
    // Why: Completion cases compare the reader calls in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { chosen, file, ...(pullLog ? { log: pullLog } : {}) };
    // ```
    let mut record: Vec<(&str, Value)> = vec![
        ("chosen", chosen_value(chosen)),
        ("file", Value::String(file.to_owned())),
    ];
    if let Some(log_name) = pull_log {
        record.push(("log", Value::String(log_name.to_owned())));
    }
    return support::object_of(record);
}

/// Run one scripted completion case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds, lastLine, pull });
/// ```
fn run_completion_case(case: &Value) -> Value {
    // Replay the scripted last-line and pull answers while recording calls.
    // Why: Completion must pull before judging empty, timeout or status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lastLine = ...; const pull = ...; return outcomeOf(() => awaitDetachedGuestScript(...));
    // ```
    let input: &Value = &case["input"];
    let chosen: GuestChosen = GuestChosen {
        name: support::field(&input["chosen"], "name").to_owned(),
        log_dir: support::field(&input["chosen"], "logDir").to_owned(),
    };
    let log: String = support::field(input, "log").to_owned();
    let finish_timeout_milliseconds: i64 = support::integer(input, "finishTimeoutMilliseconds");
    let last_line_answers: Vec<Value> = input["lastLineAnswers"]
        .as_array()
        .expect("last-line answers")
        .clone();
    let pull_answers: Vec<Value> = input["pullAnswers"]
        .as_array()
        .expect("pull answers")
        .clone();
    let last_line_calls: RefCell<Vec<Value>> = RefCell::new(Vec::new());
    let pull_calls: RefCell<Vec<Value>> = RefCell::new(Vec::new());
    let last_line_index: Cell<usize> = Cell::new(0);
    let pull_index: Cell<usize> = Cell::new(0);
    let outcome: Result<String, GuestScriptRefusal> = complete_detached_guest_script(
        &chosen,
        log.as_str(),
        finish_timeout_milliseconds,
        |call_chosen: &GuestChosen, file: &str| {
            // Record one last-line look and answer its scripted text.
            // Why: The poll sequence and finish time are compared by call order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // lastLineCalls.push({ chosen: callChosen, file }); return lastLineAnswers[index++].value;
            // ```
            last_line_calls
                .borrow_mut()
                .push(reader_call(call_chosen, file, None));
            let at: usize = last_line_index.get();
            last_line_index.set(at.saturating_add(1));
            let answer: &Value = last_line_answers.get(at).expect("last-line answer exists");
            return Ok(answer["value"].as_str().unwrap_or("").to_owned());
        },
        |call_chosen: &GuestChosen, file: &str, pull_log: &str| {
            // Record one pull call and answer its scripted text.
            // Why: A pull happens even when the log ended without a status line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pullCalls.push({ chosen: callChosen, file, log: pullLog }); return pullAnswers[index++].value;
            // ```
            pull_calls
                .borrow_mut()
                .push(reader_call(call_chosen, file, Some(pull_log)));
            let at: usize = pull_index.get();
            pull_index.set(at.saturating_add(1));
            let answer: &Value = pull_answers.get(at).expect("pull answer exists");
            return Ok(answer["value"].as_str().unwrap_or("").to_owned());
        },
    );
    return support::object_of(vec![
        ("outcome", support::string_outcome(&outcome)),
        ("lastLineCalls", Value::Array(last_line_calls.into_inner())),
        ("pullCalls", Value::Array(pull_calls.into_inner())),
    ]);
}

#[test]
fn guest_cli_hook_cases_match_captured_records() {
    let document: Value = support::fixture("guest-cli-hooks.json");
    for test_case in support::cases(&document) {
        let name: &str = support::field(test_case, "name");
        let operation: &str = support::field(test_case, "operation");
        let expected: &Value = &test_case["expected"];
        let input: &Value = &test_case["input"];
        let actual: Value = match operation {
            "optionsAndBackend" => {
                let argv: Vec<String> = support::string_list(&input["argv"]);
                let env_word: Option<&str> = input["env"]["MVM_BACKEND"].as_str();
                let selection = select_guest_cli(
                    argv.as_slice(),
                    support::field(input, "defaultName"),
                    support::field(input, "defaultLogDir"),
                    env_word,
                );
                selection_value(&selection)
            }
            "guestScript" => {
                let scratch: tempfile::TempDir = support::fresh_case("cli-script");
                let case_dir: &Path = scratch.path();
                let materialized: Value = support::materialize(input, case_dir);
                let answers: Value =
                    support::materialized_answers(&materialized["answers"], case_dir);
                support::write_stand_in(case_dir, "mvm", &answers);
                let backend = guest_backend_of(
                    kind_of(support::field(&materialized, "backendKind"))
                        .expect("known backend kind"),
                );
                let chosen: GuestChosen = GuestChosen {
                    name: support::field(&materialized["chosen"], "name").to_owned(),
                    log_dir: case_dir.join("logs").to_string_lossy().into_owned(),
                };
                let runner: SupervisorProgramRunner =
                    SupervisorProgramRunner::with_environment(support::environment_for(case_dir));
                let mut active_runner = runner;
                let result: Result<String, GuestScriptRefusal> = run_guest_script(
                    &mut active_runner,
                    &backend,
                    &chosen,
                    support::field(&materialized, "script"),
                    support::field(&materialized, "log"),
                    support::integer(&materialized, "timeoutMilliseconds"),
                );
                let log_name: &str = support::field(&materialized, "log");
                support::object_of(vec![
                    (
                        "outcome",
                        support::normalize(&support::string_outcome(&result), case_dir),
                    ),
                    ("calls", support::read_calls(case_dir)),
                    (
                        "logFile",
                        support::file_record(case_dir, format!("logs/{log_name}").as_str()),
                    ),
                ])
            }
            "sharedFolder" => {
                let scratch: tempfile::TempDir = support::fresh_case("cli-shared");
                let case_dir: &Path = scratch.path();
                let materialized: Value = support::materialize(input, case_dir);
                let answers: Value =
                    support::materialized_answers(&materialized["answers"], case_dir);
                support::write_stand_in(case_dir, "mvm", &answers);
                let backend = guest_backend_of(
                    kind_of(support::field(&materialized, "backendKind"))
                        .expect("known backend kind"),
                );
                let chosen: GuestChosen = GuestChosen {
                    name: support::field(&materialized["chosen"], "name").to_owned(),
                    log_dir: case_dir.join("logs").to_string_lossy().into_owned(),
                };
                let runner: SupervisorProgramRunner =
                    SupervisorProgramRunner::with_environment(support::environment_for(case_dir));
                let mut active_runner = runner;
                let mut prepared: PreparedGuests = PreparedGuests::new();
                let outcome: Result<(), GuestScriptRefusal> = ensure_guest_shared_folder(
                    &mut active_runner,
                    &mut prepared,
                    &backend,
                    &chosen,
                );
                support::object_of(vec![
                    (
                        "outcome",
                        support::normalize(&support::void_outcome(&outcome), case_dir),
                    ),
                    ("calls", support::read_calls(case_dir)),
                    (
                        "sharedFolderLog",
                        support::file_record(case_dir, "logs/guest-shared-folder.log"),
                    ),
                ])
            }
            "completion" => run_completion_case(test_case),
            other => panic!("{name}: unknown operation {other}"),
        };
        assert_eq!(actual, *expected, "{name} record");
    }
}

/// The shared words helper runs one script with the words given and reads its log.
#[test]
fn run_guest_script_with_words_uses_the_words_and_reads_the_log() {
    let scratch: tempfile::TempDir = support::fresh_case("shared-script");
    let case_dir: &Path = scratch.path();
    let answers: Value = support::materialize(
        &serde_json::from_str::<Value>("[{\"status\":0,\"stdout\":\"GUEST OUTPUT\\n\"}]")
            .expect("script answer is JSON"),
        case_dir,
    );
    support::write_stand_in(case_dir, "mvm", &answers);
    let backend = guest_backend_of(kind_of("libvirt").expect("known backend kind"));
    let words = execution_backend_words_of(&backend);
    let chosen: GuestChosen = GuestChosen {
        name: String::from("guest-a"),
        log_dir: case_dir.join("logs").to_string_lossy().into_owned(),
    };
    let runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(support::environment_for(case_dir));
    let mut active_runner = runner;
    let result: Result<String, GuestScriptRefusal> = run_guest_script_with_words(
        &mut active_runner,
        &words,
        &chosen,
        "zpool list",
        "guest-pool.log",
        1_800_000,
    );
    assert_eq!(result.expect("script log is read"), "GUEST OUTPUT\n");
    let calls: Value = support::read_calls(case_dir);
    let call_words = calls[0]["args"]
        .as_array()
        .expect("call arguments are a list");
    assert!(
        call_words
            .iter()
            .any(|word| return word.as_str() == Some("exec")),
        "the script runs through mvm exec"
    );
}
