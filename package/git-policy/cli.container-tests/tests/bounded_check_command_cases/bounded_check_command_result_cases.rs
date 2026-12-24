//! Replays the captured check result,
//! label and failure-line cases.

use crate::bounded_check_command_fixture_support::{
    read_fixture,
    scratch_dir,
    string_list,
};
use git_policy_cli_container_tests::bounded_check_command_results::{
    CheckRun,
    failure_lines_of,
    result_lines_of,
};
use git_policy_cli_container_tests::bounded_check_command_scope_run::ScopeOutcome;
use git_policy_cli_container_tests::check_results_answers::{
    RECORDED_CHECK_TASKS,
    named_checks,
    scope_label_of_task,
};
use git_policy_cli_container_tests::scope_accounting_cgroup_reader::{
    ScopeAccountingRead,
    ScopeAccountingSample,
};
use git_policy_cli_container_tests::scope_accounting_leftover_processes::ScopeLeftoverProcess;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

fn number_map(value: &Value) -> BTreeMap<String, u64> {
    let mut map: BTreeMap<String, u64> = BTreeMap::new();
    if let Some(object) = value.as_object() {
        for (name, entry) in object {
            if let Some(number) = entry.as_u64() {
                map.insert(name.clone(), number);
            }
        }
    }
    return map;
}

fn accounting_from(value: Option<&Value>) -> ScopeAccountingRead {
    let Some(object) = value else {
        return ScopeAccountingRead::NotRead;
    };
    if object.is_null() {
        return ScopeAccountingRead::NotRead;
    }
    return ScopeAccountingRead::Sample(Box::new(ScopeAccountingSample {
        cgroup_path: PathBuf::from(
            object["cgroupPath"]
                .as_str()
                .unwrap_or("/sys/fs/cgroup/fixture"),
        ),
        read_at: object["readAt"].as_str().unwrap_or("").to_string(),
        pids_current: object.get("pidsCurrent").and_then(Value::as_u64),
        pids_peak: object.get("pidsPeak").and_then(Value::as_u64),
        pids_max: object.get("pidsMax").and_then(Value::as_u64),
        pids_events: number_map(&object["pidsEvents"]),
        memory_current_bytes: object.get("memoryCurrentBytes").and_then(Value::as_u64),
        memory_peak_bytes: object.get("memoryPeakBytes").and_then(Value::as_u64),
        memory_max_bytes: object.get("memoryMaxBytes").and_then(Value::as_u64),
        memory_events: number_map(&object["memoryEvents"]),
        cpu_quota_microseconds: object.get("cpuQuotaMicroseconds").and_then(Value::as_u64),
        cpu_period_microseconds: object.get("cpuPeriodMicroseconds").and_then(Value::as_u64),
        cpu_stat: number_map(&object["cpuStat"]),
    }));
}

fn check_run_from(value: &Value) -> CheckRun {
    let outcome: &Value = &value["outcome"];
    let mut leftovers: Vec<ScopeLeftoverProcess> = Vec::new();
    if let Some(items) = outcome["leftoverProcesses"].as_array() {
        for item in items {
            leftovers.push(ScopeLeftoverProcess {
                pid: item["pid"].as_u64().expect("leftover pid"),
                program: item["program"]
                    .as_str()
                    .expect("leftover program")
                    .to_string(),
            });
        }
    }
    return CheckRun {
        task: value["task"].as_str().expect("task").to_string(),
        scope: value["scope"].as_str().expect("scope").to_string(),
        outcome: ScopeOutcome {
            status: i32::try_from(outcome["status"].as_i64().expect("status"))
                .expect("status fits"),
            stdout: outcome["stdout"].as_str().expect("stdout").to_string(),
            stderr: outcome["stderr"].as_str().expect("stderr").to_string(),
            timed_out: outcome["timedOut"].as_bool().expect("timedOut"),
            elapsed_milliseconds: outcome["elapsedMilliseconds"].as_u64().expect("elapsed"),
            accounting: accounting_from(outcome.get("accounting")),
            leftover_processes: leftovers,
        },
    };
}

