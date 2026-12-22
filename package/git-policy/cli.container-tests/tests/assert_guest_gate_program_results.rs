//! Behavioral controls for the rented gate scripts,
//! gate program and gate call
//! results compared with the active TypeScript suites of issue 6360.

#[path = "assert_guest_gate_program_results_support/mod.rs"]
mod support;

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::Command;

use git_policy_cli_container_tests::gate_manifest_fixture_root;
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    guest_backend_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::remote_prepare_downloaded_release_constants::RENTED_MACHINE_ACCOUNT;
use git_policy_cli_container_tests::remote_prepare_gate_script_words::{
    CHECK_PROGRAM_WORDS,
    LAUNCHER_PATH_NODE_SCRIPT,
    RENTED_GATE_CHECK_TASKS,
    RENTED_GATE_CHECKS_LOG,
    line_as_the_account,
    words_line_of,
};
use git_policy_cli_container_tests::remote_prepare_gate_scripts::{
    checks_script_of,
    gate_script_of,
};
use git_policy_cli_container_tests::remote_prepare_machine_constants::RENTED_REPOSITORY_DIR;
use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_gate::{
    RemoteGateCall,
    RemoteGateEnvironment,
    remote_gate_main,
};
use git_policy_cli_container_tests::remote_verdict_machine_operations::RemoteGateMachineOperations;
use git_policy_cli_container_tests::remote_verdict_program::GATE_SCRATCH_ROOT;
use git_policy_cli_container_tests::remote_verdict_program_bounds;
use git_policy_cli_container_tests::remote_verdict_run::run_the_checks;
use git_policy_cli_container_tests::remote_verdict_script_constants::{
    GATE_SNAPSHOT_ARCHIVE,
    RENTED_MACHINE_ROOT,
};
use git_policy_cli_container_tests::remote_verdict_verdict::checks_answer_lines_of;
use git_policy_cli_container_tests::rented_commit_shell_quote::shell_quote;
use git_policy_cli_container_tests::rented_commit_source::{
    RentedCommitSource,
    RentedFetchedCommit,
};
use git_policy_cli_container_tests::rented_options_guest_backend_kind::GuestBackendKind as SizingKind;
use git_policy_cli_container_tests::rented_options_machine_image::{
    RENTED_GATE_GUEST_IMAGE,
    gate_machine_create_words,
    gate_machine_kernel_line_of,
};
use serde_json::Value;

use support::build_manifest::{
    ordered_positions,
    source_text_of,
    target_args_of,
};
use support::fixture_json::{
    load_cases,
    object_value,
    string_array,
    string_list,
    text,
};
use support::paths::{
    repository_root,
    scratch_dir,
};
use support::recording::RecordingConsole;
use support::standins::{
    CasePaths,
    activate_standins,
    calls_of_program,
    copy_answer,
    lock_stand_ins,
    machine_with_outputs,
    read_calls,
    status_answer,
    stderr_answer,
    stdout_answer,
};

/// The stand-in commit checked out by fetch-sourced production calls.
const FIXTURE_COMMIT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// The stand-in anonymous remote URL of the fetched commit.
const FIXTURE_REMOTE_URL: &str = "https://example.invalid/repo.git";

/// The reason a push-sourced production call prints.
const FIXTURE_PUSH_REASON: &str = "fixture commit source";

/// The provider listing failure line recorded by the TypeScript case.
const PROVIDER_500_PATH: &str = "/v1/cloud/project/<project>/instance";

/// The default OVH catalogue flavor used by fixture refusals.
const FIXTURE_OVH_FLAVOR: &str = "c3-16-flex";

/// Build one fetch-sourced production gate call over disposable folders.
fn fetched_gate_call(
    argv: Vec<String>,
    paths: &CasePaths,
    backend_env: Option<&str>,
) -> RemoteGateCall {
    return RemoteGateCall {
        argv,
        root: paths.root.path().join("worktree"),
        log_dir: paths.logs.clone(),
        commit_source: Some(RentedCommitSource::Fetch {
            fetched: RentedFetchedCommit {
                commit: FIXTURE_COMMIT.to_owned(),
                remote_url: FIXTURE_REMOTE_URL.to_owned(),
            },
        }),
        environment: RemoteGateEnvironment {
            backend_env: backend_env.map(str::to_owned),
            ovh_flavor_env: None,
            provider_records_directory: paths.root.path().join("provider-records"),
        },
    };
}

/// Build one push-sourced production gate call over disposable folders.
fn pushed_gate_call(
    argv: Vec<String>,
    paths: &CasePaths,
    backend_env: Option<&str>,
) -> RemoteGateCall {
    return RemoteGateCall {
        argv,
        root: paths.root.path().join("worktree"),
        log_dir: paths.logs.clone(),
        commit_source: Some(RentedCommitSource::Push {
            reason: FIXTURE_PUSH_REASON.to_owned(),
        }),
        environment: RemoteGateEnvironment {
            backend_env: backend_env.map(str::to_owned),
            ovh_flavor_env: None,
            provider_records_directory: paths.root.path().join("provider-records"),
        },
    };
}

