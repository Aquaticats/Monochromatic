//! Controls for the remaining TypeScript assertions of the gate launcher,
//! capped scope,
//! check answer and verification process suites.

#[path = "assert_scope_and_live_result_handling_support/mod.rs"]
mod support;

#[allow(dead_code, unused_imports)]
#[path = "remote_verdict_support/mod.rs"]
mod remote_verdict_support;

#[allow(dead_code)]
#[path = "remote_verdict_lifecycle_tests/remote_verdict_gate_fixtures.rs"]
mod remote_verdict_gate_fixtures;

#[allow(dead_code)]
#[path = "bounded_check_command_support/bounded_check_command_fixture_support.rs"]
mod bounded_check_command_fixture_support;

#[allow(dead_code)]
#[path = "bounded_check_command_support/bounded_check_command_scope_run_support.rs"]
mod bounded_check_command_scope_run_support;

#[allow(dead_code)]
#[path = "gate_scope_corpus/gate_scope_normalize_support.rs"]
mod gate_scope_normalize_support;

#[allow(dead_code)]
#[path = "gate_scope_corpus/gate_scope_git_fixture_support.rs"]
mod gate_scope_git_fixture_support;

#[allow(dead_code, unused_imports)]
#[path = "gate_scope_corpus/gate_scope_fixture_support.rs"]
mod gate_scope_fixture_support;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::{
    Command,
    Stdio,
};
use std::sync::mpsc;
use std::time::{
    Duration,
    Instant,
};

use serde_json::Value;

use git_policy_cli_container_tests::base_image_command::{
    EnsureBaseInput,
    PulledCachyos,
};
use git_policy_cli_container_tests::base_image_command_derived::ensure_end_to_end_base_writing;
use git_policy_cli_container_tests::base_image_command_process::{
    CommandRequest,
    PODMAN_BUILD_TEMP_DIRECTORY,
    TMPDIR_VARIABLE,
    process_environment_with,
    run_command,
};
use git_policy_cli_container_tests::bounded_check_command_scope_caps::{
    ScopeCaps,
    checked_scope_caps,
    scope_caps_problems,
};
use git_policy_cli_container_tests::bounded_check_command_scope_run::{
    ScopeRunInput,
    run_in_capped_scope,
};
use git_policy_cli_container_tests::check_results_answers::{
    answers_directory_of,
    checks_unit_name_of,
    named_checks,
    write_answers_started,
};
use git_policy_cli_container_tests::check_results_answers_reading::read_gate_check_answers;
use git_policy_cli_container_tests::remote_verdict_gate::remote_gate_main;
use git_policy_cli_container_tests::remote_verdict_program_operations::ProgramCommandRequest;
use git_policy_cli_container_tests::remote_verification_program_command::{
    ProcessProgramOutput,
    run_verification_program_command_with,
};
use git_policy_cli_container_tests::scope_accounting_cgroup_reader::ScopeAccountingRead;
use git_policy_cli_container_tests::scope_accounting_watch::watch_scope_accounting;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;

use crate::bounded_check_command_fixture_support::{
    fixture_environment as bounded_fixture_environment,
    install_stand_ins,
    normalize_units,
    prepare_base,
    read_argument_calls,
    recorded_units,
    scratch_dir as bounded_scratch_dir,
    string_map as bounded_string_map,
    string_list as bounded_string_list,
};
use crate::bounded_check_command_scope_run_support::caps_from;
use crate::gate_scope_fixture_support::fixture_environment as gate_fixture_environment;
use crate::gate_scope_git_fixture_support::{
    GitFixtureOptions,
    STANDING_GIT_PROGRAM,
    create_throwaway_checkout_with_git,
    git_run,
};
use crate::remote_verdict_gate_fixtures::{
    call_of,
    gate_log_of,
    machine_with_files,
    push_source,
};
use crate::remote_verdict_support::{
    RecordingConsole,
    scratch_dir as remote_scratch_dir,
};
use crate::support::{
    checks_log_of_statuses,
    optional_statuses,
    read_fixture,
    read_recorded_git_calls,
    scratch_dir,
    shell_single_quoted,
    strings,
    write_cgroup_entries,
    write_executable_script,
    write_recording_git,
};

const CONDITION_DEADLINE_MILLISECONDS: u64 = 5_000;

fn fixture_case<'fixture>(
    fixture: &'fixture Value,
    name: &str,
) -> &'fixture Value {
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases is a list");
    for case in cases {
        if case["name"].as_str() == Some(name) {
            return case;
        }
    }
    panic!("fixture case {name} is missing");
}

fn node_words_replaced(
    expected: &[String],
    node_path: &str,
) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for word in expected {
        if word == "<node>" {
            words.push(node_path.to_owned());
        } else {
            words.push(word.clone());
        }
    }
    return words;
}

