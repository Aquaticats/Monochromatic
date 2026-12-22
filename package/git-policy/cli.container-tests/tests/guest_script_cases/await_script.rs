//! Compare detached script waiting against the captured cases.

use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_detached_await::await_detached_guest_script;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_time_bounds::POLL_INTERVAL_MS;
use serde_json::Map;
use serde_json::Value;
use std::cell::Cell;
use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

fn make_case_dir() -> tempfile::TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("target directory exists");
    return tempfile::tempdir_in(&parent).expect("scratch directory is created");
}

fn call_entry(
    chosen: &GuestChosen,
    file: &str,
    pull_log: Option<&str>,
) -> Value {
    let mut chosen_record: Map<String, Value> = Map::new();
    chosen_record.insert(String::from("name"), Value::String(chosen.name.clone()));
    chosen_record.insert(
        String::from("logDir"),
        Value::String(chosen.log_dir.clone()),
    );
    let mut record: Map<String, Value> = Map::new();
    record.insert(String::from("chosen"), Value::Object(chosen_record));
    record.insert(String::from("file"), Value::String(file.to_owned()));
    if let Some(log) = pull_log {
        record.insert(String::from("log"), Value::String(log.to_owned()));
    }
    return Value::Object(record);
}

fn take_answer<'a>(
    answers: &'a [Value],
    index: &Cell<usize>,
) -> &'a Value {
    let at: usize = index.get();
    let answer: &Value = answers.get(at).expect("scripted answer exists");
    index.set(at + 1);
    return answer;
}

#[test]
fn await_cases_match_calls_outcomes_and_wait_spacing() {
    let fixture: Value = crate::support::load_fixture("detached-await.json");
    for test_case in crate::support::cases(&fixture) {
        let name: &str = crate::support::field(test_case, "name");
        let scratch: tempfile::TempDir = make_case_dir();
        let case_dir: &Path = scratch.path();
        let input: Value = crate::support::materialize(&test_case["input"], case_dir);
        let expected: &Value = &test_case["expected"];
        let chosen: GuestChosen = crate::support::chosen_from_value(&input["chosen"]);
        let log: String = crate::support::field(&input, "log").to_owned();
        let timeout: i64 = crate::support::integer(&input, "finishTimeoutMilliseconds");
        let last_line_answers: &Vec<Value> = input["lastLineAnswers"]
            .as_array()
            .expect("last-line answers list");
        let pull_answers: &Vec<Value> = input["pullAnswers"].as_array().expect("pull answers list");
        let last_line_calls: RefCell<Vec<Value>> = RefCell::new(Vec::new());
        let pull_calls: RefCell<Vec<Value>> = RefCell::new(Vec::new());
        let last_line_index: Cell<usize> = Cell::new(0);
        let pull_index: Cell<usize> = Cell::new(0);
        let now_calls: Cell<i64> = Cell::new(0);
        let waits: RefCell<Vec<i64>> = RefCell::new(Vec::new());
        let outcome: Result<String, GuestScriptRefusal> = await_detached_guest_script(
            &chosen,
            log.as_str(),
            timeout,
            |call_chosen: &GuestChosen, file: &str| {
                last_line_calls
                    .borrow_mut()
                    .push(call_entry(call_chosen, file, None));
                let answer: &Value = take_answer(last_line_answers, &last_line_index);
                if let Some(error) = answer["error"].as_str() {
                    return Err(GuestScriptRefusal::plain(error.to_owned()));
                }
                return Ok(answer["value"].as_str().unwrap_or("").to_owned());
            },
            |call_chosen: &GuestChosen, file: &str, pull_log: &str| {
                pull_calls
                    .borrow_mut()
                    .push(call_entry(call_chosen, file, Some(pull_log)));
                let answer: &Value = take_answer(pull_answers, &pull_index);
                if let Some(error) = answer["error"].as_str() {
                    return Err(GuestScriptRefusal::plain(error.to_owned()));
                }
                return Ok(answer["value"].as_str().unwrap_or("").to_owned());
            },
            || {
                let call: i64 = now_calls.get();
                now_calls.set(call + 1);
                if call <= 1 {
                    return 0;
                }
                return POLL_INTERVAL_MS;
            },
            |milliseconds: i64| {
                waits.borrow_mut().push(milliseconds);
            },
        );
        let mut outcome_record: Map<String, Value> = Map::new();
        match &outcome {
            Ok(value) => {
                outcome_record.insert(String::from("ok"), Value::Bool(true));
                outcome_record.insert(String::from("value"), Value::String(value.clone()));
            }
            Err(refusal) => {
                let mut error: Map<String, Value> = Map::new();
                error.insert(
                    String::from("name"),
                    Value::String(String::from(refusal.name())),
                );
                error.insert(
                    String::from("message"),
                    Value::String(String::from(refusal.message())),
                );
                outcome_record.insert(String::from("ok"), Value::Bool(false));
                outcome_record.insert(String::from("error"), Value::Object(error));
            }
        }
        assert_eq!(
            crate::support::normalize(&Value::Object(outcome_record), case_dir),
            expected["outcome"],
            "{name} outcome"
        );
        assert_eq!(
            crate::support::normalize(&Value::Array(last_line_calls.into_inner()), case_dir,),
            expected["lastLineCalls"],
            "{name} last-line calls"
        );
        assert_eq!(
            crate::support::normalize(&Value::Array(pull_calls.into_inner()), case_dir),
            expected["pullCalls"],
            "{name} pull calls"
        );
        let recorded_waits = waits.into_inner();
        let expected_wait_count: usize = expected["lastLineCalls"]
            .as_array()
            .expect("last-line calls list")
            .len()
            .saturating_sub(1);
        assert_eq!(recorded_waits.len(), expected_wait_count, "{name} waits");
        for milliseconds in recorded_waits {
            assert_eq!(milliseconds, POLL_INTERVAL_MS, "{name} wait spacing");
        }
    }
}