/// Build the stand-in answer sets for a fetch-sourced whole gate call.
fn gate_fetch_answers(cases: &Value) -> Value {
    let gate: &Value = &cases["gateSuccess"];
    let kernel_line: String = format!("{}\n", text(gate, "kernelRelease"));
    let mvm_answers: Vec<Value> = vec![
        stdout_answer(0, ""),
        status_answer(0),
        status_answer(0),
        status_answer(0),
        stdout_answer(0, "DONE=0\n"),
        status_answer(0),
        status_answer(0),
        status_answer(0),
        stdout_answer(0, "DONE=0\n"),
        stdout_answer(0, kernel_line.as_str()),
        status_answer(0),
        status_answer(0),
        status_answer(0),
        stdout_answer(0, "DONE=0\n"),
        status_answer(0),
        status_answer(0),
        status_answer(0),
        stdout_answer(0, "DONE=0\n"),
        copy_answer(0, text(gate, "gateLog")),
        copy_answer(0, text(gate, "samples")),
        copy_answer(0, text(gate, "timeline")),
        copy_answer(0, text(gate, "checksLog")),
    ];
    return object_value(vec![
        ("mvm", Value::Array(mvm_answers)),
        ("node", Value::Array(vec![status_answer(0)])),
    ]);
}

/// Build the stand-in answer sets for a fetch-sourced checks call.
fn checks_fetch_answers(cases: &Value) -> Value {
    let checks: &Value = &cases["checksCall"];
    let kernel_line: String = format!("{}\n", text(checks, "kernelRelease"));
    let mvm_answers: Vec<Value> = vec![
        stdout_answer(0, ""),
        status_answer(0),
        status_answer(0),
        status_answer(0),
        stdout_answer(0, "DONE=0\n"),
        status_answer(0),
        status_answer(0),
        status_answer(0),
        stdout_answer(0, "DONE=0\n"),
        stdout_answer(0, kernel_line.as_str()),
        status_answer(0),
        status_answer(0),
        status_answer(0),
        stdout_answer(0, "DONE=0\n"),
        status_answer(0),
        status_answer(0),
        status_answer(0),
        stdout_answer(0, "DONE=0\n"),
        copy_answer(0, text(checks, "checksLog")),
    ];
    return object_value(vec![
        ("mvm", Value::Array(mvm_answers)),
        ("node", Value::Array(vec![status_answer(0)])),
    ]);
}

/// Find the quotes that spell a quoted `node_modules` path in one text.
fn quoted_node_modules_quotes(text_value: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for quote in ["'", "\"", "`"] {
        let needle: String = format!("{quote}node_modules");
        if text_value.contains(needle.as_str()) {
            found.push(quote.to_owned());
        }
    }
    return found;
}

/// Spell one script line as the step file's shell quoting writes it.
fn as_written_in_step_file(line: &str) -> String {
    let quoted: String = shell_quote(line);
    return quoted[1..quoted.len() - 1].to_owned();
}

/// Check a console printed every expected line and no forbidden text.
fn assert_console_lines(
    console: &RecordingConsole,
    expected: &[String],
    forbidden: &[String],
) {
    assert_eq!(console.stdout, expected);
    let joined: String = console.stdout.join("\n");
    for needle in forbidden {
        assert!(
            !joined.contains(needle.as_str()),
            "stdout must not hold {needle:?}"
        );
    }
}

