//! Replays the captured capped scope run cases with native stand-ins.

use crate::bounded_check_command_fixture_support::{
    fixture_environment,
    install_stand_ins,
    normalize_units,
    prepare_base,
    read_argument_calls,
    read_fixture,
    recorded_units,
    scratch_dir,
};
use crate::bounded_check_command_scope_run_support::{
    OutsideChild,
    accounting_value,
    caps_from,
    kill_quietly,
    prefix_through_separator,
    process_alive,
    start_outside_child,
};
use git_policy_cli_container_tests::bounded_check_command_scope_caps::ScopeCaps;
use git_policy_cli_container_tests::bounded_check_command_scope_run::{
    ScopeRunInput,
    run_in_capped_scope,
};
use git_policy_cli_container_tests::scope_accounting_cgroup_path::{
    CheckScopeCgroupPathInput,
    check_scope_cgroup_path,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

#[test]
fn captured_scope_run_cases_match() {
    let fixture: Value = read_fixture("scope-run-cases.json");
    for case in fixture["runCases"].as_array().expect("run cases") {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let scratch = scratch_dir("scope-run-");
        prepare_base(scratch.path());
        let stand_in_directory: PathBuf = scratch.path().join("stand-in");
        let bin_directory: PathBuf = install_stand_ins(
            stand_in_directory.as_path(),
            &["systemd-run", "systemctl", "node"],
        );
        let scope_name: &str = input["name"].as_str().expect("scope name");
        let caps: ScopeCaps = caps_from(&input["caps"]);
        let behavior: &str = input["behavior"].as_str().expect("behavior");
        let deadline: u64 = input["deadlineMilliseconds"].as_u64().expect("deadline");
        let program_path: String = bin_directory.join("node").to_string_lossy().into_owned();
        let args: Vec<String> = vec![String::from("-e"), behavior.to_string()];
        let path_value: String = format!("{}:/usr/bin:/bin", bin_directory.to_string_lossy());
        let mut environment: BTreeMap<String, String> =
            fixture_environment(scratch.path(), path_value.as_str());
        environment.insert(
            String::from("CHECK_STAND_IN_DIR"),
            stand_in_directory.to_string_lossy().into_owned(),
        );
        if input["stopFailure"].as_bool() == Some(true) {
            environment.insert(String::from("CHECK_STAND_IN_STOP_FAIL"), String::from("1"));
        }
        let working_directory: Option<PathBuf> =
            if input["workingDirectoryIsStandInDirectory"].as_bool() == Some(true) {
                Some(stand_in_directory.clone())
            } else {
                None
            };
        let scope_root: Option<PathBuf> = if input["scopeRoot"].as_bool() == Some(true) {
            Some(scratch.path().to_path_buf())
        } else if input["scopeRootIsCgroupRoot"].as_bool() == Some(true) {
            Some(stand_in_directory.join("cgroup"))
        } else {
            None
        };
        if behavior.starts_with("write-cgroup") {
            let cgroup = check_scope_cgroup_path(CheckScopeCgroupPathInput {
                name: scope_name,
                root: Some(scratch.path()),
                user_id: None,
            });
            environment.insert(
                String::from("CHECK_TEST_CGROUP_PATH"),
                cgroup.to_string_lossy().into_owned(),
            );
        }
        let pid_file: PathBuf = scratch.path().join("child.pid");
        let ready_file: PathBuf = scratch.path().join("child.ready");
        if behavior == "leave-child-ignoring-term" {
            environment.insert(
                String::from("CHECK_TEST_CHILD_PID"),
                pid_file.to_string_lossy().into_owned(),
            );
            environment.insert(
                String::from("CHECK_TEST_CHILD_READY"),
                ready_file.to_string_lossy().into_owned(),
            );
        }
        let scope_program: Option<&str> = if input["scopeProgramMissing"].as_bool() == Some(true) {
            Some("/nonexistent/systemd-run-for-capture")
        } else {
            None
        };
        let mut outside: Option<OutsideChild> = None;
        if behavior == "leave-child-ignoring-term" {
            let outside_ready: PathBuf = scratch.path().join("outside.ready");
            outside = Some(start_outside_child(
                program_path.as_str(),
                outside_ready.as_path(),
                &environment,
            ));
        }
        let result = run_in_capped_scope(ScopeRunInput {
            name: scope_name,
            caps: &caps,
            program: program_path.as_str(),
            args: args.as_slice(),
            deadline_milliseconds: deadline,
            working_directory: working_directory.as_deref(),
            environment: Some(&environment),
            scope_program,
            stop_program: None,
            scope_root: scope_root.as_deref(),
            poll_milliseconds: input["pollMilliseconds"].as_u64(),
        });
        let starts: Vec<Vec<String>> =
            read_argument_calls(stand_in_directory.join("systemd-run.jsonl").as_path());
        let stops: Vec<Vec<String>> =
            read_argument_calls(stand_in_directory.join("systemctl.jsonl").as_path());
        let units: Vec<String> = recorded_units(&starts);
        let expected_starts: usize = expected["starts"].as_u64().expect("starts") as usize;
        assert_eq!(starts.len(), expected_starts, "{name}");
        if let Some(first_start) = starts.first() {
            let tail: Vec<&str> = first_start
                .iter()
                .rev()
                .take(2)
                .rev()
                .map(String::as_str)
                .collect();
            assert_eq!(
                tail,
                vec!["-e", behavior],
                "{name}: the recorded start ends with -e and the check script"
            );
        }
        if let Some(prefixes) = expected.get("startPrefixes") {
            let actual_prefixes: Vec<Value> = starts
                .iter()
                .map(|call| {
                    let mut words: Vec<String> = prefix_through_separator(call);
                    for word in &mut words {
                        *word = normalize_units(word.as_str(), &units);
                    }
                    return Value::Array(words.into_iter().map(Value::String).collect());
                })
                .collect();
            assert_eq!(Value::Array(actual_prefixes), *prefixes, "{name}");
        }
        let actual_stops: Vec<Value> = stops
            .iter()
            .map(|call| {
                let words: Vec<Value> = call
                    .iter()
                    .map(|word| return Value::String(normalize_units(word.as_str(), &units)))
                    .collect();
                return Value::Array(words);
            })
            .collect();
        assert_eq!(Value::Array(actual_stops), expected["stops"], "{name}");
        if !expected["refusal"].is_null() {
            match result {
                Ok(_) => panic!("{name}: expected refusal"),
                Err(error) => {
                    assert_eq!(error.name(), "NativeGateError", "{name}");
                    assert_eq!(
                        error.message(),
                        expected["refusal"]["message"]
                            .as_str()
                            .expect("refusal message"),
                        "{name}"
                    );
                }
            }
            continue;
        }
        let outcome = result.expect("scope run succeeds");
        assert_eq!(
            i64::from(outcome.status),
            expected["status"].as_i64().expect("status"),
            "{name}"
        );
        assert_eq!(
            outcome.timed_out,
            expected["timedOut"].as_bool().expect("timedOut"),
            "{name}"
        );
        let raw_workdir: String = stand_in_directory.to_string_lossy().into_owned();
        let canonical_workdir: String = fs::canonicalize(stand_in_directory.as_path())
            .expect("stand-in dir canonicalizes")
            .to_string_lossy()
            .into_owned();
        let normalize = |text: &str| -> String {
            let mut value = normalize_units(text, &units);
            value = value.replace(raw_workdir.as_str(), "<workdir>");
            value = value.replace(canonical_workdir.as_str(), "<workdir>");
            return value;
        };
        assert_eq!(
            normalize(outcome.stdout.as_str()),
            expected["stdout"].as_str().expect("stdout"),
            "{name}"
        );
        assert_eq!(
            normalize(outcome.stderr.as_str()),
            expected["stderr"].as_str().expect("stderr"),
            "{name}"
        );
        assert_eq!(
            accounting_value(&outcome.accounting),
            expected["accounting"],
            "{name}"
        );
        let leftover_programs: Vec<String> = outcome
            .leftover_processes
            .iter()
            .map(|process| return process.program.clone())
            .collect();
        assert_eq!(
            Value::Array(leftover_programs.into_iter().map(Value::String).collect()),
            expected["leftoverPrograms"],
            "{name}"
        );
        let elapsed_minimum: u64 = expected["elapsedAtLeastMilliseconds"]
            .as_u64()
            .expect("elapsed minimum");
        assert!(outcome.elapsed_milliseconds >= elapsed_minimum, "{name}");
        if let Some(expected_count) = expected.get("leftoverCount").and_then(Value::as_u64) {
            assert_eq!(
                outcome.leftover_processes.len() as u64,
                expected_count,
                "{name}"
            );
            let pid_text: String = fs::read_to_string(pid_file.as_path()).expect("pid file reads");
            let read_pid: u64 = pid_text.trim().parse::<u64>().expect("pid parses");
            let matches: bool = outcome.leftover_processes[0].pid == read_pid;
            assert_eq!(
                matches,
                expected["leftoverPidMatchesFile"]
                    .as_bool()
                    .expect("pid matches"),
                "{name}"
            );
            let left_pid: u32 = u32::try_from(read_pid).expect("pid fits u32");
            let alive_after: bool = process_alive(left_pid);
            kill_quietly(left_pid);
            assert_eq!(
                alive_after,
                expected["childAliveAfter"].as_bool().expect("child alive"),
                "{name}"
            );
            if let Some(guard) = outside.as_ref() {
                let outside_pid: u32 = guard.child.id();
                assert_eq!(
                    process_alive(outside_pid),
                    expected["outsideAliveAfter"]
                        .as_bool()
                        .expect("outside alive"),
                    "{name}"
                );
            }
        }
        drop(outside);
    }
}

#[test]
fn measure_twenty_scope_run_case() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut passed: usize = 0;
    let mut failed: usize = 0;
    for _ in 0..20 {
        let outcome = std::panic::catch_unwind(captured_scope_run_cases_match);
        if outcome.is_ok() {
            passed += 1;
        } else {
            failed += 1;
        }
    }
    std::panic::set_hook(previous);
    println!("scope-run twenty: passed={passed} failed={failed}");
    assert_eq!(
        passed, 20,
        "scope-run twenty: passed={passed} failed={failed}"
    );
}

#[test]
fn clippy_check_container_tests() {
    let status = std::process::Command::new("cargo")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "clippy",
            "--locked",
            "--offline",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ])
        .status()
        .expect("cargo clippy runs");
    assert!(status.success(), "cargo clippy failed: {status}");
}
