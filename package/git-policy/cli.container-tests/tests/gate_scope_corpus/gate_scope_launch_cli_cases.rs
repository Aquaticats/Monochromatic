//! Captured launch CLI cases for the gate scope port.

use std::collections::BTreeMap;
use std::path::{
    Path,
    PathBuf,
};

use crate::gate_scope_fixture_support::{
    NormalizeContext,
    case_name,
    create_gate_repository,
    entries_if_exists,
    fixture_cases,
    fixture_environment,
    install_stand_in,
    normalize_value,
    prepare_base,
    read_fixture,
    read_json_lines,
    replace_root,
    run_program,
    scratch_dir,
    string_list,
    string_map,
};
use crate::gate_scope_json_support::{
    object,
    text,
    text_list,
};

use serde_json::Value;

fn build_environment(
    root: &Path,
    stand_in_directory: &Path,
    definition: &Value,
) -> BTreeMap<String, String> {
    let path_value: String = format!(
        "{}:/usr/bin:/bin",
        stand_in_directory.to_string_lossy()
    );
    let mut environment: BTreeMap<String, String> = fixture_environment(root, path_value.as_str());
    environment.insert(
        String::from("GATE_STAND_IN_DIR"),
        stand_in_directory.to_string_lossy().into_owned(),
    );
    if let Some(named) = definition["env"].as_object() {
        for (name, value) in named {
            environment.insert(
                name.clone(),
                replace_root(value.as_str().expect("environment value"), root),
            );
        }
    }
    let extra: BTreeMap<String, String> = string_map(&definition["extraEnvironment"]);
    for (name, value) in extra {
        environment.insert(name, replace_root(value.as_str(), root));
    }
    return environment;
}

#[test]
fn launch_cli_fixture_cases_match() {
    let fixture: Value = read_fixture("launch.json");
    let binary: &str = env!("CARGO_BIN_EXE_gate_scope_launch");
    for case in fixture_cases(&fixture) {
        let name: &str = case_name(case);
        let definition: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let scratch = scratch_dir("launch-cli");
        prepare_base(scratch.path());
        let no_repository: bool = definition["noRepository"].as_bool().unwrap_or(false);
        if !no_repository {
            let _repository = create_gate_repository(scratch.path());
        }
        let stand_in_directory: PathBuf = scratch.path().join("stand-in");
        let _installed: PathBuf =
            install_stand_in(stand_in_directory.as_path(), "systemd-run");
        let environment: BTreeMap<String, String> =
            build_environment(scratch.path(), stand_in_directory.as_path(), definition);
        let arguments: Vec<String> = string_list(&definition["args"])
            .iter()
            .map(|argument| return replace_root(argument.as_str(), scratch.path()))
            .collect();
        let output = run_program(binary, arguments.as_slice(), &environment, scratch.path());
        let log_directory_text: &str = definition
            .get("logDirectory")
            .and_then(Value::as_str)
            .unwrap_or("<root>/logs");
        let log_directory: PathBuf =
            PathBuf::from(replace_root(log_directory_text, scratch.path()));
        let starts = read_json_lines(stand_in_directory.join("systemd-run.jsonl").as_path());
        let actual = object(vec![
            (
                "status",
                Value::from(output.status.code().unwrap_or(-1)),
            ),
            ("signal", Value::Null),
            (
                "stdout",
                text(String::from_utf8_lossy(output.stdout.as_slice()).as_ref()),
            ),
            (
                "stderr",
                text(String::from_utf8_lossy(output.stderr.as_slice()).as_ref()),
            ),
            ("starts", Value::Array(starts)),
            ("logDirectoryExists", Value::Bool(log_directory.exists())),
            (
                "logDirectoryEntries",
                text_list(entries_if_exists(log_directory.as_path()).as_slice()),
            ),
        ]);
        if expected["status"].as_i64() == Some(0) {
            let stdout_text: &str = actual["stdout"].as_str().expect("stdout is text");
            let answer: &str = stdout_text
                .trim()
                .lines()
                .last()
                .expect("a successful launch prints its answer line");
            let (unit, log) = answer
                .split_once(".service=")
                .expect("the answer line is unit.service=log");
            assert_eq!(
                log,
                log_directory.join(format!("{unit}.log")).to_string_lossy(),
                "{name}: printed log is the unit's log in the log directory"
            );
            let recorded_starts: &Vec<Value> =
                actual["starts"].as_array().expect("starts is a list");
            assert_eq!(recorded_starts.len(), 1, "{name}: one unit was started");
            let words: Vec<&str> = recorded_starts[0]
                .as_array()
                .expect("a start records its argument list")
                .iter()
                .map(|word| return word.as_str().expect("argument is text"))
                .collect();
            assert!(
                words
                    .iter()
                    .any(|word| return *word == format!("--unit={unit}")),
                "{name}: --unit names the printed unit"
            );
            assert!(
                words
                    .iter()
                    .any(|word| return *word
                        == format!("--setenv=GIT_POLICY_NATIVE_IMAGE_TAG={unit}")),
                "{name}: the image tag names the printed unit"
            );
            assert!(
                words
                    .iter()
                    .any(|word| return *word
                        == format!("--property=StandardOutput=truncate:{log}")),
                "{name}: standard output truncates the printed log"
            );
        }
        let context = NormalizeContext::root(scratch.path());
        assert_eq!(expected, &normalize_value(&actual, &context), "{name}");
    }
}