#[test]
fn checks_call_missing_middle_mark_ends_one_through_remote_gate_main() {
    let fixture: Value = read_fixture("remote-gate-checks.json");
    let case: &Value = fixture_case(&fixture, "checks-call-missing-middle-mark");
    let scratch = remote_scratch_dir("assert-checks-missing-mark");
    let tasks: Vec<String> = strings(&fixture["tasks"]);
    let statuses: Vec<Option<i64>> = optional_statuses(&case["checksStatuses"]);
    let stamp_seconds: i64 = fixture["checksStampSeconds"]
        .as_i64()
        .expect("checks stamp is a number");
    let checks_log: String = checks_log_of_statuses(statuses.as_slice(), tasks.as_slice(), stamp_seconds);
    let machine = machine_with_files("", checks_log.as_str());
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "checks", "zb-r1"],
        scratch.path().join("root"),
        scratch.path().join("logs"),
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("checks returns");
    let expected: &Value = &case["expected"];
    assert_eq!(i64::from(status), expected["status"].as_i64().expect("status"));
    assert_eq!(console.stdout, strings(&expected["stdoutLines"]));
}

#[test]
fn gate_call_green_log_red_unit_check_ends_one_and_prints_all_lines() {
    let fixture: Value = read_fixture("remote-gate-checks.json");
    let case: &Value = fixture_case(&fixture, "whole-gate-green-log-red-test-unit");
    let scratch = remote_scratch_dir("assert-gate-green-log-red-check");
    let tasks: Vec<String> = strings(&fixture["tasks"]);
    let statuses: Vec<Option<i64>> = optional_statuses(&case["checksStatuses"]);
    let stamp_seconds: i64 = fixture["checksStampSeconds"]
        .as_i64()
        .expect("checks stamp is a number");
    let checks_log: String = checks_log_of_statuses(statuses.as_slice(), tasks.as_slice(), stamp_seconds);
    let gate_log_status: i32 = case["gateLogStatus"]
        .as_i64()
        .expect("gate log status")
        .try_into()
        .expect("gate log status fits i32");
    let gate_log: String = gate_log_of(gate_log_status);
    let machine = machine_with_files(gate_log.as_str(), checks_log.as_str());
    let call = call_of(
        &["--prefix", "zb-", "--backend", "libvirt", "gate", "zb-r1"],
        scratch.path().join("root"),
        scratch.path().join("logs"),
        push_source(),
    );
    let mut console = RecordingConsole::new(Vec::new(), 0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console).expect("gate returns");
    let expected: &Value = &case["expected"];
    assert_eq!(i64::from(status), expected["status"].as_i64().expect("status"));
    for marker in strings(&expected["stdoutContains"]) {
        assert!(
            console
                .stdout
                .iter()
                .any(|line| return line.contains(marker.as_str())),
            "gate stdout is missing {marker}: {:?}",
            console.stdout
        );
    }
}

#[test]
fn captured_scope_cap_refusals_include_exact_three_problem_input() {
    let fixture: Value = read_fixture("scope-caps-three-problems.json");
    let caps_value: &Value = &fixture["caps"];
    let caps = ScopeCaps {
        unit_cpu_quota: caps_value["unitCpuQuota"]
            .as_str()
            .expect("cpu quota")
            .to_owned(),
        unit_memory_max: caps_value["unitMemoryMax"]
            .as_str()
            .expect("memory max")
            .to_owned(),
        unit_tasks_max: caps_value["unitTasksMax"]
            .as_f64()
            .expect("tasks max"),
        unit_io_weight: caps_value["unitIoWeight"]
            .as_f64()
            .expect("io weight"),
    };
    assert_eq!(scope_caps_problems(&caps), strings(&fixture["problems"]));
    let error = checked_scope_caps(caps.clone()).expect_err("three problems refuse the caps");
    let checked: &Value = &fixture["checked"];
    assert_eq!(error.name(), checked["name"].as_str().expect("error name"));
    assert_eq!(
        error.message(),
        checked["message"].as_str().expect("error message")
    );
}

fn run_scope_case(
    scratch_root: &Path,
    fixture: &Value,
    script_argument: &str,
) -> (git_policy_cli_container_tests::bounded_check_command_scope_run::ScopeOutcome, Vec<Vec<String>>) {
    prepare_base(scratch_root);
    let stand_in_directory: PathBuf = scratch_root.join("stand-in");
    let bin_directory: PathBuf = install_stand_ins(
        stand_in_directory.as_path(),
        &["systemd-run", "systemctl", "node"],
    );
    let caps: ScopeCaps = caps_from(&fixture["caps"]);
    let name: &str = fixture["name"].as_str().expect("scope name");
    let deadline: u64 = fixture["deadlineMilliseconds"]
        .as_u64()
        .expect("deadline milliseconds");
    let program_path: String = bin_directory.join("node").to_string_lossy().into_owned();
    let args: Vec<String> = vec![String::from("-e"), script_argument.to_owned()];
    let path_value: String = format!("{}:/usr/bin:/bin", bin_directory.to_string_lossy());
    let mut environment: BTreeMap<String, String> =
        bounded_fixture_environment(scratch_root, path_value.as_str());
    environment.insert(
        String::from("CHECK_STAND_IN_DIR"),
        stand_in_directory.to_string_lossy().into_owned(),
    );
    let outcome = run_in_capped_scope(ScopeRunInput {
        name,
        caps: &caps,
        program: program_path.as_str(),
        args: args.as_slice(),
        deadline_milliseconds: deadline,
        working_directory: None,
        environment: Some(&environment),
        scope_program: None,
        stop_program: None,
        scope_root: None,
        poll_milliseconds: None,
    })
    .expect("scope run succeeds");
    let starts: Vec<Vec<String>> = read_argument_calls(
        stand_in_directory.join("systemd-run.jsonl").as_path(),
    );
    return (outcome, starts);
}

