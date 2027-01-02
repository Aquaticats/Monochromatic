//! Contract checks beyond the captured oracle:
//! task argument construction,
//! unsupported pattern refusal and the runnable CLI boundary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(taskWords).toEqual([...]);
//! expect(() => new RegExp('[', 'u')).toThrow();
//! ```

use crate::remote_branch_fixture_support::{
    materialize_placeholders,
    object_of,
    scratch_root,
    value_of_strings,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackendKind,
    guest_backend_of,
};
use git_policy_cli_container_tests::remote_branch_commands::{
    BranchEnvironment,
    MachineSlot,
    PlainRemoteBranchCommands,
    RemoteBranchCommands,
    RentedTaskRequest,
};
use git_policy_cli_container_tests::remote_branch_error::RemoteBranchError;
use git_policy_cli_container_tests::remote_branch_pattern::KnownPattern;
use git_policy_cli_container_tests::remote_branch_task::{
    rented_task_args,
    step_log_name_of,
    task_manifest_path,
};
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;

fn task_request_of(worktree: &Path) -> RentedTaskRequest {
    return RentedTaskRequest {
        worktree: worktree.to_string_lossy().into_owned(),
        backend: guest_backend_of(GuestBackendKind::AsksEachPlaceInTurn),
        action: String::from("test:binary"),
        slot: MachineSlot::R1,
        machine: String::from("qa-r1"),
        filter_words: vec![String::from("a_filter")],
        environment: BranchEnvironment::empty(),
    };
}

#[test]
fn task_words_follow_the_rented_machine_script_line() {
    let temp = scratch_root("task-words");
    let request = task_request_of(temp.path());
    let words: Vec<String> = rented_task_args(
        request.worktree.as_str(),
        request.action.as_str(),
        request.backend.mvm_argument_words.as_slice(),
        request.machine.as_str(),
        request.filter_words.as_slice(),
    );
    let expected_manifest: String = task_manifest_path(request.worktree.as_str());
    assert!(expected_manifest.ends_with("package/git-policy/cli.container-tests/Cargo.toml"));
    let start: usize = words
        .iter()
        .position(|word| return word == "--")
        .expect("Cargo's words end before the program's own");
    let (cargo_words, program_words): (&[String], &[String]) = words.split_at(start + 1);
    assert_eq!(
        cargo_words.to_vec(),
        [
            "run",
            "--locked",
            "--offline",
            "--quiet",
            "--manifest-path",
            expected_manifest.as_str(),
            "--bin",
            "manage_remote_machine",
            "--",
        ]
    );
    assert_eq!(
        program_words.to_vec(),
        ["test-binary", "--backend", "auto", "qa-r1", "a_filter"]
    );
    assert_eq!(
        step_log_name_of("ovh", "qa", "r2", "test", &[String::new()]),
        "ovh-qa-r2-test-.log"
    );
}

