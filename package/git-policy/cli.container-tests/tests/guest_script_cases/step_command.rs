//! Compare the guest step command helpers against the captured cases.

use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_step_ending::FailedStepRecord;
use git_policy_cli_container_tests::guest_script_step_ending::GuestStepCommandRequest;
use git_policy_cli_container_tests::guest_script_step_ending::failed_step_refusal;
use git_policy_cli_container_tests::guest_script_step_ending::keep_the_failed_steps_output;
use git_policy_cli_container_tests::guest_script_step_ending::run_required_step_command;
use git_policy_cli_container_tests::guest_script_step_ending::step_text_of;
use serde_json::Map;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;

fn make_case_dir() -> tempfile::TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("target directory exists");
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    fs::create_dir_all(scratch.path().join("logs")).expect("logs directory is created");
    return scratch;
}

fn outcome_value(result: Result<String, GuestScriptRefusal>) -> Value {
    let mut record: Map<String, Value> = Map::new();
    match result {
        Ok(value) => {
            record.insert(String::from("ok"), Value::Bool(true));
            record.insert(String::from("value"), Value::String(value));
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
            record.insert(String::from("ok"), Value::Bool(false));
            record.insert(String::from("error"), Value::Object(error));
        }
    }
    return Value::Object(record);
}

#[test]
fn step_text_cases_match() {
    let fixture: Value = crate::support::load_fixture("step-command.json");
    for test_case in crate::support::cases(&fixture) {
        if crate::support::field(test_case, "operation") != "stepTextOf" {
            continue;
        }
        let input: &Value = &test_case["input"];
        let words: Vec<String> = crate::support::string_list(&input["argumentWords"]);
        assert_eq!(
            step_text_of(crate::support::field(input, "program"), &words),
            test_case["expected"].as_str().expect("expected text"),
            "{}",
            crate::support::field(test_case, "name")
        );
    }
}

#[test]
fn failed_step_refusal_cases_match() {
    let fixture: Value = crate::support::load_fixture("step-command.json");
    for test_case in crate::support::cases(&fixture) {
        if crate::support::field(test_case, "operation") != "failedStepRefusal" {
            continue;
        }
        let input: &Value = &test_case["input"];
        let failed: FailedStepRecord = FailedStepRecord {
            kept: crate::support::field(&input["failed"], "kept").to_owned(),
            tail: crate::support::string_list(&input["failed"]["tail"]),
        };
        assert_eq!(
            failed_step_refusal(
                crate::support::field(input, "step"),
                crate::support::integer(input, "status") as i32,
                crate::support::field(input, "log"),
                &failed,
            ),
            test_case["expected"].as_str().expect("expected text"),
            "{}",
            crate::support::field(test_case, "name")
        );
    }
}

#[test]
fn keep_failed_steps_output_cases_match_contents_modes_and_tails() {
    let fixture: Value = crate::support::load_fixture("step-command.json");
    for test_case in crate::support::cases(&fixture) {
        if crate::support::field(test_case, "operation") != "keepTheFailedStepsOutput" {
            continue;
        }
        let name: &str = crate::support::field(test_case, "name");
        let scratch: tempfile::TempDir = make_case_dir();
        let case_dir: &Path = scratch.path();
        let input: Value = crate::support::materialize(&test_case["input"], case_dir);
        let log_directory: String = crate::support::field(&input, "logDirectory").to_owned();
        let log: String = crate::support::field(&input, "log").to_owned();
        let log_path: String = join_posix(&[log_directory.clone(), log.clone()]);
        let parent: PathBuf = Path::new(&log_path)
            .parent()
            .expect("log has a parent")
            .to_path_buf();
        fs::create_dir_all(&parent).expect("log parent is created");
        let mut options = fs::OpenOptions::new();
        options.write(true).create(true).truncate(true).mode(0o600);
        use std::io::Write;
        let mut file = options.open(&log_path).expect("step log is opened");
        file.write_all(crate::support::field(&input, "written").as_bytes())
            .expect("step log is written");
        let result: Result<FailedStepRecord, std::io::Error> =
            keep_the_failed_steps_output(&log_directory, &log);
        let expected: &Value = &test_case["expected"];
        match result {
            Ok(record) => {
                crate::support::assert_ok(&expected["outcome"]);
                let mut actual: Map<String, Value> = Map::new();
                actual.insert(String::from("kept"), Value::String(record.kept.clone()));
                actual.insert(
                    String::from("tail"),
                    crate::support::calls_value(&[record.tail])[0].clone(),
                );
                assert_eq!(
                    crate::support::normalize(&Value::Object(actual), case_dir),
                    expected["outcome"]["value"],
                    "{name} record"
                );
            }
            Err(error) => panic!("{name} refused: {error}"),
        }
        let mut actual_kept: Value = crate::support::file_record(
            case_dir,
            format!("logs/{}.failed", crate::support::field(&input, "log")).as_str(),
        );
        if let Some(record) = actual_kept.as_object_mut() {
            record.remove("path");
        }
        assert_eq!(actual_kept, expected["kept"], "{name} kept file");
    }
}