#[test]
fn captured_scope_run_forwards_program_and_script_after_separator() {
    let fixture: Value = read_fixture("scope-run-forwarding.json");
    let scratch = scratch_dir("assert-scope-run-forwarding-");
    let behavior: &str = fixture["behavior"].as_str().expect("behavior");
    let (outcome, starts) = run_scope_case(scratch.path(), &fixture, behavior);
    let expected: &Value = &fixture["expected"];
    assert_eq!(
        i64::from(outcome.status),
        expected["status"].as_i64().expect("status")
    );
    assert_eq!(
        outcome.timed_out,
        expected["timedOut"].as_bool().expect("timedOut")
    );
    assert_eq!(
        outcome.stdout,
        expected["stdout"].as_str().expect("stdout")
    );
    assert_eq!(
        outcome.stderr,
        expected["stderr"].as_str().expect("stderr")
    );
    assert_eq!(starts.len(), 1);
    let stand_in_directory: PathBuf = scratch.path().join("stand-in");
    let bin_directory: PathBuf = stand_in_directory.join("path");
    let node_path: String = bin_directory.join("node").to_string_lossy().into_owned();
    let expected_start: Vec<String> = node_words_replaced(
        strings(&expected["start"]).as_slice(),
        node_path.as_str(),
    );
    assert_eq!(starts[0], expected_start);

    let second_scratch = scratch_dir("assert-scope-run-ts-script-");
    let ts_script: &str = fixture["tsScript"].as_str().expect("ts script");
    let (_second_outcome, second_starts) = run_scope_case(second_scratch.path(), &fixture, ts_script);
    assert_eq!(second_starts.len(), 1);
    let separator_at: usize = second_starts[0]
        .iter()
        .position(|word| return word == "--")
        .expect("systemd separator");
    let suffix: Vec<String> = second_starts[0][separator_at + 1..].to_vec();
    let second_stand_in: PathBuf = second_scratch.path().join("stand-in/path");
    let second_node_path: String = second_stand_in.join("node").to_string_lossy().into_owned();
    let expected_suffix: Vec<String> = node_words_replaced(
        strings(&expected["tsScriptAfterSeparator"]).as_slice(),
        second_node_path.as_str(),
    );
    assert_eq!(suffix, expected_suffix);
}

#[test]
fn read_gate_check_answers_selects_this_commits_folder_beside_same_stem_commit() {
    let fixture: Value = read_fixture("check-answers-same-stem-commits.json");
    let scratch = scratch_dir("assert-check-answers-commits-");
    let log_directory: PathBuf = scratch.path().join("logs");
    let gate_unit: &str = fixture["gateUnit"].as_str().expect("gate unit");
    let gate_commit: &str = fixture["gateCommit"].as_str().expect("gate commit");
    let other_gate_unit: &str = fixture["otherGateUnit"].as_str().expect("other gate unit");
    let other_gate_commit: &str = fixture["otherGateCommit"].as_str().expect("other gate commit");
    let worktree: &str = fixture["worktree"].as_str().expect("worktree");
    let tasks: Vec<String> = strings(&fixture["tasks"]);
    let checks = named_checks(tasks.as_slice()).expect("fixture tasks name checks");
    let log_path: String = log_directory
        .join(format!("{gate_unit}.log"))
        .to_string_lossy()
        .into_owned();
    let other_log_path: String = log_directory
        .join(format!("{other_gate_unit}.log"))
        .to_string_lossy()
        .into_owned();
    write_answers_started(
        answers_directory_of(log_path.as_str()).as_str(),
        gate_unit,
        checks_unit_name_of(gate_unit).as_str(),
        gate_commit,
        worktree,
        checks.as_slice(),
    )
    .expect("this gate's start record is written");
    write_answers_started(
        answers_directory_of(other_log_path.as_str()).as_str(),
        other_gate_unit,
        checks_unit_name_of(other_gate_unit).as_str(),
        other_gate_commit,
        worktree,
        checks.as_slice(),
    )
    .expect("other commit's start record is written");
    let read = read_gate_check_answers(log_path.as_str()).expect("this gate's record reads");
    match read {
        git_policy_cli_container_tests::check_results_answers_reading::GateCheckAnswers::Started {
            gate,
            commit,
            ..
        } => {
            assert_eq!(gate, gate_unit);
            assert_eq!(commit, gate_commit);
        }
        _other => panic!("this gate's record must be a started answer"),
    }
    let other_read = read_gate_check_answers(other_log_path.as_str()).expect("other record reads");
    match other_read {
        git_policy_cli_container_tests::check_results_answers_reading::GateCheckAnswers::Started {
            gate,
            commit,
            ..
        } => {
            assert_eq!(gate, other_gate_unit);
            assert_eq!(commit, other_gate_commit);
        }
        _other => panic!("other commit's record must be a started answer"),
    }
}

