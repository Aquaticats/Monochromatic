//! Replay of the PID-namespace control and program scratch reference cases.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_program::{
    GATE_SCRATCH_ROOT,
    scratch_folder_of,
};
use git_policy_cli_container_tests::remote_verdict_script_constants::RENTED_MACHINE_ROOT;
use git_policy_cli_container_tests::remote_verdict_program_operations::RemoteGateProgramOperations;
use git_policy_cli_container_tests::remote_verdict_stages::{
    StageAnswer,
    StageEnd,
};
use serde_json::Value;

use crate::fixture_support::{
    normalized_calls,
    object_value,
    scratch_dir,
};
use crate::layers_support::build_layers;
use crate::runner_support::{
    environment_pairs,
    link_stand_in,
    write_scenario,
};

/// Replay one PID-namespace control step case.
fn replay_pid_controls(
    input: &Value,
    expected: &Value,
) {
    let scratch = scratch_dir("pid-controls");
    let case_root: &Path = scratch.path();
    let bin_dir: PathBuf = case_root.join("bin");
    link_stand_in(bin_dir.as_path(), "env");
    let scenario: Value = object_value(vec![("env", input["responses"].clone())]);
    write_scenario(&case_root.join("scenario.json"), &scenario);
    fs::write(case_root.join("calls.jsonl"), "").expect("call log starts empty");
    let crate_dir: PathBuf = case_root.join(
        input["crateRelative"].as_str().expect("crateRelative"),
    );
    fs::create_dir_all(crate_dir.as_path()).expect("crate folder is made");
    let pairs = environment_pairs(case_root, bin_dir.as_path(), true);
    let fixture = build_layers(
        bin_dir.as_path(),
        case_root,
        crate_dir.as_path(),
        pairs.as_slice(),
        None,
        true,
    );
    let answer: StageAnswer = (fixture.operations.pid_namespace_controls_job())();
    let StageEnd::Status(status) = answer.end else {
        panic!("the controls ended with no status: {:?}", answer.end);
    };
    let lines: Vec<String> = String::from_utf8_lossy(answer.stdout.as_slice())
        .lines()
        .map(String::from)
        .collect();
    let line_values: Vec<Value> = lines
        .iter()
        .map(|line| return Value::String(line.clone()))
        .collect();
    let actual_result: Value = object_value(vec![
        ("kind", Value::String(String::from("ok"))),
        (
            "value",
            object_value(vec![
                ("status", Value::from(status)),
                ("lines", Value::Array(line_values)),
            ]),
        ),
    ]);
    let roots = vec![(case_root.to_path_buf(), "<root>")];
    assert_eq!(actual_result, expected["result"]);
    let joined: String = lines.join("\n");
    let printed: String = if joined.is_empty() {
        String::new()
    } else {
        format!("{joined}\n")
    };
    assert_eq!(Value::String(printed), expected["stdout"]);
    let calls: Value =
        normalized_calls(&case_root.join("calls.jsonl"), roots.as_slice(), false);
    assert_eq!(calls, expected["calls"]);
}

/// Check the gate program's source files name no quoted account log folder.
fn source_guard_found_quotes() -> Vec<String> {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let files: [PathBuf; 4] = [
        base.join("remote_verdict_production_program.rs"),
        base.join("remote_verification_program_command.rs"),
        base.join("remote_verification_program_layers.rs"),
        base.join("bin/run_remote_verification_program.rs"),
    ];
    let mut found: Vec<String> = Vec::new();
    for quote in ["'", "\"", "`"] {
        let needle: String = format!("{quote}node_modules");
        let mut any: bool = false;
        for file in &files {
            let source: String = fs::read_to_string(file).expect("program source is readable");
            if source.contains(needle.as_str()) {
                any = true;
            }
        }
        if any {
            found.push(quote.to_string());
        }
    }
    return found;
}

/// Replay one program scratch case.
fn replay_program_scratch(
    input: &Value,
    expected: &Value,
) {
    let scratch = scratch_dir("program-scratch");
    let case_root: &Path = scratch.path();
    fs::write(case_root.join("calls.jsonl"), "").expect("call log starts empty");
    let base: PathBuf = case_root.join("gate-scratch");
    let actual_result: Value = if input["refusedBaseFile"].as_bool() == Some(true) {
        fs::write(base.as_path(), "not a folder\n").expect("blocking file is written");
        let refused: RemoteVerdictError =
            scratch_folder_of(Some(base.as_path())).expect_err("file base refuses");
        object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            (
                "value",
                object_value(vec![
                    ("refused", Value::Bool(true)),
                    ("errorName", Value::String(String::from(refused.name()))),
                ]),
            ),
        ])
    } else {
        let first: PathBuf = scratch_folder_of(Some(base.as_path())).expect("first folder");
        let second: PathBuf = scratch_folder_of(Some(base.as_path())).expect("second folder");
        let mut dirs: Vec<Value> = Vec::new();
        for path in [&first, &second] {
            let name: String = path
                .file_name()
                .expect("folder name")
                .to_string_lossy()
                .into_owned();
            dirs.push(object_value(vec![
                ("parent", Value::Bool(path.parent() == Some(base.as_path()))),
                ("startsWithRun", Value::Bool(name.starts_with("run-"))),
                ("directory", Value::Bool(path.is_dir())),
            ]));
        }
        let quotes: Vec<Value> = source_guard_found_quotes()
            .into_iter()
            .map(|quote| return Value::String(quote))
            .collect();
        object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            (
                "value",
                object_value(vec![
                    (
                        "scratchRoot",
                        Value::String(String::from(GATE_SCRATCH_ROOT)),
                    ),
                    (
                        "machineRoot",
                        Value::String(String::from(RENTED_MACHINE_ROOT)),
                    ),
                    ("foundQuotes", Value::Array(quotes)),
                    ("foldersDiffer", Value::Bool(first != second)),
                    ("dirs", Value::Array(dirs)),
                ]),
            ),
        ])
    };
    assert_eq!(actual_result, expected["result"]);
    let roots = vec![(case_root.to_path_buf(), "<root>")];
    let calls: Value =
        normalized_calls(&case_root.join("calls.jsonl"), roots.as_slice(), false);
    assert_eq!(calls, Value::Array(Vec::new()));
    assert_eq!(expected["calls"], Value::Array(Vec::new()));
}

/// Replay one control or program scratch case,
/// answering whether it was handled.
pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
) -> bool {
    match operation {
        "pidNamespaceControls" => {
            replay_pid_controls(input, expected);
            return true;
        }
        "programScratch" => {
            replay_program_scratch(input, expected);
            return true;
        }
        _ => return false,
    }
}