/// What:
///  Runs `PlainRemoteBranchCommands::rented_task` with a native Cargo stand-in first on its search path.
/// Why:
///  the branch's rented action must hand the worktree script the `check` action,
///  backend words,
///  machine name and `MVM_BACKEND`,
///  and the seam must return its exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await runRentedTaskInWorktree({ action: 'check', ... });
/// expect(answer.status).toBe(0);
/// expect(recorded.argv).toEqual(['check', '--backend', 'auto', 'qa-r1', 'a_filter']);
/// expect(recorded.MVM_BACKEND).toBe('auto');
/// ```
#[test]
fn rented_task_runs_the_branch_worktree_script_with_the_backend_word_and_variable() {
    let temp = scratch_root("rented-task");
    // What: `worktree` is the folder the seam's Cargo child runs in.
    // Why:  `rented_task` sets the child's working directory to the branch worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = join(scratch.path, 'worktree');
    // ```
    let worktree: PathBuf = temp.path().join("worktree");
    fs::create_dir_all(worktree.as_path()).expect("the fixture worktree folder is made");
    // What: `program_directory` holds the `cargo` link to the stand-in.
    // Why:  the request's PATH makes Command::new("cargo") find the stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programDirectory = join(scratch.path, 'program');
    // ```
    let program_directory: PathBuf = temp.path().join("program");
    fs::create_dir_all(program_directory.as_path()).expect("the program folder is made");
    std::os::unix::fs::symlink(
        env!("CARGO_BIN_EXE_remote_branch_cargo_stand_in"),
        program_directory.join("cargo").as_path(),
    )
    .expect("the cargo stand-in link is made");
    // What: `record_path` is where the stand-in writes its one invocation record.
    // Why:  the test reads the arguments and MVM_BACKEND it received.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordPath = join(scratch.path, 'task-record.json');
    // ```
    let record_path: PathBuf = temp.path().join("task-record.json");
    // What: `environment` carries the stand-in search path,
    //  record path and an older MVM_BACKEND.
    // Why:  a resolved backend must overwrite the caller's own variable value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = { PATH: `${programDirectory}:/usr/bin:/bin`, MVM_BACKEND: 'beam', REMOTE_BRANCH_CARGO_STAND_IN_RECORD: recordPath };
    // ```
    let mut environment: BranchEnvironment = BranchEnvironment::empty();
    environment.insert(
        "PATH",
        format!("{}:/usr/bin:/bin", program_directory.to_string_lossy()),
    );
    environment.insert("MVM_BACKEND", "beam");
    environment.insert(
        "REMOTE_BRANCH_CARGO_STAND_IN_RECORD",
        record_path.to_string_lossy().into_owned(),
    );
    let request = RentedTaskRequest {
        worktree: worktree.to_string_lossy().into_owned(),
        backend: guest_backend_of(GuestBackendKind::AsksEachPlaceInTurn),
        action: String::from("check"),
        slot: MachineSlot::R1,
        machine: String::from("qa-r1"),
        filter_words: vec![String::from("a_filter")],
        environment,
    };
    // What: `commands` is the production seam with Cargo resolved from the request PATH.
    // Why:  this exercises the real `rented_task` runner instead of a test seam.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commands = new PlainRemoteBranchCommands();
    // ```
    let commands: PlainRemoteBranchCommands = PlainRemoteBranchCommands::new();
    let answer = commands
        .rented_task(&request)
        .expect("the rented task runs");
    assert_eq!(
        answer.status, 0,
        "the stand-in cargo exits zero: {}",
        answer.stderr
    );
    let record_text: String =
        fs::read_to_string(record_path.as_path()).expect("the stand-in record is written");
    // What: `recorded` is the JSON object the stand-in wrote.
    // Why:  the test reads its `args`, `cwd` and `MVM_BACKEND` fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = JSON.parse(recordText);
    // ```
    let recorded: Value =
        serde_json::from_str(record_text.as_str()).expect("the stand-in record is JSON");
    let recorded_args: Vec<String> = recorded["args"]
        .as_array()
        .expect("recorded args are a list")
        .iter()
        .map(|word| return word.as_str().expect("argument text").to_owned())
        .collect();
    // What: `separator` is the position of Cargo's `--` word.
    // Why:  everything after it is what the worktree's rented-machine program receives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const separator = recordedArgs.indexOf('--');
    // ```
    let separator: usize = recorded_args
        .iter()
        .position(|word| return word == "--")
        .expect("the Cargo arguments hold a separator");
    let program_words: &[String] = &recorded_args[separator + 1..];
    assert_eq!(
        program_words,
        ["check", "--backend", "auto", "qa-r1", "a_filter"]
    );
    assert_eq!(recorded["MVM_BACKEND"], Value::String(String::from("auto")));
    assert_eq!(
        recorded["cwd"],
        Value::String(worktree.to_string_lossy().into_owned())
    );
}