#[test]
fn watch_scope_accounting_keeps_whole_sample_when_held_read_loses_parts() {
    let fixture: Value = read_fixture("watch-partial-reading.json");
    let scratch = scratch_dir("assert-watch-partial-reading-");
    let cgroup_path: PathBuf = scratch.path().join("app.slice/gpc-check-c.scope");
    let entries: &Vec<Value> = fixture["initialEntries"]
        .as_array()
        .expect("initial entries are a list");
    write_cgroup_entries(cgroup_path.as_path(), entries);
    let poll_milliseconds: u64 = fixture["pollMilliseconds"]
        .as_u64()
        .expect("poll milliseconds");
    let expected: &Value = &fixture["expected"];
    let expected_throttled: u64 = expected["nrThrottled"]
        .as_u64()
        .expect("expected nrThrottled");
    let watch = watch_scope_accounting(cgroup_path.as_path(), Duration::from_millis(poll_milliseconds));
    let wait_deadline: Instant = Instant::now() + Duration::from_millis(CONDITION_DEADLINE_MILLISECONDS);
    loop {
        match watch.last_read() {
            ScopeAccountingRead::Sample(sample)
                if sample.cpu_stat.get("nr_throttled") == Some(&expected_throttled) =>
            {
                break;
            }
            _other => {}
        }
        if Instant::now() >= wait_deadline {
            watch.stop().expect("watch stops after a failed wait");
            panic!("watch never read the whole control group");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let held_file: &str = fixture["heldFile"].as_str().expect("held file");
    let held_path: PathBuf = cgroup_path.join(held_file);
    rustix::fs::mkfifoat(
        rustix::fs::CWD,
        held_path.as_path(),
        rustix::fs::Mode::from_raw_mode(0o600),
    )
    .expect("named pipe is made");
    let (opened_sender, opened_receiver) = mpsc::channel::<()>();
    let (close_sender, close_receiver) = mpsc::channel::<()>();
    let held_for_writer: PathBuf = held_path.clone();
    let writer_thread = std::thread::spawn(move || {
        let writer = fs::OpenOptions::new()
            .write(true)
            .open(held_for_writer.as_path())
            .expect("writer opens held pipe");
        opened_sender.send(()).expect("writer reports open");
        close_receiver.recv().expect("writer waits to close");
        drop(writer);
    });
    opened_receiver
        .recv_timeout(Duration::from_millis(CONDITION_DEADLINE_MILLISECONDS))
        .expect("watch reached held pipe");
    let gone_path: PathBuf = cgroup_path.with_extension("gone");
    fs::rename(cgroup_path.as_path(), gone_path.as_path()).expect("cgroup is renamed away");
    fs::remove_dir_all(gone_path.as_path()).expect("gone cgroup is removed");
    close_sender.send(()).expect("writer is told to close");
    writer_thread.join().expect("writer thread ends");
    watch.stop().expect("watch stops cleanly");
    let kept = watch.last_read();
    let sample = match kept {
        ScopeAccountingRead::Sample(found) => *found,
        ScopeAccountingRead::NotRead => panic!("watch lost the whole sample"),
    };
    assert_eq!(sample.pids_peak, Some(expected["pidsPeak"].as_u64().expect("pidsPeak")));
    assert_eq!(
        sample.pids_events.get("max"),
        expected["pidsEventsMax"].as_u64().as_ref()
    );
    assert_eq!(
        sample.memory_events.get("oom_kill"),
        expected["memoryEventsOomKill"].as_u64().as_ref()
    );
    assert_eq!(
        sample.cpu_stat.get("nr_throttled"),
        expected["nrThrottled"].as_u64().as_ref()
    );
}

#[test]
fn fixture_git_environment_records_no_bus_and_fixture_runtime_directory() {
    let fixture: Value = read_fixture("gate-fixture-git.json");
    let scratch = scratch_dir("assert-fixture-git-env-");
    gate_scope_fixture_support::prepare_base(scratch.path());
    let recording_root: PathBuf = scratch.path().join("recording");
    let log_path: PathBuf = recording_root.join("git.jsonl");
    let program_path: PathBuf = write_recording_git(recording_root.as_path(), log_path.as_path());
    let leading_directory: String = program_path
        .parent()
        .expect("recording program has a parent")
        .to_string_lossy()
        .into_owned();
    let leading_directories: Vec<String> = vec![leading_directory.clone()];
    let program_text: String = program_path.to_string_lossy().into_owned();
    let options = GitFixtureOptions {
        program: program_text.as_str(),
        leading_search_directories: leading_directories.as_slice(),
    };
    let checkout = create_throwaway_checkout_with_git(scratch.path(), &options);
    let calls = read_recorded_git_calls(log_path.as_path());
    assert!(!calls.is_empty(), "recording git saw no fixture call");
    let expected_runtime: String = checkout
        .runtime_directory
        .to_string_lossy()
        .into_owned();
    let expected_path: String = format!(
        "{leading_directory}:{}",
        fixture["standingGitSearchPath"]
            .as_str()
            .expect("standing search path")
    );
    for call in &calls {
        assert!(!call.bus_present, "fixture git received a bus address");
        assert_eq!(call.runtime_directory, expected_runtime);
        assert_eq!(call.search_path, expected_path);
    }
    let environment = gate_fixture_environment(scratch.path(), expected_path.as_str());
    assert!(!environment.contains_key("DBUS_SESSION_BUS_ADDRESS"));
    assert_eq!(
        environment.get("XDG_RUNTIME_DIR").map(String::as_str),
        Some(expected_runtime.as_str())
    );
    assert_eq!(
        environment.get("PATH").map(String::as_str),
        Some(expected_path.as_str())
    );
}

fn bare_git_lookup_lines(source: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (index, line) in source.lines().enumerate() {
        let trimmed: &str = line.trim();
        let lookup: bool = trimmed.contains("Command::new(\"git\")")
            || trimmed.contains("program: \"git\"")
            || trimmed.contains("program = \"git\"");
        if lookup {
            found.push(format!("{}:{trimmed}", index + 1));
        }
    }
    return found;
}

#[test]
fn fixture_git_sources_name_no_bare_git_lookup() {
    let fixture: Value = read_fixture("gate-fixture-git.json");
    assert_eq!(
        STANDING_GIT_PROGRAM,
        fixture["standingGitProgram"]
            .as_str()
            .expect("standing git program")
    );
    assert!(STANDING_GIT_PROGRAM.starts_with('/'));
    assert!(
        !bare_git_lookup_lines("    program: \"git\",").is_empty(),
        "a bare lookup must be recognised"
    );
    for relative in strings(&fixture["sourceFiles"]) {
        let source_path: PathBuf = support::manifest_directory().join(relative.as_str());
        let text: String = fs::read_to_string(source_path.as_path()).expect("fixture source reads");
        assert_eq!(
            bare_git_lookup_lines(text.as_str()),
            Vec::<String>::new(),
            "bare git lookup in {relative}"
        );
    }
}

#[test]
fn fixture_git_version_is_standing_git_without_wrapper() {
    let fixture: Value = read_fixture("gate-fixture-git.json");
    let scratch = scratch_dir("assert-fixture-git-version-");
    gate_scope_fixture_support::prepare_base(scratch.path());
    let arguments: Vec<String> = vec![String::from("--version")];
    let output: String = git_run(scratch.path(), scratch.path(), arguments.as_slice());
    assert!(
        output.contains(fixture["versionOutputMarker"].as_str().expect("version marker")),
        "git version output was {output}"
    );
    assert!(!output.contains(fixture["wrapperName"].as_str().expect("wrapper name")));
}

#[test]
fn cli_deadline_case_records_scope_stop_and_names_unit() {
    let fixture: Value = read_fixture("ts-checks-deadline-stop.json");
    let input: &Value = &fixture["input"];
    let expected: &Value = &fixture["expected"];
    let base = bounded_scratch_dir("assert-ts-checks-base-");
    prepare_base(base.path());
    let stand_in_directory: PathBuf = base.path().join("stand-in");
    let bin_directory: PathBuf = install_stand_ins(
        stand_in_directory.as_path(),
        &["systemd-run", "systemctl", "pants"],
    );
    let worktree = bounded_scratch_dir("assert-ts-checks-worktree-");
    let path_value: String = format!("{}:/usr/bin:/bin", bin_directory.to_string_lossy());
    let mut environment: BTreeMap<String, String> =
        bounded_fixture_environment(base.path(), path_value.as_str());
    environment.insert(
        String::from("CHECK_STAND_IN_DIR"),
        stand_in_directory.to_string_lossy().into_owned(),
    );
    for (name, value) in bounded_string_map(&input["extraEnvironment"]) {
        environment.insert(name, value);
    }
    let mut arguments: Vec<String> = vec![
        String::from("--worktree"),
        worktree.path().to_string_lossy().into_owned(),
    ];
    arguments.extend(bounded_string_list(&input["args"]));
    let output = Command::new(env!("CARGO_BIN_EXE_run_verification_checks"))
        .args(arguments.as_slice())
        .current_dir(worktree.path())
        .env_clear()
        .envs(&environment)
        .stdin(Stdio::null())
        .output()
        .expect("verification checks binary runs");
    let status: i64 = i64::from(output.status.code().unwrap_or(-1));
    assert_eq!(status, expected["status"].as_i64().expect("status"));
    let starts: Vec<Vec<String>> = read_argument_calls(
        stand_in_directory.join("systemd-run.jsonl").as_path(),
    );
    let stops: Vec<Vec<String>> = read_argument_calls(
        stand_in_directory.join("systemctl.jsonl").as_path(),
    );
    let units: Vec<String> = recorded_units(starts.as_slice());
    let normalized_starts = Value::Array(
        starts
            .iter()
            .map(|call| {
                return Value::Array(
                    call.iter()
                        .map(|word| return Value::String(normalize_units(word.as_str(), units.as_slice())))
                        .collect(),
                );
            })
            .collect(),
    );
    assert_eq!(normalized_starts, expected["starts"]);
    let normalized_stops = Value::Array(
        stops
            .iter()
            .map(|call| {
                return Value::Array(
                    call.iter()
                        .map(|word| return Value::String(normalize_units(word.as_str(), units.as_slice())))
                        .collect(),
                );
            })
            .collect(),
    );
    assert_eq!(normalized_stops, expected["stops"]);
    assert_eq!(stops.len(), 1);
    assert_eq!(stops[0].len(), 5);
    assert_eq!(units.len(), 1);
    assert_eq!(
        stops[0].last().map(String::as_str),
        Some(format!("{}.scope", units[0]).as_str())
    );
    assert!(stops[0].contains(&String::from("--kill-whom=all")));
    let stdout: String = normalize_units(
        String::from_utf8_lossy(output.stdout.as_slice()).as_ref(),
        units.as_slice(),
    );
    for marker in strings(&expected["stdoutContains"]) {
        assert!(stdout.contains(marker.as_str()), "stdout was {stdout}");
    }
}

fn verification_fixture() -> Value {
    return read_fixture("verification-process-cases.json");
}

fn child_environment(scenario: &str) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(String::from("GATE_CHILD_SCENARIO"), scenario.to_owned());
    return environment;
}

#[test]
fn run_command_deadline_prints_bound_and_returns_within_ts_bound() {
    let fixture: Value = verification_fixture();
    let deadline_milliseconds: u64 = fixture["shortDeadlineMilliseconds"]
        .as_u64()
        .expect("short deadline");
    let elapsed_bound: u64 = fixture["deadlineElapsedBoundMilliseconds"]
        .as_u64()
        .expect("elapsed bound");
    let environment = child_environment("hang");
    let arguments: Vec<String> = vec![String::from("--eval")];
    let request = CommandRequest {
        program: env!("CARGO_BIN_EXE_gate_child_test_program"),
        args: arguments.as_slice(),
        capture: true,
        allow_failure: true,
        environment: Some(&environment),
        deadline: Some(Duration::from_millis(deadline_milliseconds)),
    };
    let started: Instant = Instant::now();
    let error = run_command(&request).expect_err("held command reaches its deadline");
    let elapsed: u64 = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    assert_eq!(
        error.name(),
        fixture["baseExpectedErrorName"].as_str().expect("base error name")
    );
    assert!(error.was_stopped_at_deadline());
    for part in strings(&fixture["expectedMessageParts"]) {
        assert!(error.message().contains(part.as_str()), "message was {}", error.message());
    }
    assert!(
        elapsed < elapsed_bound,
        "deadline stop took {elapsed} ms, over {elapsed_bound} ms"
    );
}

#[test]
fn run_verification_program_command_deadline_names_bound_and_returns_within_ts_bound() {
    let fixture: Value = verification_fixture();
    let deadline_milliseconds: i64 = fixture["shortDeadlineMilliseconds"]
        .as_i64()
        .expect("short deadline");
    let elapsed_bound: u64 = fixture["deadlineElapsedBoundMilliseconds"]
        .as_u64()
        .expect("elapsed bound");
    let request = ProgramCommandRequest {
        program: String::from(env!("CARGO_BIN_EXE_gate_child_test_program")),
        args: vec![String::from("--eval")],
        deadline_milliseconds: Some(deadline_milliseconds),
        capture: true,
        allow_failure: true,
    };
    let environment: Vec<(String, String)> = vec![(String::from("GATE_CHILD_SCENARIO"), String::from("hang"))];
    let mut output: ProcessProgramOutput = ProcessProgramOutput;
    let started: Instant = Instant::now();
    let error = run_verification_program_command_with(&request, Some(environment.as_slice()), &mut output)
        .expect_err("held command reaches its deadline");
    let elapsed: u64 = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    assert_eq!(
        error.name(),
        fixture["remoteExpectedErrorName"]
            .as_str()
            .expect("remote error name")
    );
    for part in strings(&fixture["expectedMessageParts"]) {
        assert!(error.message().contains(part.as_str()), "message was {}", error.message());
    }
    assert!(
        elapsed < elapsed_bound,
        "deadline stop took {elapsed} ms, over {elapsed_bound} ms"
    );
}

fn process_group_numbers(scratch_root: &Path, capture: bool, deadline_milliseconds: Option<u64>) -> (u32, u32) {
    let deadline_label: String = match deadline_milliseconds {
        Some(value) => value.to_string(),
        None => String::from("none"),
    };
    let marker: PathBuf = scratch_root.join(format!("pgrp-{capture}-{deadline_label}.txt"));
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("PROCESS_GROUP_FILE"),
        marker.to_string_lossy().into_owned(),
    );
    let script: String = String::from(
        "read stat < /proc/self/stat\nrest=${stat##*) }\nset -- $rest\nprintf '%s %s\\n' \"$$\" \"$3\" > \"$PROCESS_GROUP_FILE\"\n",
    );
    let arguments: Vec<String> = vec![String::from("-c"), script];
    let request = CommandRequest {
        program: "/bin/sh",
        args: arguments.as_slice(),
        capture,
        allow_failure: true,
        environment: Some(&environment),
        deadline: deadline_milliseconds.map(Duration::from_millis),
    };
    let outcome = run_command(&request).expect("process group probe succeeds");
    assert_eq!(outcome.status, Some(0));
    let text: String = fs::read_to_string(marker.as_path()).expect("process group marker reads");
    let words: Vec<&str> = text.split_whitespace().collect();
    assert_eq!(words.len(), 2, "marker text was {text}");
    let own: u32 = words[0].parse::<u32>().expect("own pid parses");
    let group: u32 = words[1].parse::<u32>().expect("group id parses");
    return (own, group);
}