#[test]
fn gate_scripts_give_both_scripts_the_launcher_computed_checkout_path_entries() {
    let cases: Value = load_cases();
    let launcher: &Value = &cases["launcherPath"];
    let declaration_relative: &str = text(launcher, "declarationRelativePath");
    let expected_relative: Vec<String> = string_list(&launcher["expectedPathEntries"]);

    let repo_root: PathBuf = repository_root();
    let scratch = scratch_dir("launcher-path");
    let checkout: PathBuf = scratch.path().join("checkout");
    fs::create_dir_all(checkout.join("package/environment/launcher"))
        .expect("declaration folder is made");
    fs::create_dir_all(checkout.join("node_modules/@monochromatic-dev"))
        .expect("module folder is made");
    fs::create_dir_all(checkout.join("node_modules/.bin")).expect("bin folder is made");
    fs::copy(
        repo_root.join(declaration_relative),
        checkout.join(declaration_relative),
    )
    .expect("declaration is copied");
    symlink(
        repo_root.join("package/environment/launcher"),
        checkout.join("node_modules/@monochromatic-dev/environment-launcher"),
    )
    .expect("launcher package link is made");

    let home: PathBuf = scratch.path().join("home");
    fs::create_dir_all(home.as_path()).expect("home folder is made");
    let output = Command::new("node")
        .args([
            "--input-type=module-typescript",
            "-e",
            LAUNCHER_PATH_NODE_SCRIPT,
        ])
        .current_dir(checkout.as_path())
        .env("HOME", home.as_path())
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .output()
        .expect("node starts");
    assert!(
        output.status.success(),
        "launcher script failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let printed: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let entries: Vec<&str> = printed.split(':').collect();
    let expected_absolute: Vec<String> = expected_relative
        .iter()
        .map(|entry| {
            return checkout
                .join(entry.as_str())
                .to_string_lossy()
                .into_owned();
        })
        .collect();
    let expected_slices: Vec<&str> = expected_absolute
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(&entries[..expected_absolute.len()], expected_slices.as_slice());
    for entry in &expected_absolute {
        assert!(
            entries.contains(&entry.as_str()),
            "missing path entry {entry}"
        );
    }
    let node_modules_bin: String = checkout
        .join("node_modules/.bin")
        .to_string_lossy()
        .into_owned();
    assert!(entries.contains(&node_modules_bin.as_str()));

    let gate: String = gate_script_of("/mnt/shared/subject.tar.gz", 900, None);
    let checks: String = checks_script_of("/mnt/shared/gate-subject.tar.gz", 900, None);
    for script in [&gate, &checks] {
        let install_at: usize = script
            .find("pnpm install --frozen-lockfile")
            .expect("install line");
        let path_at: usize = script
            .find(LAUNCHER_PATH_NODE_SCRIPT)
            .expect("launcher path line");
        let pants_at: usize = script
            .find("pants --no-pantsd export-codegen //package/environment/launcher:build")
            .expect("launcher build line");
        assert!(path_at > install_at);
        assert!(pants_at > path_at);
    }
}

#[test]
fn ported_gate_program_sources_spell_no_quoted_node_modules_path() {
    let cases: Value = load_cases();
    let sources: Vec<String> = string_list(&cases["gateProgramSources"]);
    assert!(!sources.is_empty());

    let planted: String = [
        "'node_modules",
        "\"node_modules",
        "`node_modules",
    ]
    .join("\n");
    assert_eq!(
        quoted_node_modules_quotes(planted.as_str()),
        vec![
            String::from("'"),
            String::from("\""),
            String::from("`"),
        ]
    );

    let mut found: Vec<String> = Vec::new();
    for relative in &sources {
        let source: String = source_text_of(relative.as_str());
        for quote in quoted_node_modules_quotes(source.as_str()) {
            if !found.contains(&quote) {
                found.push(quote);
            }
        }
    }
    assert_eq!(found, Vec::<String>::new());
    assert!(GATE_SCRATCH_ROOT.starts_with(format!("{RENTED_MACHINE_ROOT}/").as_str()));
    assert!(!GATE_SCRATCH_ROOT.contains("node_modules"));
}

#[test]
fn gate_programs_share_the_ordered_step_list_and_build_target_runs_the_workstation_program() {
    let cases: Value = load_cases();
    let gate_steps: &Value = &cases["gateSteps"];
    let target: &str = text(gate_steps, "buildTarget");
    let expected_args: Vec<String> = string_list(&gate_steps["buildTargetArgs"]);
    assert_eq!(target_args_of(target), expected_args);

    let workstation_sources: Vec<String> = string_list(&gate_steps["workstationSources"]);
    let rented_sources: Vec<String> = string_list(&gate_steps["rentedSources"]);
    let mut workstation_text: String = String::new();
    for relative in &workstation_sources {
        workstation_text.push_str(source_text_of(relative.as_str()).as_str());
        workstation_text.push('\n');
    }
    let mut rented_text: String = String::new();
    for relative in &rented_sources {
        rented_text.push_str(source_text_of(relative.as_str()).as_str());
        rented_text.push('\n');
    }
    for module in gate_steps["sharedModules"]
        .as_array()
        .expect("shared module list")
    {
        for token in string_list(&module["workstation"]) {
            assert!(
                workstation_text.contains(token.as_str()),
                "workstation program lacks {token}"
            );
        }
        for token in string_list(&module["rented"]) {
            assert!(
                rented_text.contains(token.as_str()),
                "rented program lacks {token}"
            );
        }
    }

    let mut workstation_tokens: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut rented_tokens: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for stage in gate_steps["orderedStages"]
        .as_array()
        .expect("ordered stage list")
    {
        let workstation_source: String = text(stage, "workstationSource").to_owned();
        let workstation_token: String = text(stage, "workstationToken").to_owned();
        workstation_tokens
            .entry(workstation_source)
            .or_default()
            .push(workstation_token);
        let rented_source: String = text(stage, "rentedSource").to_owned();
        let rented_token: String = text(stage, "rentedToken").to_owned();
        rented_tokens
            .entry(rented_source)
            .or_default()
            .push(rented_token);
    }
    for (relative, tokens) in workstation_tokens {
        let source: String = source_text_of(relative.as_str());
        let refs: Vec<&str> = tokens.iter().map(String::as_str).collect();
        assert!(
            ordered_positions(source.as_str(), refs.as_slice()).is_some(),
            "workstation stages are out of order in {relative}"
        );
        let mut reversed: Vec<&str> = refs.clone();
        reversed.reverse();
        assert!(ordered_positions(source.as_str(), reversed.as_slice()).is_none());
    }
    for (relative, tokens) in rented_tokens {
        let source: String = source_text_of(relative.as_str());
        let refs: Vec<&str> = tokens.iter().map(String::as_str).collect();
        assert!(
            ordered_positions(source.as_str(), refs.as_slice()).is_some(),
            "rented stages are out of order in {relative}"
        );
        let mut reversed: Vec<&str> = refs.clone();
        reversed.reverse();
        assert!(ordered_positions(source.as_str(), reversed.as_slice()).is_none());
    }

    assert_eq!(
        gate_manifest_fixture_root::fixture_root_arguments(),
        remote_verdict_program_bounds::fixture_root_arguments()
    );
}

#[test]
fn checks_script_lines_write_each_check_end_mark_for_a_red_verdict() {
    let cases: Value = load_cases();
    let marks: &Value = &cases["checkMarks"];
    let statuses: Vec<i64> = marks["statuses"]
        .as_array()
        .expect("status list")
        .iter()
        .map(|item| return item.as_i64().expect("status number"))
        .collect();
    assert_eq!(statuses, vec![7, 0, 1]);

    let scratch = scratch_dir("check-marks");
    let log_path: PathBuf = scratch.path().join("checks.log");
    let log_path_text: String = log_path.to_string_lossy().into_owned();
    let checks_script: String =
        checks_script_of("/mnt/shared/gate-subject.tar.gz", 900, None);
    let lines: Vec<&str> = checks_script.split('\n').collect();
    let standin_words: [String; 3] = [
        String::from("sh -c 'printf \"%s\\n\" \"a stand-in test that fails\"; exit 7'"),
        String::from("sh -c 'printf \"%s\\n\" \"a stand-in type check that passes\"'"),
        String::from("sh -c 'printf \"%s\\n\" \"a stand-in lint that warns\"; exit 1'"),
    ];
    let check_lines: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| return line.starts_with("( set -o pipefail"))
        .collect();
    assert_eq!(check_lines.len(), RENTED_GATE_CHECK_TASKS.len());
    let mut rewritten_checks: Vec<String> = Vec::new();
    for line in check_lines {
        let task_index: usize = RENTED_GATE_CHECK_TASKS
            .iter()
            .position(|task| return line.contains(format!("'{task}'").as_str()))
            .expect("check line names its task");
        let task: &str = RENTED_GATE_CHECK_TASKS[task_index];
        let mut words: Vec<&str> = CHECK_PROGRAM_WORDS.to_vec();
        words.push(task);
        let command: String = words_line_of(words.as_slice());
        let account_line: String =
            line_as_the_account(format!("timeout 900 {command}").as_str());
        let standin: &str = standin_words[task_index].as_str();
        let repository_cd: String = format!("cd '{RENTED_REPOSITORY_DIR}'");
        let scratch_cd: String = format!("cd '{}'", scratch.path().to_string_lossy());
        let rewritten: String = line
            .replace(repository_cd.as_str(), scratch_cd.as_str())
            .replace(account_line.as_str(), standin);
        assert!(rewritten.contains(standin), "stand-in must replace the check");
        rewritten_checks.push(rewritten);
    }
    let truncate_line: String = format!(": > {RENTED_GATE_CHECKS_LOG}");
    let before_the_checks: Vec<String> = vec![
        lines
            .iter()
            .copied()
            .find(|line| return line.starts_with(truncate_line.as_str()))
            .expect("checks log truncation line")
            .to_owned(),
        lines
            .iter()
            .copied()
            .find(|line| return *line == "checks_process=''")
            .expect("checks process list line")
            .to_owned(),
    ];
    assert_eq!(before_the_checks.len(), 2);
    let after_the_checks: Vec<String> = lines
        .iter()
        .copied()
        .filter(|line| {
            return line.starts_with("for checks_pid in $checks_process")
                || line.starts_with("checks_failed=")
                || line.starts_with("if ! grep --quiet")
                || *line == "exit \"$checks_failed\"";
        })
        .map(str::to_owned)
        .collect();
    assert_eq!(after_the_checks.len(), 3 + RENTED_GATE_CHECK_TASKS.len());
    let mut script_lines: Vec<String> = vec![
        String::from("#!/usr/bin/env bash"),
        String::from("set -eu"),
    ];
    script_lines.extend(before_the_checks);
    script_lines.extend(rewritten_checks);
    script_lines.extend(after_the_checks);
    let script_text: String = script_lines
        .join("\n")
        .replace(RENTED_GATE_CHECKS_LOG, log_path_text.as_str());
    let script_path: PathBuf = scratch.path().join("check-lines.sh");
    fs::write(script_path.as_path(), script_text).expect("fixture script is written");

    let output = Command::new("bash")
        .arg(script_path.as_path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", scratch.path())
        .env("TMPDIR", scratch.path())
        .output()
        .expect("bash starts");
    assert_eq!(output.status.code(), Some(1));
    let checks_log: String =
        fs::read_to_string(log_path.as_path()).expect("checks log is written");
    for mark in string_list(&marks["marks"]) {
        assert!(
            checks_log.contains(mark.as_str()),
            "checks log lacks {mark}"
        );
    }
    let answers = checks_answer_lines_of(checks_log.as_str(), 900.0);
    assert!(!answers.every_check_passed);
    for line in string_list(&marks["answerLines"]) {
        assert!(
            answers.lines.contains(&line),
            "answer lines lack {line:?}: {:?}",
            answers.lines
        );
    }
}

#[test]
fn gate_call_production_binding_prints_computed_wall_time_and_no_not_shown_text() {
    let _lock = lock_stand_ins();
    let cases: Value = load_cases();
    let gate: &Value = &cases["gateSuccess"];
    let answers: Value = gate_fetch_answers(&cases);
    let paths = CasePaths::new("gate-call-success", &answers);
    activate_standins(&paths);
    fs::create_dir_all(paths.root.path().join("worktree")).expect("worktree is made");
    let (machine, _captured) = machine_with_outputs(&paths);
    let call: RemoteGateCall = fetched_gate_call(
        vec![
            String::from("--prefix"),
            String::from("zc-"),
            String::from("--backend"),
            String::from("libvirt"),
            String::from("gate"),
            String::from("zc-r1"),
        ],
        &paths,
        None,
    );
    let mut console: RecordingConsole = RecordingConsole::new(0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console)
        .expect("gate call returns");
    assert_eq!(status, 0);
    assert_console_lines(
        &console,
        string_list(&gate["expectedStdout"]).as_slice(),
        string_list(&gate["forbiddenStdout"]).as_slice(),
    );
}

#[test]
fn checks_call_production_binding_prints_all_three_checks_and_no_gate_wall_time() {
    let _lock = lock_stand_ins();
    let cases: Value = load_cases();
    let checks: &Value = &cases["checksCall"];
    let answers: Value = checks_fetch_answers(&cases);
    let paths = CasePaths::new("checks-call-results", &answers);
    activate_standins(&paths);
    fs::create_dir_all(paths.root.path().join("worktree")).expect("worktree is made");
    let (machine, _captured) = machine_with_outputs(&paths);
    let call: RemoteGateCall = fetched_gate_call(
        vec![
            String::from("--prefix"),
            String::from("zc-"),
            String::from("--backend"),
            String::from("libvirt"),
            String::from("checks"),
            String::from("zc-r1"),
        ],
        &paths,
        None,
    );
    let mut console: RecordingConsole = RecordingConsole::new(0);
    let status: i32 = remote_gate_main(&machine, &call, &mut console)
        .expect("checks call returns");
    assert_eq!(status, 0);
    assert_console_lines(
        &console,
        string_list(&checks["expectedStdout"]).as_slice(),
        string_list(&checks["forbiddenStdout"]).as_slice(),
    );
    let calls: Vec<Value> = read_calls(&paths);
    assert_eq!(calls_of_program(&calls, "mvm").len(), 19);
    assert_eq!(calls_of_program(&calls, "node").len(), 1);
    for call_value in &calls {
        let rendered: String = call_value.to_string();
        assert!(!rendered.contains("rented-gate.log"));
        assert!(!rendered.contains("rented-samples.txt"));
        assert!(!rendered.contains("rented-timeline.log"));
    }
}

#[test]
fn checks_call_production_binding_pushes_step_script_that_unpacks_before_install() {
    let _lock = lock_stand_ins();
    let answers: Value = object_value(vec![
        (
            "mvm",
            Value::Array(vec![
                status_answer(0),
                status_answer(0),
                status_answer(0),
                stdout_answer(0, "DONE=0\n"),
            ]),
        ),
        ("node", Value::Array(vec![status_answer(0)])),
    ]);
    let paths = CasePaths::new("checks-step-script", &answers);
    activate_standins(&paths);
    let (machine, _captured) = machine_with_outputs(&paths);
    let backend: GuestBackend = guest_backend_of(GuestBackendKind::Libvirt);
    let chosen = GuestFacts {
        name: String::from("zb-r1"),
        log_dir: paths.logs.to_string_lossy().into_owned(),
    };
    let status: i32 = run_the_checks(
        &machine,
        &chosen,
        900.0,
        &backend,
        Some("fixture-call-token"),
        None,
    )
    .expect("checks run returns");
    assert_eq!(status, 0);

    let mut step_files: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(paths.logs.as_path()).expect("log folder reads") {
        let path: PathBuf = entry.expect("log entry reads").path();
        let name: String = path
            .file_name()
            .expect("log entry name")
            .to_string_lossy()
            .into_owned();
        if name.starts_with("rented-gate-stream-") && name.ends_with(".step.sh") {
            step_files.push(path);
        }
    }
    assert_eq!(step_files.len(), 1, "one stream step script is pushed");
    let step_text: String =
        fs::read_to_string(step_files[0].as_path()).expect("step script reads");
    let unpack_lines: [String; 5] = [
        format!("rm --recursive --force {RENTED_REPOSITORY_DIR}"),
        format!("mkdir --parents {RENTED_REPOSITORY_DIR}"),
        format!(
            "chown {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT} {RENTED_REPOSITORY_DIR}"
        ),
        String::from("tar --extract --gzip --file"),
        GATE_SNAPSHOT_ARCHIVE.to_owned(),
    ];
    for line in &unpack_lines {
        assert!(
            step_text.contains(line.as_str()),
            "step script lacks {line:?}"
        );
    }
    let unpacked_at: usize = step_text
        .find("tar --extract --gzip --file")
        .expect("tar extract line");
    let cd_line: String = as_written_in_step_file(format!("cd '{RENTED_REPOSITORY_DIR}'").as_str());
    let cd_at: usize = step_text.find(cd_line.as_str()).expect("cd line");
    let pnpm_at: usize = step_text
        .find("pnpm install --frozen-lockfile")
        .expect("pnpm install line");
    assert!(cd_at > unpacked_at);
    assert!(pnpm_at > unpacked_at);
}

#[test]
fn gate_call_provider_listing_failure_uses_the_call_prefix_and_no_create() {
    let _lock = lock_stand_ins();
    let cases: Value = load_cases();
    let provider_line: &str = text(&cases["providerListingFailure"], "providerLine");
    assert!(provider_line.contains(PROVIDER_500_PATH));
    let provider_stderr: String = format!("{provider_line}\n");
    let answers: Value = object_value(vec![
        (
            "mvm",
            Value::Array(vec![stderr_answer(1, provider_stderr.as_str())]),
        ),
        ("node", Value::Array(vec![status_answer(0)])),
    ]);
    let paths = CasePaths::new("gate-list-500", &answers);
    activate_standins(&paths);
    let (machine, _captured) = machine_with_outputs(&paths);
    let call: RemoteGateCall = pushed_gate_call(
        vec![
            String::from("--prefix"),
            String::from("zb-"),
            String::from("gate"),
            String::from("zb-r1"),
        ],
        &paths,
        Some("ovh"),
    );
    let mut console: RecordingConsole = RecordingConsole::new(0);
    let result: Result<i32, RemoteVerdictError> =
        remote_gate_main(&machine, &call, &mut console);
    let error: RemoteVerdictError = result.expect_err("listing failure refuses");
    assert_eq!(error.name(), "RentedMachineError");
    assert_eq!(
        error.message(),
        format!(
            "could not read whether 'zb-r1' stands, so this call created nothing: mvm --backend ovh list --prefix zb- failed and said:\n{provider_line}\nRun the same call again when that listing answers: it makes the machine only when the listing was read and names none of that name."
        )
    );
    let calls: Vec<Value> = read_calls(&paths);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["program"], "mvm");
    assert_eq!(
        calls[0]["args"],
        string_array(&["--backend", "ovh", "list", "--prefix", "zb-"])
    );
    assert!(calls_of_program(&calls, "node").is_empty());
    assert!(!paths.logs.join("rented-gate.log").exists());
}