#[test]
fn rented_destroy_task_runs_mvm_destroy_with_the_backend_word_and_variable() {
    let temp = scratch_root("rented-destroy");
    let worktree: PathBuf = temp.path().join("worktree");
    fs::create_dir_all(worktree.as_path()).expect("the fixture worktree folder is made");
    let program_directory: PathBuf = temp.path().join("program");
    fs::create_dir_all(program_directory.as_path()).expect("the program folder is made");
    std::os::unix::fs::symlink(
        env!("CARGO_BIN_EXE_remote_branch_cargo_stand_in"),
        program_directory.join("mvm").as_path(),
    )
    .expect("the mvm stand-in link is made");
    let record_path: PathBuf = temp.path().join("destroy-record.json");
    let mut environment: BranchEnvironment = BranchEnvironment::empty();
    environment.insert(
        "PATH",
        format!("{}:/usr/bin:/bin", program_directory.to_string_lossy()),
    );
    environment.insert("MVM_BACKEND", "beam");
    environment.insert(
        "REMOTE_BRANCH_CARGO_STAND_IN_RECORD",
        record_path.to_string_lossy().into_owned(),
    );
    let request = RentedTaskRequest {
        worktree: worktree.to_string_lossy().into_owned(),
        backend: guest_backend_of(GuestBackendKind::AsksEachPlaceInTurn),
        action: String::from("destroy"),
        slot: MachineSlot::R1,
        machine: String::from("qa-r1"),
        filter_words: Vec::new(),
        environment,
    };
    let commands: PlainRemoteBranchCommands = PlainRemoteBranchCommands::new();
    let answer = commands
        .rented_task(&request)
        .expect("the rented destroy runs");
    assert_eq!(
        answer.status, 0,
        "the stand-in mvm exits zero: {}",
        answer.stderr
    );
    let record_text: String =
        fs::read_to_string(record_path.as_path()).expect("the stand-in record is written");
    let recorded: Value =
        serde_json::from_str(record_text.as_str()).expect("the stand-in record is JSON");
    let recorded_args: Vec<String> = recorded["args"]
        .as_array()
        .expect("recorded args are a list")
        .iter()
        .map(|word| return word.as_str().expect("argument text").to_owned())
        .collect();
    assert_eq!(recorded_args, ["--backend", "auto", "destroy", "qa-r1"]);
    assert_eq!(recorded["MVM_BACKEND"], Value::String(String::from("auto")));
    assert_eq!(
        recorded["cwd"],
        Value::String(worktree.to_string_lossy().into_owned())
    );
}

#[test]
fn unsupported_pattern_construct_is_refused() {
    let error: RemoteBranchError = KnownPattern::compile("^a.*b$").expect_err("unsupported regex");
    assert_eq!(error.name(), "RentedMachineError");
    assert!(
        error
            .message()
            .starts_with("Invalid regular expression: /^a.*b$/u:")
    );
    let invalid: RemoteBranchError = KnownPattern::compile("[").expect_err("invalid regex");
    assert!(invalid.message().contains("Unterminated character class"));
}

#[test]
fn binary_refuses_missing_and_unreadable_settings() {
    let temp = scratch_root("binary-boundary");
    let absent: String = temp
        .path()
        .join("absent.json")
        .to_string_lossy()
        .into_owned();
    let missing = Command::new(env!("CARGO_BIN_EXE_check_remote_branch"))
        .output()
        .expect("binary starts");
    assert_eq!(missing.status.code(), Some(1));
    let missing_stderr: String = String::from_utf8_lossy(&missing.stderr).into_owned();
    assert!(
        missing_stderr
            .contains("RentedMachineError: usage: native:rented:branch -- <settings.json>")
    );
    let unreadable = Command::new(env!("CARGO_BIN_EXE_check_remote_branch"))
        .arg(absent.as_str())
        .output()
        .expect("binary starts with settings");
    assert_eq!(unreadable.status.code(), Some(1));
    let unreadable_stderr: String = String::from_utf8_lossy(&unreadable.stderr).into_owned();
    assert!(unreadable_stderr.contains("RentedMachineError: the settings file"));
    assert!(unreadable_stderr.contains("could not be read"));
}

/// Keep the shared JSON helpers exercised in this module.
#[test]
fn shared_value_helpers_keep_recorded_shapes() {
    let temp = scratch_root("shared-values");
    let words: Vec<String> = vec![String::from("a"), String::from("b")];
    let value: Value = object_of(vec![("words", value_of_strings(words.as_slice()))]);
    assert_eq!(value["words"][1], Value::String(String::from("b")));
    let materialized: String =
        materialize_placeholders("<root>/x", temp.path().to_string_lossy().as_ref());
    assert!(materialized.ends_with("/x"));
    assert!(!Path::new(materialized.as_str()).exists());
    assert_eq!(fs::read_dir(temp.path()).expect("temp readable").count(), 0);
}