#[test]
fn recorded_check_tasks_and_labels_match() {
    let fixture: Value = read_fixture("check-result-cases.json");
    let expected_tasks: Vec<String> = string_list(&fixture["recordedCheckTasks"]);
    let actual_tasks: Vec<String> = RECORDED_CHECK_TASKS
        .iter()
        .map(|task| return (*task).to_string())
        .collect();
    assert_eq!(actual_tasks, expected_tasks);
    for case in fixture["labelCases"].as_array().expect("label cases") {
        let task: &str = case["task"].as_str().expect("task");
        match case.get("label").and_then(Value::as_str) {
            Some(expected) => {
                let label: String = scope_label_of_task(task).expect("label");
                assert_eq!(label, expected, "{task}");
            }
            None => match scope_label_of_task(task) {
                Ok(_) => panic!("{task}: expected refusal"),
                Err(error) => {
                    assert_eq!(error.name(), "NativeGateError");
                    assert_eq!(error.message(), case["error"].as_str().expect("error"));
                }
            },
        }
    }
    for case in fixture["namedChecksCases"].as_array().expect("named cases") {
        let tasks: Vec<String> = string_list(&case["tasks"]);
        let name: &str = case["name"].as_str().expect("case name");
        match case.get("checks") {
            Some(expected) => {
                let checks = named_checks(tasks.as_slice()).expect("named checks");
                let actual: Value = Value::Array(
                    checks
                        .iter()
                        .map(|check| {
                            let mut map = serde_json::Map::new();
                            map.insert(String::from("task"), Value::String(check.task.clone()));
                            map.insert(String::from("label"), Value::String(check.label.clone()));
                            return Value::Object(map);
                        })
                        .collect(),
                );
                assert_eq!(&actual, expected, "{name}");
            }
            None => match named_checks(tasks.as_slice()) {
                Ok(_) => panic!("{name}: expected refusal"),
                Err(error) => {
                    assert_eq!(error.name(), "NativeGateError");
                    assert_eq!(error.message(), case["error"].as_str().expect("error"));
                }
            },
        }
    }
}

#[test]
fn captured_failure_lines_and_result_lines_match() {
    let fixture: Value = read_fixture("check-result-cases.json");
    for case in fixture["failureLinesCases"]
        .as_array()
        .expect("failure cases")
    {
        let output: &str = case["input"]["output"].as_str().expect("output");
        let actual: Vec<String> = failure_lines_of(output);
        let expected: Vec<String> = string_list(&case["lines"]);
        assert_eq!(actual, expected, "{}", case["name"].as_str().expect("name"));
    }
    for case in fixture["resultLineCases"].as_array().expect("result cases") {
        let name: &str = case["name"].as_str().expect("case name");
        let scratch = scratch_dir("result-case-");
        if let Some(files) = case["files"].as_object() {
            for (relative, text) in files {
                let path: PathBuf = scratch.path().join(relative);
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).expect("case parent exists");
                }
                fs::write(path, text.as_str().unwrap_or_default()).expect("case file writes");
            }
        }
        let check: CheckRun = check_run_from(&case["input"]);
        let raw_root: String = scratch.path().to_string_lossy().into_owned();
        let canonical_root: String = fs::canonicalize(scratch.path())
            .expect("case root canonicalizes")
            .to_string_lossy()
            .into_owned();
        match result_lines_of(&check, raw_root.as_str()) {
            Ok(result) => {
                let normalized: Vec<String> = result
                    .lines
                    .iter()
                    .map(|line| {
                        return line
                            .replace(raw_root.as_str(), "<worktree>")
                            .replace(canonical_root.as_str(), "<worktree>");
                    })
                    .collect();
                let expected_lines: Vec<String> = string_list(&case["expected"]["lines"]);
                assert_eq!(normalized, expected_lines, "{name}");
                assert_eq!(
                    result.passed,
                    case["expected"]["passed"].as_bool().expect("passed"),
                    "{name}"
                );
            }
            Err(error) => {
                assert_eq!(
                    error.message(),
                    case["error"].as_str().expect("error"),
                    "{name}"
                );
            }
        }
    }
}
