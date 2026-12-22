//! Controls for the branch task backend override,
//! the branch check against stand-ins,
//! the unpushed refusal,
//! the archive fallback and the everyday fetch path.
//!
//! Each case replays the TypeScript behavior recorded in
//! `fixtures/assert-branch-and-archive-handoffs/cases.json`
//! with disposable fixtures and an inert PATH.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await describe({ children: [ ...five it cases over stand-in mvm and node scripts ] });
//! ```

mod assert_branch_and_archive_handoffs_support;

use assert_branch_and_archive_handoffs_support::{
    CountingHooks,
    MVM_CALLS_ENV,
    RecordingRunner,
    create_branch_repository,
    create_unpushed_checkout,
    fixture,
    git_stdout,
    hook_lock_text,
    isolated_environment,
    make_folder,
    normalize_time_prefix,
    object_value,
    read_json_lines,
    scratch_root,
    strings_of,
    value_of_strings,
    write_file,
    write_mvm_stand_in,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackendKind,
    guest_backend_of,
};
use git_policy_cli_container_tests::remote_branch::{
    BranchRunOptions,
    main as run_branch_check,
};
use git_policy_cli_container_tests::remote_branch_commands::{
    MachineSlot,
    PlainRemoteBranchCommands,
    RemoteBranchCommands,
    RentedTaskRequest,
};
use git_policy_cli_container_tests::remote_machine_hooks_production::ProductionRemoteMachineHooks;
use git_policy_cli_container_tests::remote_machine_main::main as run_machine_call;
use git_policy_cli_container_tests::rented_commit_source::{
    RentedCommitSource,
    RentedFetchedCommit,
};
use serde_json::Value;
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// Environment variable that turns the child entry test into one isolated scenario.
const CHILD_STAGE: &str = "ASSERT_HANDOFFS_CHILD_MODE";
/// Exact test name the parent runs in its child process.
const CHILD_TEST_NAME: &str = "assert_branch_handoffs_child_scenario";

/// Sort JSON values by their canonical serialization so record order never decides a comparison.
fn sort_by_json(values: &mut [Value]) {
    values.sort_by_key(|value| return serde_json::to_string(value).expect("value serializes"));
}

/// The child entry runs one isolated scenario when the parent names it and is a no-op otherwise.
#[test]
fn assert_branch_handoffs_child_scenario() {
    let Ok(mode) = std::env::var(CHILD_STAGE) else {
        return;
    };
    match mode.as_str() {
        "unpushed" => run_unpushed_child(),
        other => panic!("unknown child stage {other}"),
    }
}

/// Run the unpushed refusal in an isolated process whose Git reads no host settings.
fn run_unpushed_child() {
    let root: String = std::env::var("ASSERT_HANDOFFS_CHILD_ROOT").expect("child root");
    let log_dir: String = std::env::var("ASSERT_HANDOFFS_CHILD_LOG_DIR").expect("child log dir");
    let result_path: String =
        std::env::var("ASSERT_HANDOFFS_CHILD_RESULT").expect("child result path");
    let argv: Vec<String> = ["check", "--backend", "beam", "zh-r1"]
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    let mut runner: RecordingRunner = RecordingRunner::new();
    let mut hooks: CountingHooks = CountingHooks::new();
    let mut report_lines: Vec<String> = Vec::new();
    let mut report = |line: &str| {
        report_lines.push(line.to_owned());
    };
    let mut written: String = String::new();
    let mut write = |text: &str| {
        written.push_str(text);
    };
    let result = run_machine_call(
        &mut runner,
        &mut hooks,
        argv.as_slice(),
        root.as_str(),
        Some(log_dir.as_str()),
        Some("fixedtokenforthetest"),
        None,
        &mut report,
        &mut write,
    );
    let outcome: Value = match result {
        Ok(status) => object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            ("status", Value::from(status)),
        ]),
        Err(failure) => {
            let name: &str = failure.name();
            let message: &str = failure.message();
            eprintln!("{name}: {message}");
            object_value(vec![
                ("kind", Value::String(String::from("error"))),
                ("name", Value::String(name.to_owned())),
                ("message", Value::String(message.to_owned())),
            ])
        }
    };
    let document: Value = object_value(vec![
        ("outcome", outcome),
        ("reportLines", value_of_strings(report_lines.as_slice())),
        ("runnerCalls", runner.call_values()),
        ("recipeCalls", Value::Array(runner.recipe_calls())),
        (
            "prepareCalls",
            Value::from(u64::try_from(hooks.prepare_calls).expect("prepare count fits")),
        ),
        (
            "snapshotCalls",
            Value::from(u64::try_from(hooks.snapshot_calls).expect("snapshot count fits")),
        ),
    ]);
    fs::write(
        result_path.as_str(),
        serde_json::to_string(&document).expect("child result serializes"),
    )
    .expect("child result is written");
}

