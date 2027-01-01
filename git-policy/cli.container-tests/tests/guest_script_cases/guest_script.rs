//! Compare one guest script command against the captured cases.

use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_script_text::guest_command_line;
use git_policy_cli_container_tests::guest_script_single_command::guest_exit_status;
use git_policy_cli_container_tests::guest_script_single_command::guest_step_argument_words;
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
fn guest_script_cases_match_argument_words_outcomes_and_logs() {
    let fixture: Value = crate::support::load_fixture("guest-script.json");
    for test_case in crate::support::cases(&fixture) {
        let name: &str = crate::support::field(test_case, "name");
        let scratch: tempfile::TempDir = make_case_dir();
        let case_dir: &Path = scratch.path();
        let input: Value = crate::support::materialize(&test_case["input"], case_dir);
        let expected: &Value = &test_case["expected"];
        let backend: GuestScriptBackendWords =
            crate::support::backend_from_value(&input["backend"]);
        let chosen: GuestChosen = crate::support::chosen_from_value(&input["chosen"]);
        let script: String = crate::support::field(&input, "script").to_owned();
        let log: String = crate::support::field(&input, "log").to_owned();
        let timeout: i64 = crate::support::integer(&input, "timeoutMilliseconds");
        let answers: &Vec<Value> = input["answers"].as_array().expect("answers list");
        let answer: &Value = &answers[0];
        let status: i32 = crate::support::integer(answer, "status") as i32;
        let command_line: String =
            guest_command_line(chosen.name.as_str(), timeout, script.as_str(), &backend);
        let arguments: Vec<String> =
            guest_step_argument_words(&backend, chosen.name.as_str(), command_line.as_str());
        assert_eq!(
            crate::support::normalize(&crate::support::calls_value(&[arguments]), case_dir),
            expected["calls"],
            "{name} calls"
        );
        let log_path: String = join_posix(&[chosen.log_dir.clone(), log.clone()]);
        let mut options = fs::OpenOptions::new();
        options.write(true).create(true).truncate(true).mode(0o600);
        use std::io::Write;
        let mut file = options.open(&log_path).expect("guest log is opened");
        if let Some(text) = answer["stdout"].as_str() {
            file.write_all(text.as_bytes()).expect("stdout written");
        }
        if let Some(text) = answer["stderr"].as_str() {
            file.write_all(text.as_bytes()).expect("stderr written");
        }
        drop(file);
        fs::set_permissions(&log_path, fs::Permissions::from_mode(0o600)).expect("log mode is set");
        let outcome: Result<String, GuestScriptRefusal> =
            match guest_exit_status(status, log.as_str()) {
                Ok(()) => Ok(fs::read_to_string(&log_path).expect("guest log is readable")),
                Err(refusal) => Err(refusal),
            };
        assert_eq!(
            crate::support::normalize(&outcome_value(outcome), case_dir),
            expected["outcome"],
            "{name} outcome"
        );
        assert_eq!(
            crate::support::file_record(case_dir, format!("logs/{log}").as_str()),
            expected["logFile"],
            "{name} log file"
        );
    }
}