#[test]
fn gate_machine_creation_on_ovh_forwards_the_catalogue_guest_image() {
    let _lock = lock_stand_ins();
    let answers: Value = object_value(vec![
        ("mvm", Value::Array(vec![stdout_answer(0, "")])),
        ("node", Value::Array(vec![status_answer(0)])),
    ]);
    let paths = CasePaths::new("ovh-create-words", &answers);
    activate_standins(&paths);
    let (machine, _captured) = machine_with_outputs(&paths);
    let backend: GuestBackend = guest_backend_of(GuestBackendKind::Ovh);
    let chosen = GuestFacts {
        name: String::from("zb-r1"),
        log_dir: paths.logs.to_string_lossy().into_owned(),
    };
    let create_words: Vec<String> = gate_machine_create_words(SizingKind::Ovh);
    let made: bool = machine
        .make_the_machine_when_none_is_listed(&chosen, &backend, create_words.as_slice())
        .expect("machine is made");
    assert!(made);

    let calls: Vec<Value> = read_calls(&paths);
    let mvm_calls = calls_of_program(&calls, "mvm");
    assert_eq!(mvm_calls.len(), 1);
    assert_eq!(mvm_calls[0]["args"][2], "list");
    let node_calls = calls_of_program(&calls, "node");
    assert_eq!(node_calls.len(), 1);
    let words: Vec<String> = string_list(&node_calls[0]["args"]);
    assert!(words.contains(&String::from("create")));
    assert!(words.contains(&String::from("--backend")));
    assert!(words.contains(&String::from("ovh")));
    let guest_image_at: usize = words
        .iter()
        .position(|word| return word == "--guest-image")
        .expect("guest image flag");
    assert_eq!(
        words.get(guest_image_at + 1).map(String::as_str),
        Some(RENTED_GATE_GUEST_IMAGE)
    );
    assert!(!words.contains(&String::from("--image")));
}