/// The branch task must start the worktree script with the resolved backend and its words.
#[test]
fn rented_task_stand_in_receives_resolved_backend_and_args() {
    let document: Value = fixture();
    let expected: &Value = &document["cases"]["rentedTaskBackend"];
    let scratch = scratch_root("task-backend");
    let programs: PathBuf = scratch.path().join("programs");
    make_folder(programs.as_path());
    let worktree: PathBuf = scratch.path().join("worktree");
    write_file(
        worktree
            .join("package/git-policy/cli/package.json")
            .as_path(),
        "{\"type\":\"module\"}\n",
        0o600,
    );
    write_file(
        worktree
            .join("package/git-policy/cli/bin/native-rented-machine.ts")
            .as_path(),
        "import { writeFileSync } from 'node:fs'\nwriteFileSync(process.env.TASK_RECORD, JSON.stringify({ argv: process.argv.slice(2), MVM_BACKEND: process.env.MVM_BACKEND }))\n",
        0o600,
    );
    let record_path: PathBuf = scratch.path().join("task-record.json");
    let environment = isolated_environment(
        scratch.path(),
        programs.as_path(),
        &[
            ("MVM_BACKEND", String::from("beam")),
            (
                "TASK_RECORD",
                record_path.to_string_lossy().into_owned(),
            ),
        ],
    );
    let request = RentedTaskRequest {
        worktree: worktree.to_string_lossy().into_owned(),
        backend: guest_backend_of(GuestBackendKind::LocalBeamGcloud),
        action: String::from("check"),
        slot: MachineSlot::R1,
        machine: String::from("qa-r1"),
        filter_words: vec![String::from("a_filter")],
        environment: environment.clone(),
    };
    let commands: PlainRemoteBranchCommands = PlainRemoteBranchCommands::new();
    let answer = commands
        .rented_task(&request)
        .expect("the stand-in script runs");
    assert_eq!(
        i64::from(answer.status),
        expected["status"].as_i64().expect("status number")
    );
    assert!(!answer.timed_out);
    assert_eq!(answer.problem, None);
    assert_eq!(environment.get("MVM_BACKEND"), Some("beam"));
    let recorded_text: String =
        fs::read_to_string(record_path.as_path()).expect("task record is written");
    let recorded: Value =
        serde_json::from_str(recorded_text.as_str()).expect("task record is JSON");
    assert_eq!(recorded, expected["recorded"]);
}