#[test]
fn run_command_leads_process_group_exactly_when_a_deadline_is_given() {
    let fixture: Value = verification_fixture();
    let deadline_milliseconds: u64 = fixture["processGroupDeadlineMilliseconds"]
        .as_u64()
        .expect("process group deadline");
    let scratch = scratch_dir("assert-process-groups-");
    for capture in [true, false] {
        for bounded in [true, false] {
            let deadline: Option<u64> = if bounded {
                Some(deadline_milliseconds)
            } else {
                None
            };
            let (own, group) = process_group_numbers(scratch.path(), capture, deadline);
            if bounded {
                assert_eq!(own, group, "bounded capture={capture} must lead its group");
            } else {
                assert_ne!(own, group, "unbounded capture={capture} must share its group");
            }
        }
    }
}

#[test]
fn run_command_success_with_deadline_keeps_captured_stdout() {
    let fixture: Value = verification_fixture();
    let deadline_milliseconds: u64 = fixture["processGroupDeadlineMilliseconds"]
        .as_u64()
        .expect("deadline");
    let environment = child_environment("print-stdout");
    let arguments: Vec<String> = Vec::new();
    let request = CommandRequest {
        program: env!("CARGO_BIN_EXE_gate_child_test_program"),
        args: arguments.as_slice(),
        capture: true,
        allow_failure: false,
        environment: Some(&environment),
        deadline: Some(Duration::from_millis(deadline_milliseconds)),
    };
    let outcome = run_command(&request).expect("short command succeeds under a deadline");
    assert_eq!(outcome.status, Some(0));
    assert_eq!(
        outcome.stdout,
        fixture["deadlineSuccessOutput"]
            .as_str()
            .expect("success output")
    );
}