#[test]
fn kernel_release_read_on_ovh_uses_the_exact_backend_argv() {
    let _lock = lock_stand_ins();
    let kernel_line: String = String::from("7.0.0-28-generic\n");
    let answers: Value = object_value(vec![
        (
            "mvm",
            Value::Array(vec![stdout_answer(0, kernel_line.as_str())]),
        ),
        ("node", Value::Array(vec![status_answer(0)])),
    ]);
    let paths = CasePaths::new("ovh-kernel-read", &answers);
    activate_standins(&paths);
    let (machine, _captured) = machine_with_outputs(&paths);
    let backend: GuestBackend = guest_backend_of(GuestBackendKind::Ovh);
    let chosen = GuestFacts {
        name: String::from("zb-r1"),
        log_dir: paths.logs.to_string_lossy().into_owned(),
    };
    let release: String = machine
        .read_the_machines_kernel_release(&chosen, &backend)
        .expect("kernel release reads");
    assert_eq!(release, "7.0.0-28-generic");
    assert_eq!(
        gate_machine_kernel_line_of(release.as_str()),
        "git-policy rented gate: the machine boots kernel 7.0.0-28-generic, which is the kernel its containers run on and the one the gate's controls ask"
    );
    let calls: Vec<Value> = read_calls(&paths);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["program"], "mvm");
    assert_eq!(
        calls[0]["args"],
        string_array(&[
            "--backend",
            "ovh",
            "exec",
            "zb-r1",
            "--",
            "uname",
            "--kernel-release"
        ])
    );
}

