//! Compare the guest shared-folder step against the captured cases.

use git_policy_cli_container_tests::guest_script_backend_words::GuestHostnameRule;
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_container_tests::guest_script_shared_folder::SHARED_FOLDER_LOG;
use git_policy_cli_container_tests::guest_script_shared_folder::ensure_the_guest_shared_folder;
use git_policy_cli_container_tests::guest_script_shared_folder::shared_folder_answer;
use git_policy_cli_container_tests::guest_script_shared_folder::shared_folder_command_argument_words;
use serde_json::Map;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;

fn words(items: &[&str]) -> Vec<String> {
    return items
        .iter()
        .map(|item| return String::from(*item))
        .collect();
}

fn install_command() -> Vec<String> {
    return words(&[
        "install",
        "--directory",
        "--owner",
        "ubuntu",
        "--group",
        "ubuntu",
        "--mode",
        "0755",
        "/mnt/shared",
    ]);
}

fn backend_for_kind(kind: &str) -> GuestScriptBackendWords {
    if kind == "libvirt" {
        return GuestScriptBackendWords {
            mvm_argument_words: words(&["--backend", "libvirt"]),
            root_words: Vec::new(),
            action_words: None,
            guest_shared_folder: String::from("/mnt/shared"),
            push_destination_prefix: String::from("/shared/"),
            makes_the_shared_folder: None,
            hostname_rule: GuestHostnameRule::TheNameItself,
        };
    }
    return GuestScriptBackendWords {
        mvm_argument_words: words(&["--backend", kind]),
        root_words: words(&["sudo", "--non-interactive", "--"]),
        action_words: None,
        guest_shared_folder: String::from("/mnt/shared"),
        push_destination_prefix: String::from("/mnt/shared/"),
        makes_the_shared_folder: Some(install_command()),
        hostname_rule: GuestHostnameRule::PrefixedWithMvm,
    };
}

fn chosen_value(chosen: &GuestChosen) -> Value {
    let mut record: Map<String, Value> = Map::new();
    record.insert(String::from("name"), Value::String(chosen.name.clone()));
    record.insert(
        String::from("logDir"),
        Value::String(chosen.log_dir.clone()),
    );
    return Value::Object(record);
}

fn run_call_value(
    chosen: &GuestChosen,
    argument_words: &[String],
) -> Value {
    let mut record: Map<String, Value> = Map::new();
    record.insert(String::from("chosen"), chosen_value(chosen));
    record.insert(
        String::from("argumentWords"),
        crate::support::calls_value(&[argument_words.to_vec()])[0].clone(),
    );
    return Value::Object(record);
}

fn make_case_dir(name: &str) -> tempfile::TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("target directory exists");
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    let _ = name;
    let logs: PathBuf = scratch.path().join("logs");
    fs::create_dir_all(&logs).expect("logs directory is created");
    return scratch;
}

#[test]
fn injected_shared_folder_cases_match_arguments_outcomes_and_prepared_state() {
    let fixture: Value = crate::support::load_fixture("shared-folder.json");
    for test_case in crate::support::cases(&fixture) {
        if crate::support::field(test_case, "operation") != "ensureWithInjected" {
            continue;
        }
        let name: &str = crate::support::field(test_case, "name");
        let scratch: tempfile::TempDir = make_case_dir(name);
        let case_dir: &Path = scratch.path();
        let input: Value = crate::support::materialize(&test_case["input"], case_dir);
        let script: &Vec<Value> = input["script"].as_array().expect("script list");
        let expected: &Value = &test_case["expected"];
        let expected_outcomes: &Vec<Value> =
            expected["outcomes"].as_array().expect("outcomes list");
        let mut prepared: PreparedGuests = PreparedGuests::new();
        let mut run_records: Vec<Value> = Vec::new();
        let mut said_records: Vec<Value> = Vec::new();
        for (index, step) in script.iter().enumerate() {
            if step["reset"].as_bool() == Some(true) {
                prepared.forget_prepared_guests();
            }
            let chosen: GuestChosen = crate::support::chosen_from_value(&step["chosen"]);
            let backend: GuestScriptBackendWords =
                backend_for_kind(crate::support::field(step, "backendKind"));
            let status: i32 = crate::support::integer(step, "status") as i32;
            let said_text: String = step["said"].as_str().unwrap_or("").to_owned();
            let use_default_said: bool = step["useDefaultSaid"].as_bool() == Some(true);
            let outcome: Result<(), GuestScriptRefusal> = ensure_the_guest_shared_folder(
                &mut prepared,
                &backend,
                chosen.name.as_str(),
                |command: &[String]| {
                    run_records.push(run_call_value(&chosen, command));
                    return status;
                },
                || {
                    if use_default_said {
                        return shared_folder_answer(&chosen);
                    }
                    let mut said_record: Map<String, Value> = Map::new();
                    said_record.insert(String::from("chosen"), chosen_value(&chosen));
                    said_records.push(Value::Object(said_record));
                    return said_text.clone();
                },
            );
            crate::support::assert_void_result_normalized(
                outcome,
                &expected_outcomes[index],
                case_dir,
            );
        }
        assert_eq!(
            crate::support::normalize(&Value::Array(run_records), case_dir),
            expected["runCalls"],
            "{name} run calls"
        );
        assert_eq!(
            crate::support::normalize(&Value::Array(said_records), case_dir),
            expected["saidCalls"],
            "{name} said calls"
        );
    }
}

