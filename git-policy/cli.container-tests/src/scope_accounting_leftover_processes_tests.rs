//! Sidecar tests for captured leftover process records,
//! labels,
//! readers and waits.

use super::*;
use crate::scope_accounting_file_error_codes::error_code_name;
use crate::scope_accounting_process_labels::process_label_of;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// The token in captured process lists standing for the inert child's process number.
const HELD_TOKEN: &str = "{{HELD_PID}}";
/// The stand-in number replacing the token inside Rust fixture trees.
const STAND_IN_PID: u64 = 4242;

/// Read the captured leftover-process fixture.
fn fixture_json() -> Value {
    let fixture_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/scope-accounting/leftover-processes.json");
    let bytes: Vec<u8> = std::fs::read(&fixture_path).expect("leftover fixture is readable");
    return serde_json::from_slice(&bytes).expect("leftover fixture is valid JSON");
}

/// The disposable scratch parent under the package build directory.
fn build_directory() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("package target directory is created");
    return parent;
}

/// Create a captured fake control-group tree,
/// replacing the held-process token with the stand-in number.
fn write_tree(
    cgroup_path: &Path,
    cgroup_kind: &str,
    entries: &Vec<Value>,
) {
    if cgroup_kind == "missing" {
        return;
    }
    if cgroup_kind == "file" {
        let parent = cgroup_path.parent().expect("cgroup path has a parent");
        fs::create_dir_all(parent).expect("cgroup parent is created");
        fs::write(cgroup_path, "not a cgroup directory\n").expect("cgroup file is written");
        return;
    }
    fs::create_dir_all(cgroup_path).expect("cgroup directory is created");
    for entry in entries {
        let relative_text: &str = entry["path"].as_str().expect("entry path is a string");
        let entry_path: PathBuf = if relative_text.is_empty() {
            cgroup_path.to_path_buf()
        } else {
            cgroup_path.join(relative_text)
        };
        let kind: &str = entry["kind"].as_str().expect("entry kind is a string");
        if kind == "directory" {
            fs::create_dir_all(&entry_path).expect("entry directory is created");
        } else {
            let parent = entry_path.parent().expect("entry path has a parent");
            fs::create_dir_all(parent).expect("entry parent is created");
            let text: &str = entry["text"].as_str().unwrap_or("");
            let replaced: String = text.replace(HELD_TOKEN, &STAND_IN_PID.to_string());
            fs::write(&entry_path, replaced).expect("entry file is written");
        }
    }
}

/// Build the injected process observations from captured records.
fn observed_labels(input: &Value) -> BTreeMap<u64, Option<String>> {
    let mut labels: BTreeMap<u64, Option<String>> = BTreeMap::new();
    let observed: &Vec<Value> = match input["observedProcesses"].as_array() {
        Some(found) => found,
        None => return labels,
    };
    for item in observed {
        let pid_text: &str = match item["pid"].as_str() {
            Some(found) => found,
            None => continue,
        };
        let fake_pid: u64 = if pid_text == HELD_TOKEN {
            STAND_IN_PID
        } else {
            match pid_text.parse::<u64>() {
                Ok(found) => found,
                Err(_) => continue,
            }
        };
        let argv_values: &Vec<Value> = match item["argv"].as_array() {
            Some(found) => found,
            None => continue,
        };
        let mut argv: Vec<String> = Vec::new();
        for argument in argv_values {
            if let Some(text) = argument.as_str() {
                argv.push(text.to_string());
            }
        }
        labels.insert(fake_pid, process_label_of(&argv));
    }
    return labels;
}

/// Run a captured leftover reader with injected observations.
fn run_reader(
    input: &Value,
    cgroup_path: &Path,
) -> io::Result<Vec<ScopeLeftoverProcess>> {
    let labels: BTreeMap<u64, Option<String>> = observed_labels(input);
    return leftover_processes_of_with(
        cgroup_path,
        &mut |pid: u64| -> io::Result<Option<String>> {
            return match labels.get(&pid) {
                Some(found) => Ok(found.clone()),
                None => Ok(None),
            };
        },
    );
}