#[test]
fn run_command_nonzero_with_deadline_keeps_captured_stderr() {
    let fixture: Value = verification_fixture();
    let deadline_milliseconds: u64 = fixture["processGroupDeadlineMilliseconds"]
        .as_u64()
        .expect("deadline");
    let environment = child_environment("print-stderr-exit-2");
    let arguments: Vec<String> = Vec::new();
    let request = CommandRequest {
        program: env!("CARGO_BIN_EXE_gate_child_test_program"),
        args: arguments.as_slice(),
        capture: true,
        allow_failure: true,
        environment: Some(&environment),
        deadline: Some(Duration::from_millis(deadline_milliseconds)),
    };
    let outcome = run_command(&request).expect("allowed failure returns under a deadline");
    assert_eq!(
        outcome.status,
        Some(
            fixture["deadlineNonzeroStatus"]
                .as_u64()
                .expect("nonzero status")
                .try_into()
                .expect("status fits i32")
        )
    );
    assert_eq!(
        outcome.stderr,
        fixture["deadlineNonzeroStderr"]
            .as_str()
            .expect("nonzero stderr")
    );
}

struct KillPidOnDrop {
    pid: u32,
}

impl Drop for KillPidOnDrop {
    fn drop(&mut self) {
        if let Ok(raw) = i32::try_from(self.pid)
            && let Some(process_id) = rustix::process::Pid::from_raw(raw)
        {
            let _ignored: Result<(), rustix::io::Errno> =
                rustix::process::kill_process(process_id, rustix::process::Signal::KILL);
        }
    }
}