/// The branch check runs every step through the worktree script and lands a green branch.
#[test]
fn branch_main_stand_in_runs_every_step_and_lands() {
    let document: Value = fixture();
    let expected: &Value = &document["cases"]["branchMain"];
    let scratch = scratch_root("branch-main");
    let programs: PathBuf = scratch.path().join("programs");
    make_folder(programs.as_path());
    write_mvm_stand_in(programs.as_path());
    let task_record: PathBuf = scratch.path().join("task-record.jsonl");
    write_file(task_record.as_path(), "", 0o600);
    let mvm_calls_path: PathBuf = scratch.path().join("mvm-calls.jsonl");
    write_file(mvm_calls_path.as_path(), "", 0o600);
    let environment = isolated_environment(
        scratch.path(),
        programs.as_path(),
        &[
            (
                "TASK_RECORD",
                task_record.to_string_lossy().into_owned(),
            ),
            (
                MVM_CALLS_ENV,
                mvm_calls_path.to_string_lossy().into_owned(),
            ),
        ],
    );
    let package_text: &str = "{\"type\":\"module\"}\n";
    let script_text: &str = r#"import { appendFileSync } from 'node:fs'
const args = process.argv.slice(2)
appendFileSync(process.env.TASK_RECORD, JSON.stringify({ argv: args, MVM_BACKEND: process.env.MVM_BACKEND }) + String.fromCharCode(10))
const action = args[0]
const machine = args[3] ?? ''
if (action === 'destroy') {
  process.stdout.write('destroyed on ' + machine + String.fromCharCode(10))
} else if (action === 'test' || action === 'test-binary') {
  process.stdout.write('ran on ' + machine + String.fromCharCode(10) + '     Summary [  24.057s] 290 tests run: 290 passed, 12356 skipped' + String.fromCharCode(10))
} else {
  process.stdout.write('ran on ' + machine + String.fromCharCode(10))
}
"#;
    let files: [(&str, &str); 2] = [
        ("package/git-policy/cli/package.json", package_text),
        (
            "package/git-policy/cli/bin/native-rented-machine.ts",
            script_text,
        ),
    ];
    let (main_path, _origin_path) =
        create_branch_repository(scratch.path(), &files, &environment);
    let settings_path: PathBuf = scratch.path().join("beam.json");
    let settings: Value = object_value(vec![
        ("branch", Value::String(String::from("fix/topic"))),
        ("letters", Value::String(String::from("qa"))),
        (
            "letters for the tests",
            Value::String(String::from("qb")),
        ),
        (
            "library",
            value_of_strings(&[String::from("")]),
        ),
        (
            "program",
            value_of_strings(&[String::from("")]),
        ),
        ("known", Value::Array(Vec::new())),
        ("land", Value::String(String::from("land-fixture.json"))),
        (
            "lints",
            value_of_strings(&[String::from("check"), String::from("clippy")]),
        ),
        ("merge main", Value::Bool(true)),
        ("one machine", Value::Bool(false)),
    ]);
    write_file(
        settings_path.as_path(),
        format!("{}\n", serde_json::to_string(&settings).expect("settings encode")).as_str(),
        0o600,
    );
    write_file(
        scratch.path().join("land-fixture.json").as_path(),
        "{\"find\":\"fix/topic\"}\n",
        0o600,
    );
    let landing_path: PathBuf = scratch.path().join("landing-stand-in.ts");
    write_file(
        landing_path.as_path(),
        "import { writeFileSync } from 'node:fs'\nconst land = process.argv[2]\nwriteFileSync(land + '.ran', 'ran')\nconsole.log('bundles exit 0 ')\nconsole.log('LANDED fix/topic')\n",
        0o600,
    );
    let printed: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let print = |line: String| {
        printed.borrow_mut().push(line);
    };
    let mut now = || return 1_700_000_000_000_i64;
    let mut sleep = |_milliseconds: u64| {};
    let log_directory: PathBuf = scratch.path().join("step-logs");
    let log_directory_text: String = log_directory.to_string_lossy().into_owned();
    let mut options = BranchRunOptions {
        root: main_path.to_string_lossy().into_owned(),
        environment: environment.clone(),
        landing_command: Some(vec![
            String::from("node"),
            landing_path.to_string_lossy().into_owned(),
        ]),
        print: &print,
        now: &mut now,
        sleep: &mut sleep,
        log_directory: Some(log_directory_text),
    };
    let commands: PlainRemoteBranchCommands = PlainRemoteBranchCommands::new();
    let settings_word: Vec<String> = vec![settings_path.to_string_lossy().into_owned()];
    let status = run_branch_check(settings_word.as_slice(), &commands, &mut options)
        .expect("green branch check returns");
    assert_eq!(
        i64::from(status),
        expected["status"].as_i64().expect("status number")
    );
    let mut printed_lines: Vec<String> = printed
        .borrow()
        .iter()
        .map(|line| return normalize_time_prefix(line.as_str()))
        .collect();
    printed_lines.sort();
    let mut expected_printed: Vec<String> = strings_of(&expected["printedSorted"]);
    expected_printed.sort();
    assert_eq!(printed_lines, expected_printed);
    let mut task_records: Vec<Value> = read_json_lines(task_record.as_path());
    sort_by_json(&mut task_records);
    let mut expected_records: Vec<Value> = expected["taskRecordsSorted"]
        .as_array()
        .expect("task records array")
        .clone();
    sort_by_json(&mut expected_records);
    assert_eq!(task_records, expected_records);
    let mvm_calls: Vec<Value> = read_json_lines(mvm_calls_path.as_path());
    assert_eq!(Value::Array(mvm_calls), expected["mvmCalls"]);
    let remote: String = git_stdout(
        main_path.as_path(),
        &["ls-remote", "origin", "refs/heads/fix/topic"],
        &environment,
    );
    let head: String = git_stdout(
        main_path.as_path(),
        &["rev-parse", "fix/topic"],
        &environment,
    );
    let remote_prefix: String = remote.chars().take(40).collect();
    let head_prefix: String = head.trim().chars().take(40).collect();
    assert_eq!(remote_prefix, head_prefix);
    assert_eq!(expected["originMatchesHead"].as_bool(), Some(true));
    let listed: String = git_stdout(
        main_path.as_path(),
        &["worktree", "list", "--porcelain"],
        &environment,
    );
    let worktree_count: u64 = listed
        .split("\n\n")
        .filter(|block| return !block.trim().is_empty())
        .count()
        .try_into()
        .expect("worktree count fits");
    assert_eq!(
        worktree_count,
        expected["worktreeCount"].as_u64().expect("worktree count")
    );
    let landing_log: String = fs::read_to_string(scratch.path().join("land-fixture.log"))
        .expect("landing log is written");
    assert_eq!(landing_log, expected["landingLog"].as_str().expect("landing log"));
    assert_eq!(
        scratch.path().join("land-fixture.json.ran").exists(),
        expected["landingRan"].as_bool().expect("landing marker")
    );
    let mut step_log_values = serde_json::Map::new();
    let mut names: Vec<String> = fs::read_dir(log_directory.as_path())
        .expect("step log folder exists")
        .map(|entry| return entry.expect("step log entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    for name in names {
        let text: String = fs::read_to_string(log_directory.join(name.as_str()))
            .expect("step log is readable");
        step_log_values.insert(name, Value::String(text));
    }
    assert_eq!(Value::Object(step_log_values), expected["stepLogs"]);
}

/// The unpushed refusal names the push command before any provider call is made.
#[test]
fn unpushed_checkout_refuses_before_any_provider_call() {
    let document: Value = fixture();
    let expected: &Value = &document["cases"]["unpushedRefusal"];
    let scratch = scratch_root("unpushed-refusal");
    let programs: PathBuf = scratch.path().join("programs");
    make_folder(programs.as_path());
    write_mvm_stand_in(programs.as_path());
    let mvm_calls_path: PathBuf = scratch.path().join("mvm-calls.jsonl");
    write_file(mvm_calls_path.as_path(), "", 0o600);
    let environment = isolated_environment(
        scratch.path(),
        programs.as_path(),
        &[
            (
                MVM_CALLS_ENV,
                mvm_calls_path.to_string_lossy().into_owned(),
            ),
        ],
    );
    let (checkout, commit) = create_unpushed_checkout(scratch.path(), &environment);
    let log_dir: PathBuf = scratch.path().join("logs");
    let result_path: PathBuf = scratch.path().join("child-result.json");
    let mut child_environment = environment.clone();
    child_environment.insert(CHILD_STAGE, "unpushed");
    child_environment.insert(
        "ASSERT_HANDOFFS_CHILD_ROOT",
        checkout.to_string_lossy().into_owned(),
    );
    child_environment.insert(
        "ASSERT_HANDOFFS_CHILD_LOG_DIR",
        log_dir.to_string_lossy().into_owned(),
    );
    child_environment.insert(
        "ASSERT_HANDOFFS_CHILD_RESULT",
        result_path.to_string_lossy().into_owned(),
    );
    let mut command = Command::new(std::env::current_exe().expect("test executable path"));
    command.args(["--exact", CHILD_TEST_NAME, "--nocapture"]);
    command.env_clear();
    for (name, value) in child_environment.iter() {
        command.env(name, value);
    }
    let output = command.output().expect("isolated child runs");
    assert!(
        output.status.success(),
        "child scenario failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result_text: String =
        fs::read_to_string(result_path.as_path()).expect("child result file exists");
    let result: Value =
        serde_json::from_str(result_text.as_str()).expect("child result is JSON");
    assert_eq!(
        result["outcome"]["kind"],
        Value::String(String::from("error"))
    );
    let caught: &Value = &expected["caught"];
    assert_eq!(result["outcome"]["name"], caught["name"]);
    let message: String = result["outcome"]["message"]
        .as_str()
        .expect("failure message text")
        .to_owned();
    let normalized: String = message.replace(commit.as_str(), "<commit>");
    assert_eq!(normalized, caught["message"].as_str().expect("caught message"));
    assert_eq!(result["reportLines"], Value::Array(Vec::new()));
    assert_eq!(result["runnerCalls"], Value::Array(Vec::new()));
    assert_eq!(result["recipeCalls"], Value::Array(Vec::new()));
    assert_eq!(result["prepareCalls"], Value::from(0));
    assert_eq!(result["snapshotCalls"], Value::from(0));
    assert_eq!(
        Value::Array(read_json_lines(mvm_calls_path.as_path())),
        expected["mvmCalls"]
    );
    let stderr_text: String = String::from_utf8_lossy(&output.stderr).into_owned();
    let refusal_lines: Vec<&str> = stderr_text
        .lines()
        .filter(|line| return !line.is_empty())
        .collect();
    assert_eq!(refusal_lines.len(), 1);
    let caught_name: &str = caught["name"].as_str().expect("caught name");
    assert_eq!(refusal_lines[0], format!("{caught_name}: {message}"));
}

/// The archive fallback prints its reason once and a failed recipe create ends the call.
#[test]
fn archive_fallback_prints_one_reason_and_fails_recipe_create() {
    let document: Value = fixture();
    let expected: &Value = &document["cases"]["archiveFallbackFailure"];
    let scratch = scratch_root("archive-fallback");
    let log_dir: PathBuf = scratch.path().join("logs");
    let mut runner: RecordingRunner = RecordingRunner::new();
    runner.fail_recipe_step("create", "zh-r1", 1);
    let mut hooks: CountingHooks = CountingHooks::new();
    let argv: Vec<String> = ["check", "--backend", "beam", "zh-r1"]
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    let reason: &str =
        "the remote did not answer, so this call pushes the worktree snapshot as before";
    let mut report_lines: Vec<String> = Vec::new();
    let mut report = |line: &str| {
        report_lines.push(line.to_owned());
    };
    let mut written: String = String::new();
    let mut write = |text: &str| {
        written.push_str(text);
    };
    let result = run_machine_call(
        &mut runner,
        &mut hooks,
        argv.as_slice(),
        scratch.path().to_string_lossy().as_ref(),
        Some(log_dir.to_string_lossy().as_ref()),
        Some("fixedtokenforthetest"),
        Some(RentedCommitSource::Push {
            reason: reason.to_owned(),
        }),
        &mut report,
        &mut write,
    );
    let failure = result.expect_err("failed recipe create ends the call");
    assert_eq!(failure.name(), expected["caught"]["name"].as_str().expect("failure name"));
    assert_eq!(
        failure.message(),
        expected["caught"]["message"]
            .as_str()
            .expect("failure message")
    );
    let expected_errors: Vec<String> = strings_of(&expected["errors"]);
    assert_eq!(report_lines, expected_errors);
    let fallback_line: String = format!("git-policy rented machine: {reason}");
    assert_eq!(
        report_lines
            .iter()
            .filter(|line| return line.as_str() == fallback_line.as_str())
            .count(),
        1
    );
    assert_eq!(
        Value::Array(runner.mvm_call_values()),
        expected["mvmCalls"]
    );
    assert_eq!(
        Value::Array(runner.recipe_calls()),
        expected["recipeStepsAndNames"]
    );
    assert_eq!(hooks.prepare_calls, 0);
    assert_eq!(hooks.snapshot_calls, 0);
    assert_eq!(written, "");
}

/// The everyday fetch path checks out the commit and pushes no worktree archive.
#[test]
fn everyday_fetch_path_skips_archive_and_checks_out_commit() {
    let document: Value = fixture();
    let expected: &Value = &document["cases"]["fetchPath"];
    let scratch = scratch_root("fetch-path");
    let log_dir: PathBuf = scratch.path().join("logs");
    let lock_path: PathBuf = scratch.path().join("chromapm.lock.json");
    write_file(
        lock_path.as_path(),
        format!("{}\n", hook_lock_text()).as_str(),
        0o600,
    );
    let mut runner: RecordingRunner = RecordingRunner::new();
    let mut hooks: ProductionRemoteMachineHooks =
        ProductionRemoteMachineHooks::with_lock_path(Some(
            lock_path.to_string_lossy().into_owned(),
        ));
    let commit: String = "1".repeat(40);
    let fetched = RentedFetchedCommit {
        commit: commit.clone(),
        remote_url: String::from("https://example.invalid/owner/repo.git"),
    };
    let argv: Vec<String> = ["check", "--backend", "beam", "zh-r1"]
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    let mut report_lines: Vec<String> = Vec::new();
    let mut report = |line: &str| {
        report_lines.push(line.to_owned());
    };
    let mut written: String = String::new();
    let mut write = |text: &str| {
        written.push_str(text);
    };
    let result = run_machine_call(
        &mut runner,
        &mut hooks,
        argv.as_slice(),
        scratch.path().to_string_lossy().as_ref(),
        Some(log_dir.to_string_lossy().as_ref()),
        Some("fixedtokenforthetest"),
        Some(RentedCommitSource::Fetch {
            fetched,
        }),
        &mut report,
        &mut write,
    );
    let status = result.expect("fetch call returns");
    assert_eq!(
        i64::from(status),
        expected["status"].as_i64().expect("status number")
    );
    let expected_errors: Vec<String> = strings_of(&expected["errors"]);
    assert_eq!(report_lines, expected_errors);
    assert!(
        !report_lines
            .iter()
            .any(|line| return line.contains("pushing the worktree snapshot"))
    );
    assert_eq!(
        Value::Array(runner.recipe_calls()),
        expected["recipeCalls"]
    );
    let pushes = runner.mvm_pushes();
    assert!(
        !pushes.is_empty(),
        "the fetch path still pushes its detached script files"
    );
    assert_eq!(
        pushes.len() as u64,
        expected["pushCount"].as_u64().expect("push count")
    );
    for push in &pushes {
        assert!(
            !push.args.join(" ").contains("subject.tar.gz"),
            "a fetch-path push must not carry the worktree archive: {:?}",
            push.args
        );
    }
    assert_eq!(expected["pushesMentionArchive"].as_bool(), Some(false));
    assert!(
        runner
            .calls
            .iter()
            .all(|call| return call.program != "tar")
    );
    let fetch_step_path: PathBuf = log_dir
        .join("rented-fetch-fixedtokenforthetest.log.step.sh");
    let fetch_step: String =
        fs::read_to_string(fetch_step_path.as_path()).expect("fetch step script is written");
    let fetch_step_has_commit: bool = fetch_step.contains("fetch --quiet --depth=1 origin")
        && fetch_step.contains(commit.as_str())
        && fetch_step.contains(&format!("RENTED-MACHINE: checked out commit {commit}"));
    assert_eq!(
        fetch_step_has_commit,
        expected["fetchStepHasCommit"]
            .as_bool()
            .expect("fetch step expectation")
    );
    let action_step_path: PathBuf =
        log_dir.join("rented-action-check-fixedtokenforthetest.log.step.sh");
    let action_step: String = fs::read_to_string(action_step_path.as_path())
        .expect("action step script is written");
    let action_step_has_checkout: bool =
        action_step.contains("fetch --quiet --depth=1 origin")
            && action_step.contains(commit.as_str())
            && action_step.contains(
                "git -C /home/ubuntu/git-policy-cli-rented/repository fetch",
            );
    assert_eq!(
        action_step_has_checkout,
        expected["actionStepHasCheckout"]
            .as_bool()
            .expect("action checkout expectation")
    );
    let action_step_has_tar_extract: bool =
        action_step.contains("tar --extract --gzip --file");
    assert_eq!(
        action_step_has_tar_extract,
        expected["actionStepHasTarExtract"]
            .as_bool()
            .expect("action tar expectation")
    );
    let action_step_has_check_words: bool = action_step.contains("cargo")
        && action_step.contains("check")
        && action_step.contains("--locked")
        && action_step.contains("--offline")
        && action_step.contains("--all-targets");
    assert_eq!(
        action_step_has_check_words,
        expected["actionStepHasCheckWords"]
            .as_bool()
            .expect("action cargo words expectation")
    );
    assert_eq!(written, "");
}