/// Render one reader result as the fixture's captured outcome.
fn outcome_value(result: io::Result<Vec<ScopeLeftoverProcess>>) -> Value {
    let mut object = serde_json::Map::new();
    match result {
        Ok(processes) => {
            object.insert(String::from("ok"), Value::Bool(true));
            let mut items: Vec<Value> = Vec::new();
            for process in processes {
                let mut item = serde_json::Map::new();
                if process.pid == STAND_IN_PID {
                    item.insert(String::from("pid"), Value::String(String::from(HELD_TOKEN)));
                } else {
                    item.insert(String::from("pid"), Value::from(process.pid));
                }
                item.insert(String::from("program"), Value::String(process.program));
                items.push(Value::Object(item));
            }
            object.insert(String::from("processes"), Value::Array(items));
        }
        Err(error) => {
            object.insert(String::from("ok"), Value::Bool(false));
            let mut error_object = serde_json::Map::new();
            let code: Value = match error_code_name(&error) {
                Some(name) => Value::String(name.to_string()),
                None => Value::Null,
            };
            error_object.insert(String::from("code"), code);
            error_object.insert(String::from("name"), Value::String(String::from("Error")));
            object.insert(String::from("error"), Value::Object(error_object));
        }
    }
    return Value::Object(object);
}

#[test]
fn leftover_reader_matches_the_captured_fake_trees() {
    let fixture: Value = fixture_json();
    let cases: &Vec<Value> = fixture["readers"]
        .as_array()
        .expect("reader cases are a list");
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let case_dir = tempfile::tempdir_in(scratch.path()).expect("case directory is created");
        let cgroup_path: PathBuf = case_dir.path().join("scope.scope");
        let cgroup_kind: &str = input["cgroupKind"].as_str().unwrap_or("directory");
        let entries: &Vec<Value> = input["entries"].as_array().expect("entries are a list");
        write_tree(&cgroup_path, cgroup_kind, entries);
        let actual: Value = outcome_value(run_reader(input, &cgroup_path));
        assert_eq!(actual, test_case["outcome"], "{name}");
    }
}

#[test]
fn leftover_waits_match_the_captured_fake_trees() {
    let fixture: Value = fixture_json();
    let cases: &Vec<Value> = fixture["waits"].as_array().expect("wait cases are a list");
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let case_dir = tempfile::tempdir_in(scratch.path()).expect("case directory is created");
        let cgroup_path: PathBuf = case_dir.path().join("scope.scope");
        let cgroup_kind: &str = input["cgroupKind"].as_str().unwrap_or("directory");
        let entries: &Vec<Value> = input["entries"].as_array().expect("entries are a list");
        write_tree(&cgroup_path, cgroup_kind, entries);
        let deadline: u64 = input["deadlineMilliseconds"]
            .as_u64()
            .expect("deadline is a number");
        let poll: u64 = input["pollMilliseconds"]
            .as_u64()
            .expect("poll is a number");
        let mut pauses: Vec<u64> = Vec::new();
        let actual = wait_for_leftovers_gone_by(
            &mut || return run_reader(input, &cgroup_path),
            &mut || return 0,
            &mut |milliseconds: u64| {
                pauses.push(milliseconds);
            },
            deadline,
            poll,
        );
        assert!(pauses.is_empty(), "{name}");
        assert_eq!(outcome_value(actual), test_case["outcome"], "{name}");
    }
}

#[test]
fn wait_polls_until_empty_and_stops_at_its_deadline() {
    let leftover: ScopeLeftoverProcess = ScopeLeftoverProcess {
        pid: 7,
        program: String::from("node -e"),
    };
    let mut looks: Vec<Vec<ScopeLeftoverProcess>> = vec![vec![leftover.clone()], Vec::new()];
    let mut elapsed: Vec<u64> = vec![10, 20];
    let mut pauses: Vec<u64> = Vec::new();
    let answer = wait_for_leftovers_gone_by(
        &mut || match looks.first().cloned() {
            Some(found) => {
                looks.remove(0);
                return Ok(found);
            }
            None => return Ok(Vec::new()),
        },
        &mut || return elapsed.remove(0),
        &mut |milliseconds: u64| {
            pauses.push(milliseconds);
        },
        100,
        50,
    )
    .expect("wait succeeds");
    assert!(answer.is_empty());
    assert_eq!(pauses, vec![50]);
    let mut looks_past: Vec<Vec<ScopeLeftoverProcess>> = vec![vec![leftover.clone()]];
    let mut elapsed_past: Vec<u64> = vec![100];
    let mut pauses_past: Vec<u64> = Vec::new();
    let left = wait_for_leftovers_gone_by(
        &mut || match looks_past.first().cloned() {
            Some(found) => {
                looks_past.remove(0);
                return Ok(found);
            }
            None => return Ok(Vec::new()),
        },
        &mut || return elapsed_past.remove(0),
        &mut |milliseconds: u64| {
            pauses_past.push(milliseconds);
        },
        100,
        50,
    )
    .expect("wait succeeds");
    assert_eq!(left, vec![leftover]);
    assert!(pauses_past.is_empty());
}