#[test]
fn run_command_releases_caller_at_deadline_when_escaped_child_holds_output() {
    let fixture: Value = verification_fixture();
    let deadline_milliseconds: u64 = fixture["escapedDeadlineMilliseconds"]
        .as_u64()
        .expect("escaped deadline");
    let elapsed_bound: u64 = fixture["escapedElapsedBoundMilliseconds"]
        .as_u64()
        .expect("escaped elapsed bound");
    let hold_seconds: u64 = fixture["escapedChildHoldSeconds"]
        .as_u64()
        .expect("escaped child hold seconds");
    let scratch = scratch_dir("assert-escaped-output-child-");
    let pid_file: PathBuf = scratch.path().join("escaped.pid");
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("ESCAPED_PID_FILE"),
        pid_file.to_string_lossy().into_owned(),
    );
    let pid_file_quoted: String = shell_single_quoted(pid_file.to_string_lossy().as_ref());
    let script: String = format!(
        "set -m\n/bin/sh -c 'printf \"%s\\n\" \"$$\" > {pid_file_quoted}; exec /bin/sleep {hold_seconds}' &\n/bin/sleep {hold_seconds}\n",
    );
    let arguments: Vec<String> = vec![String::from("-c"), script];
    let request = CommandRequest {
        program: "/bin/sh",
        args: arguments.as_slice(),
        capture: true,
        allow_failure: true,
        environment: Some(&environment),
        deadline: Some(Duration::from_millis(deadline_milliseconds)),
    };
    let started: Instant = Instant::now();
    let error = run_command(&request).expect_err("escape holder reaches the deadline");
    let elapsed: u64 = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    assert!(error.was_stopped_at_deadline());
    assert!(
        error
            .message()
            .contains(format!("was still running after {deadline_milliseconds} ms").as_str()),
        "message was {}",
        error.message()
    );
    assert!(
        elapsed < elapsed_bound,
        "caller was held {elapsed} ms, over {elapsed_bound} ms"
    );
    let pid_text: String = fs::read_to_string(pid_file.as_path()).expect("escaped pid file reads");
    let escaped_pid: u32 = pid_text.trim().parse::<u32>().expect("escaped pid parses");
    let escaped_guard = KillPidOnDrop {
        pid: escaped_pid,
    };
    let raw_pid: i32 = i32::try_from(escaped_pid).expect("pid fits i32");
    let process_id = rustix::process::Pid::from_raw(raw_pid).expect("pid is non-zero");
    assert!(
        rustix::process::test_kill_process(process_id).is_ok(),
        "escaped child should still be alive until test cleanup"
    );
    drop(escaped_guard);
}