#[test]
fn run_required_step_command_cases_match_refusals_and_kept_logs() {
    let fixture: Value = crate::support::load_fixture("step-command.json");
    for test_case in crate::support::cases(&fixture) {
        if crate::support::field(test_case, "operation") != "runRequiredStepCommand" {
            continue;
        }
        let name: &str = crate::support::field(test_case, "name");
        let scratch: tempfile::TempDir = make_case_dir();
        let case_dir: &Path = scratch.path();
        let input: Value = crate::support::materialize(&test_case["input"], case_dir);
        let log_directory: String = crate::support::field(&input, "logDirectory").to_owned();
        let program: String = crate::support::field(&input, "program").to_owned();
        let log: String = crate::support::field(&input, "log").to_owned();
        let words: Vec<String> = crate::support::string_list(&input["argumentWords"]);
        let timeout: i64 = crate::support::integer(&input, "timeoutMilliseconds");
        let answers: &Vec<Value> = input["answers"].as_array().expect("answers list");
        let expected: &Value = &test_case["expected"];
        let expected_frames: &Vec<Value> = expected["frames"].as_array().expect("frames list");
        let log_path: String = join_posix(&[log_directory.clone(), log.clone()]);
        let mut recorded_calls: Vec<Vec<String>> = Vec::new();
        for (index, answer) in answers.iter().enumerate() {
            let mut write_options = fs::OpenOptions::new();
            write_options
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600);
            let mut file = write_options.open(&log_path).expect("log file is opened");
            let mut content: String = String::new();
            if let Some(text) = answer["stdout"].as_str() {
                content.push_str(text);
            }
            if let Some(text) = answer["stderr"].as_str() {
                content.push_str(text);
            }
            use std::io::Write;
            file.write_all(content.as_bytes()).expect("log is written");
            fs::set_permissions(&log_path, fs::Permissions::from_mode(0o600))
                .expect("log mode is set");
            let status: i32 = crate::support::integer(answer, "status") as i32;
            let outcome: Result<(), GuestScriptRefusal> = run_required_step_command(
                log_directory.as_str(),
                program.as_str(),
                &words,
                log.as_str(),
                timeout,
                |request: &GuestStepCommandRequest| {
                    recorded_calls.push(request.argument_words.clone());
                    return Ok(status);
                },
            );
            let mut outcome_map: Map<String, Value> = Map::new();
            match outcome {
                Ok(()) => {
                    outcome_map.insert(String::from("ok"), Value::Bool(true));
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
                    outcome_map.insert(String::from("ok"), Value::Bool(false));
                    outcome_map.insert(String::from("error"), Value::Object(error));
                }
            }
            let mut frame: Map<String, Value> = Map::new();
            frame.insert(String::from("outcome"), Value::Object(outcome_map));
            frame.insert(
                String::from("logFile"),
                crate::support::file_record(case_dir, format!("logs/{log}").as_str()),
            );
            frame.insert(
                String::from("failedFile"),
                crate::support::file_record(case_dir, format!("logs/{log}.failed").as_str()),
            );
            assert_eq!(
                crate::support::normalize(&Value::Object(frame), case_dir),
                expected_frames[index],
                "{name} frame {index}"
            );
        }
        assert_eq!(
            crate::support::normalize(&crate::support::calls_value(&recorded_calls), case_dir),
            expected["calls"],
            "{name} calls"
        );
    }
}

#[test]
fn outcome_value_error_shape_is_checked() {
    let refusal: GuestScriptRefusal = GuestScriptRefusal::guest_driver(String::from("x"));
    assert_eq!(
        outcome_value(Err(refusal))["error"]["message"].as_str(),
        Some("x")
    );
}