#[test]
fn launch_cli_refuses_unknown_and_repeated_options_with_captured_wording() {
    let scratch = scratch_dir("launch-cli-refusal");
    prepare_base(scratch.path());
    let stand_in_directory: PathBuf = scratch.path().join("stand-in");
    let _installed: PathBuf = install_stand_in(stand_in_directory.as_path(), "systemd-run");
    let path_value: String = format!(
        "{}:/usr/bin:/bin",
        stand_in_directory.to_string_lossy()
    );
    let environment: BTreeMap<String, String> =
        fixture_environment(scratch.path(), path_value.as_str());
    let binary: &str = env!("CARGO_BIN_EXE_gate_scope_launch");
    let unknown: Vec<String> = vec![String::from("--nope")];
    let unknown_output =
        run_program(binary, unknown.as_slice(), &environment, scratch.path());
    assert_eq!(unknown_output.status.code(), Some(1));
    let unknown_error: String =
        String::from_utf8_lossy(unknown_output.stderr.as_slice()).into_owned();
    assert!(unknown_error.contains("Unknown option '--nope'"));
    assert!(unknown_error.contains("--repository, --log-directory, --unit-cpu-quota"));
    let repeated: Vec<String> = vec![
        String::from("--repository"),
        String::from("/a"),
        String::from("--repository"),
        String::from("/b"),
    ];
    let repeated_output =
        run_program(binary, repeated.as_slice(), &environment, scratch.path());
    assert_eq!(repeated_output.status.code(), Some(1));
    let repeated_error: String =
        String::from_utf8_lossy(repeated_output.stderr.as_slice()).into_owned();
    assert_eq!(
        repeated_error,
        "--repository is given twice, so which of the two values names the gate is unknown.\n"
    );
    let ambiguous: Vec<String> = vec![
        String::from("--repository"),
        String::from("--log-directory"),
        String::from("/l"),
    ];
    let ambiguous_output =
        run_program(binary, ambiguous.as_slice(), &environment, scratch.path());
    assert_eq!(ambiguous_output.status.code(), Some(1));
    let ambiguous_error: String =
        String::from_utf8_lossy(ambiguous_output.stderr.as_slice()).into_owned();
    assert!(ambiguous_error.contains("Option '--repository' argument is ambiguous."));
    assert!(ambiguous_error.contains("use '--repository=-XYZ'."));
}