#[test]
fn gate_call_refuses_flavor_on_gcloud_and_virtual_provider_before_providers() {
    let _lock = lock_stand_ins();
    let scratch = scratch_dir("flavor-refusal");
    let answers: Value = object_value(vec![
        ("mvm", Value::Array(vec![status_answer(0)])),
        ("node", Value::Array(vec![status_answer(0)])),
    ]);
    let paths = CasePaths::new("flavor-refusal-standins", &answers);
    activate_standins(&paths);
    let home: PathBuf = scratch.path().join("home");
    let runtime: PathBuf = scratch.path().join("runtime");
    let temporary: PathBuf = scratch.path().join("tmp");
    for directory in [&home, &runtime, &temporary] {
        fs::create_dir_all(directory.as_path()).expect("child folder is made");
    }
    let path_value: String = paths.bin.to_string_lossy().into_owned();
    for kind in ["gcloud", "local-beam-gcloud"] {
        let expected_message: String = format!(
            "--flavor names a size in a provider's catalogue, and backend '{kind}' has no catalogue of named sizes: drop --flavor, so this gate asks for 4 vCPUs and 16 GiB of memory, the size its work needs; to see what a create would ask for, type: launcher exec -- mvm --backend {kind} sizes --vcpus 4 --memory 16"
        );
        let output = Command::new(env!("CARGO_BIN_EXE_run_remote_gate"))
            .args([
                "--backend",
                kind,
                "--prefix",
                "zb-",
                "--flavor",
                FIXTURE_OVH_FLAVOR,
                "gate",
                "zb-r1",
            ])
            .current_dir(scratch.path())
            .env_clear()
            .env("HOME", home.as_path())
            .env("XDG_RUNTIME_DIR", runtime.as_path())
            .env("TMPDIR", temporary.as_path())
            .env("PATH", path_value.as_str())
            .env("GUEST_EXECUTION_STANDIN_DIR", paths.root.path())
            .output()
            .expect("gate binary starts");
        assert_eq!(output.status.code(), Some(1), "kind {kind} ends one");
        let stderr: String =
            String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert_eq!(stderr, format!("RentedMachineError: {expected_message}\n"));
    }
    assert!(read_calls(&paths).is_empty());
}