#[test]
fn environment_builders_set_tmpdir_and_keep_path_and_inherited_values() {
    let fixture: Value = verification_fixture();
    let expected_tmpdir: &str = fixture["tmpdir"].as_str().expect("tmpdir");
    assert_eq!(PODMAN_BUILD_TEMP_DIRECTORY, expected_tmpdir);
    let environment = process_environment_with(TMPDIR_VARIABLE, PODMAN_BUILD_TEMP_DIRECTORY);
    assert_eq!(
        environment.get(TMPDIR_VARIABLE).map(String::as_str),
        Some(PODMAN_BUILD_TEMP_DIRECTORY)
    );
    let current_path: String = std::env::var("PATH").expect("test process has PATH");
    assert_eq!(
        environment.get("PATH").map(String::as_str),
        Some(current_path.as_str())
    );
    for (name, value) in std::env::vars() {
        if name != TMPDIR_VARIABLE {
            assert_eq!(environment.get(&name), Some(&value), "lost variable {name}");
        }
    }

    let scratch = scratch_dir("assert-build-environment-");
    let bin_directory: PathBuf = scratch.path().join("bin");
    let marker_path: PathBuf = scratch.path().join("built.marker");
    let log_path: PathBuf = scratch.path().join("build-environment.log");
    let script_path: PathBuf = bin_directory.join("podman");
    let inspect_output: &str = fixture["buildInspectOutput"]
        .as_str()
        .expect("inspect output");
    let script: String = format!(
        "#!/bin/sh\nif [ \"$1\" = \"image\" ]; then\n  if [ -f {} ]; then\n    printf '%s\\n' {}\n    exit 0\n  fi\n  exit 1\nfi\nif [ \"$1\" = \"build\" ]; then\n  printf '%s\\n%s\\n%s\\n' \"${{TMPDIR-<absent>}}\" \"${{GATE_CHILD_MARKER-<absent>}}\" \"${{PATH-<absent>}}\" > {}\n  : > {}\n  exit 0\nfi\nexit 1\n",
        shell_single_quoted(marker_path.to_string_lossy().as_ref()),
        shell_single_quoted(inspect_output),
        shell_single_quoted(log_path.to_string_lossy().as_ref()),
        shell_single_quoted(marker_path.to_string_lossy().as_ref())
    );
    write_executable_script(script_path.as_path(), script.as_str());
    let inherited_value: &str = fixture["inheritedMarkerValue"]
        .as_str()
        .expect("inherited marker value");
    let mut build_environment_map: BTreeMap<String, String> = BTreeMap::new();
    build_environment_map.insert(
        String::from("PATH"),
        bin_directory.to_string_lossy().into_owned(),
    );
    build_environment_map.insert(
        String::from("GATE_CHILD_MARKER"),
        inherited_value.to_owned(),
    );
    build_environment_map.insert(
        String::from("TMPDIR"),
        fixture["oldTmpdir"].as_str().expect("old tmpdir").to_owned(),
    );
    let limits_value: &Value = &fixture["limits"];
    let limits = ContainerLimits {
        memory: limits_value["memory"].as_str().expect("limit memory").to_owned(),
        cpus: limits_value["cpus"].as_f64().expect("limit cpus"),
        pids_limit: limits_value["pidsLimit"].as_u64().expect("limit pids"),
    };
    let source = PulledCachyos {
        cachyos_image: fixture["sourceImage"].as_str().expect("source image").to_owned(),
        cachyos_image_id: fixture["sourceImageId"]
            .as_str()
            .expect("source image id")
            .to_owned(),
    };
    let mut stderr: Vec<u8> = Vec::new();
    let base = ensure_end_to_end_base_writing(
        &EnsureBaseInput {
            limits: &limits,
            source: Some(&source),
            environment: Some(&build_environment_map),
        },
        &mut stderr,
    )
    .expect("derived base build succeeds");
    assert!(base.built);
    assert_eq!(
        base.id,
        fixture["buildImageId"].as_str().expect("built image id")
    );
    let logged: String = fs::read_to_string(log_path.as_path()).expect("build environment log reads");
    let logged_lines: Vec<&str> = logged.split('\n').collect();
    assert_eq!(logged_lines[0], expected_tmpdir);
    assert_eq!(logged_lines[1], inherited_value);
    assert_eq!(logged_lines[2], bin_directory.to_string_lossy());
}
