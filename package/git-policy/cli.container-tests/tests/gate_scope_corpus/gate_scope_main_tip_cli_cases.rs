//! Captured main tip CLI cases for the gate scope port.

use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use crate::gate_scope_fixture_support::{
    NormalizeContext,
    ThrowawayCheckout,
    case_name,
    create_throwaway_checkout,
    entries_if_exists,
    fixture_cases,
    fixture_environment,
    git_run,
    install_stand_in,
    normalize_value,
    prepare_base,
    read_fixture,
    read_if_exists,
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

fn main_tip_environment(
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
    for (name, value) in string_map(&definition["extraEnvironment"]) {
        environment.insert(name, replace_root(value.as_str(), root));
    }
    return environment;
}

#[test]
fn main_tip_cli_fixture_cases_match() {
    let fixture: Value = read_fixture("main-tip.json");
    let binary: &str = env!("CARGO_BIN_EXE_gate_scope_main_tip");
    for case in fixture_cases(&fixture) {
        let name: &str = case_name(case);
        let definition: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let scratch = scratch_dir("main-tip-cli");
        prepare_base(scratch.path());
        let scenario: &str = definition["scenario"].as_str().expect("scenario");
        let checkout: Option<ThrowawayCheckout> = if scenario == "no-repository" {
            None
        } else {
            let created = create_throwaway_checkout(scratch.path());
            if scenario == "dirty" {
                fs::write(
                    created.worktree_path.join("uncommitted.txt"),
                    "not to be thrown away\n",
                )
                .expect("dirty file is written");
            }
            Some(created)
        };
        let stand_in_directory: PathBuf = scratch.path().join("stand-in");
        let _installed: PathBuf =
            install_stand_in(stand_in_directory.as_path(), "systemd-run");
        let environment: BTreeMap<String, String> =
            main_tip_environment(scratch.path(), stand_in_directory.as_path(), definition);
        let arguments: Vec<String> = string_list(&definition["args"])
            .iter()
            .map(|argument| return replace_root(argument.as_str(), scratch.path()))
            .collect();
        let output = run_program(binary, arguments.as_slice(), &environment, scratch.path());
        let starts = read_json_lines(stand_in_directory.join("systemd-run.jsonl").as_path());
        let log_directory: PathBuf = scratch.path().join("logs");
        let entries: Vec<String> = entries_if_exists(log_directory.as_path());
        let mut started_records: Vec<Value> = Vec::new();
        for entry in &entries {
            if !entry.ends_with("-ts-checks") {
                continue;
            }
            let started_path: PathBuf = log_directory.join(entry).join("started.json");
            if let Some(started_text) = read_if_exists(started_path.as_path()) {
                started_records.push(object(vec![
                    ("entry", text(entry.as_str())),
                    ("startedRecordText", text(started_text.as_str())),
                ]));
            }
        }
        let worktree_head: Value = match &checkout {
            Some(found) => {
                let rev_arguments: Vec<String> = vec![
                    String::from("rev-parse"),
                    String::from("--short=10"),
                    String::from("HEAD"),
                ];
                let head: String = git_run(
                    scratch.path(),
                    found.worktree_path.as_path(),
                    rev_arguments.as_slice(),
                );
                text(head.trim())
            }
            None => Value::Null,
        };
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
            ("worktreeHead", worktree_head),
            ("logDirectoryExists", Value::Bool(log_directory.exists())),
            ("logDirectoryEntries", text_list(entries.as_slice())),
            ("startedRecords", Value::Array(started_records)),
        ]);
        let mut context = NormalizeContext::root(scratch.path());
        if let Some(found) = &checkout {
            context.main_sha = Some(found.main_sha.clone());
            context.gate_sha = Some(found.gate_sha.clone());
        }
        assert_eq!(expected, &normalize_value(&actual, &context), "{name}");
    }
}