#[test]
fn gate_call_on_beam_forwards_size_words_and_fails_on_recipe_create() {
    let _lock = lock_stand_ins();
    let answers: Value = object_value(vec![
        ("mvm", Value::Array(vec![stdout_answer(0, "")])),
        ("node", Value::Array(vec![status_answer(1)])),
    ]);
    let paths = CasePaths::new("gate-beam-create", &answers);
    activate_standins(&paths);
    let (machine, captured) = machine_with_outputs(&paths);
    let call: RemoteGateCall = pushed_gate_call(
        vec![
            String::from("--backend"),
            String::from("beam"),
            String::from("--prefix"),
            String::from("zb-"),
            String::from("gate"),
            String::from("zb-r1"),
        ],
        &paths,
        None,
    );
    let mut console: RecordingConsole = RecordingConsole::new(0);
    let result: Result<i32, RemoteVerdictError> =
        remote_gate_main(&machine, &call, &mut console);
    let error: RemoteVerdictError = result.expect_err("recipe failure refuses");
    assert_eq!(error.name(), "Error");
    assert_eq!(error.message(), "the guest recipe's create step exited 1");
    let (_write, report) = captured.text();
    assert!(report.contains("git-policy rented machine: making 'zb-r1' on the beam backend"));
    let calls: Vec<Value> = read_calls(&paths);
    let mvm_calls = calls_of_program(&calls, "mvm");
    assert_eq!(mvm_calls.len(), 1);
    assert_eq!(
        mvm_calls[0]["args"],
        string_array(&["--backend", "beam", "list", "--prefix", "zb-"])
    );
    let node_calls = calls_of_program(&calls, "node");
    assert_eq!(node_calls.len(), 1);
    let words: Vec<String> = string_list(&node_calls[0]["args"]);
    assert!(words.contains(&String::from("create")));
    assert!(words.contains(&String::from("--backend")));
    assert!(words.contains(&String::from("beam")));
    let vcpus_at: usize = words
        .iter()
        .position(|word| return word == "--vcpus")
        .expect("vcpus flag");
    assert_eq!(words.get(vcpus_at + 1).map(String::as_str), Some("4"));
    let memory_at: usize = words
        .iter()
        .position(|word| return word == "--memory")
        .expect("memory flag");
    assert_eq!(words.get(memory_at + 1).map(String::as_str), Some("16"));
    assert!(!words.contains(&String::from("--guest-image")));
    assert!(!words.contains(&String::from("Ubuntu 26.04")));
    assert!(!words.contains(&String::from("--image")));
}