#[test]
fn default_run_shared_folder_cases_match_arguments_outcomes_and_log_reads() {
    let fixture: Value = crate::support::load_fixture("shared-folder.json");
    for test_case in crate::support::cases(&fixture) {
        if crate::support::field(test_case, "operation") != "ensureWithDefaultRun" {
            continue;
        }
        let name: &str = crate::support::field(test_case, "name");
        let scratch: tempfile::TempDir = make_case_dir(name);
        let case_dir: &Path = scratch.path();
        let input: Value = crate::support::materialize(&test_case["input"], case_dir);
        let script: &Vec<Value> = input["script"].as_array().expect("script list");
        let expected: &Value = &test_case["expected"];
        let expected_outcomes: &Vec<Value> =
            expected["outcomes"].as_array().expect("outcomes list");
        let mut prepared: PreparedGuests = PreparedGuests::new();
        let mut calls: Vec<Vec<String>> = Vec::new();
        for (index, step) in script.iter().enumerate() {
            if step["reset"].as_bool() == Some(true) {
                prepared.forget_prepared_guests();
            }
            let chosen: GuestChosen = crate::support::chosen_from_value(&step["chosen"]);
            let backend: GuestScriptBackendWords =
                backend_for_kind(crate::support::field(step, "backendKind"));
            let log_path: PathBuf = case_dir.join("logs").join(SHARED_FOLDER_LOG);
            if step["makeLogDirectory"].as_bool() == Some(true) {
                fs::create_dir_all(&log_path).expect("log directory is created");
            }
            if let Some(text) = step["writeLogText"].as_str() {
                fs::write(&log_path, text).expect("log file is written");
                fs::set_permissions(&log_path, fs::Permissions::from_mode(0o600))
                    .expect("log mode is set");
            }
            let injected_run: bool = step["withInjectedRun"].as_bool() == Some(true);
            let status: i32;
            if injected_run {
                status = crate::support::integer(step, "status") as i32;
            } else {
                let answer: &Value = &step["answers"][0];
                status = crate::support::integer(answer, "status") as i32;
                let mut content: String = String::new();
                if let Some(text) = answer["stdout"].as_str() {
                    content.push_str(text);
                }
                if let Some(text) = answer["stderr"].as_str() {
                    content.push_str(text);
                }
                fs::write(&log_path, content).expect("log file is written");
                fs::set_permissions(&log_path, fs::Permissions::from_mode(0o600))
                    .expect("log mode is set");
            }
            let outcome: Result<(), GuestScriptRefusal> = ensure_the_guest_shared_folder(
                &mut prepared,
                &backend,
                chosen.name.as_str(),
                |command: &[String]| {
                    if !injected_run {
                        calls.push(shared_folder_command_argument_words(
                            &backend,
                            chosen.name.as_str(),
                            command,
                        ));
                    }
                    return status;
                },
                || return shared_folder_answer(&chosen),
            );
            crate::support::assert_void_result_normalized(
                outcome,
                &expected_outcomes[index],
                case_dir,
            );
        }
        assert_eq!(
            crate::support::normalize(&crate::support::calls_value(&calls), case_dir),
            expected["calls"],
            "{name} calls"
        );
        assert_eq!(
            crate::support::file_record(case_dir, "logs/guest-shared-folder.log"),
            expected["sharedLog"],
            "{name} shared log"
        );
    }
}