#[test]
fn gate_call_on_libvirt_reaches_machine_creation_and_fails_on_recipe_create() {
    let _lock = lock_stand_ins();
    let answers: Value = object_value(vec![
        ("mvm", Value::Array(vec![stdout_answer(0, "")])),
        ("node", Value::Array(vec![status_answer(1)])),
    ]);
    let paths = CasePaths::new("gate-libvirt-create", &answers);
    activate_standins(&paths);
    let (machine, captured) = machine_with_outputs(&paths);
    let call: RemoteGateCall = pushed_gate_call(
        vec![
            String::from("--backend"),
            String::from("libvirt"),
            String::from("--prefix"),
            String::from("zb-"),
            String::from("gate"),
            String::from("zb-r1"),
        ],
        &paths,
        None,
    );
    let mut console: RecordingConsole = RecordingConsole::new(0);
    let result: Result<i32, RemoteVerdictError> =
        remote_gate_main(&machine, &call, &mut console);
    let error: RemoteVerdictError = result.expect_err("recipe failure refuses");
    assert_eq!(error.name(), "Error");
    assert_eq!(error.message(), "the guest recipe's create step exited 1");
    let (_write, report) = captured.text();
    assert!(report.contains("git-policy rented machine: making 'zb-r1' on the libvirt backend"));
    let calls: Vec<Value> = read_calls(&paths);
    let mvm_calls = calls_of_program(&calls, "mvm");
    assert_eq!(mvm_calls.len(), 1);
    assert_eq!(
        mvm_calls[0]["args"],
        string_array(&["--backend", "libvirt", "list", "--prefix", "zb-"])
    );
    let node_calls = calls_of_program(&calls, "node");
    assert_eq!(node_calls.len(), 1);
    let words: Vec<String> = string_list(&node_calls[0]["args"]);
    assert!(words.contains(&String::from("create")));
    assert!(words.contains(&String::from("--backend")));
    assert!(words.contains(&String::from("libvirt")));
}

#[test]
fn checks_call_on_libvirt_reaches_machine_creation_and_fails_on_recipe_create() {
    let _lock = lock_stand_ins();
    let answers: Value = object_value(vec![
        ("mvm", Value::Array(vec![stdout_answer(0, "")])),
        ("node", Value::Array(vec![status_answer(1)])),
    ]);
    let paths = CasePaths::new("checks-libvirt-create", &answers);
    activate_standins(&paths);
    let (machine, captured) = machine_with_outputs(&paths);
    let call: RemoteGateCall = pushed_gate_call(
        vec![
            String::from("--backend"),
            String::from("libvirt"),
            String::from("--prefix"),
            String::from("zb-"),
            String::from("checks"),
            String::from("zb-r1"),
        ],
        &paths,
        None,
    );
    let mut console: RecordingConsole = RecordingConsole::new(0);
    let result: Result<i32, RemoteVerdictError> =
        remote_gate_main(&machine, &call, &mut console);
    let error: RemoteVerdictError = result.expect_err("recipe failure refuses");
    assert_eq!(error.name(), "Error");
    assert_eq!(error.message(), "the guest recipe's create step exited 1");
    let (_write, report) = captured.text();
    assert!(report.contains("git-policy rented machine: making 'zb-r1' on the libvirt backend"));
    let calls: Vec<Value> = read_calls(&paths);
    let mvm_calls = calls_of_program(&calls, "mvm");
    assert_eq!(mvm_calls.len(), 1);
    assert_eq!(
        mvm_calls[0]["args"],
        string_array(&["--backend", "libvirt", "list", "--prefix", "zb-"])
    );
    let node_calls = calls_of_program(&calls, "node");
    assert_eq!(node_calls.len(), 1);
    let words: Vec<String> = string_list(&node_calls[0]["args"]);
    assert!(words.contains(&String::from("create")));
    assert!(words.contains(&String::from("--backend")));
    assert!(words.contains(&String::from("libvirt")));
}
