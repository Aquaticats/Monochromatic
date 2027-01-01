//! Compare host commands,
//! recipe steps and the snapshot push with captured cases.

use crate::support;

// Import the guest host command functions under test.
// Why: The fixture records their command arrays, logs and refusals.
//
// In TS you'd write (pseudocode):
// ```ts
// import { host, recipe, pushWorktreeSnapshot } from './mvm-guest-host-command.ts';
// ```
use git_policy_cli_container_tests::guest_execution_host_command::{
    host,
    prepare_snapshot_folder,
    push_worktree_snapshot,
    push_worktree_snapshot_with_shared_folder,
    recipe,
};

// Import the production runner with its child environment.
// Why: Real steps run against native stand-ins in each disposable case.
//
// In TS you'd write (pseudocode):
// ```ts
// import { spawn } from 'node:child_process';
// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;

// Import the existing typed models the host functions read.
// Why: Backend, guest facts and log folders stay the shared records.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GuestBackend } from './mvm-guest-backend.ts';
// ```
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use git_policy_cli_container_tests::guest_options_backend::guest_backend_of;
use git_policy_cli_container_tests::guest_options_backend::kind_of;
use git_policy_cli_container_tests::guest_options_bounds::{
    FOLDER_MODE,
    HOST_COMMAND_TIMEOUT_MS,
};
use git_policy_cli_container_tests::guest_options_guest_facts::{
    GuestFacts,
    GuestLogFolder,
};
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

// Import JSON value and filesystem helpers.
// Why: Fixture inputs materialize into disposable case folders.
//
// In TS you'd write (pseudocode):
// ```ts
// JSON.parse(readFileSync(path, 'utf8'));
// ```
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

// Import the guest driver refusal type.
// Why: A refused host or recipe command is compared by its error record.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GuestScriptRefusal } from './mvm-guest-error.ts';
// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Build the fixture backend record for one kind word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// GUEST_BACKENDS[kind];
/// ```
fn backend_of_kind(
    word: &str
) -> git_policy_cli_container_tests::guest_options_backend::GuestBackend {
    // Parse the kind word and build its full backend record.
    // Why: The host command reads root words, hostname rule and push destination.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return GUEST_BACKENDS[kind];
    // ```
    let kind: git_policy_cli_container_tests::guest_options_backend::GuestBackendKind =
        kind_of(word).expect("known backend kind");
    return guest_backend_of(kind);
}

/// Run one captured host or recipe case and compare its whole record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await host({ chosen, command, args, log, timeoutMilliseconds });
/// ```
fn run_host_case(
    case_dir: &Path,
    input: &Value,
) -> Value {
    // Materialize answers, install the stand-in and run one required host command.
    // Why: The fixture checks calls, log file and kept failure file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeStandIn(command, answers);
    // const outcome = await host({ chosen, command, args, log, timeoutMilliseconds });
    // return { outcome, calls, logFile, failedFile };
    // ```
    let command: String = support::field(input, "command").to_owned();
    let argument_words: Vec<String> = support::string_list(&input["args"]);
    let log: String = support::field(input, "log").to_owned();
    let timeout_milliseconds: i64 = input["timeoutMilliseconds"]
        .as_i64()
        .unwrap_or(HOST_COMMAND_TIMEOUT_MS);
    let answers: Value = support::materialized_answers(&input["answers"], case_dir);
    support::write_stand_in(case_dir, command.as_str(), &answers);
    let runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(support::environment_for(case_dir));
    let mut active_runner = runner;
    let chosen: GuestLogFolder = GuestLogFolder {
        log_dir: case_dir.join("logs").to_string_lossy().into_owned(),
    };
    let result: Result<(), GuestScriptRefusal> = host(
        &mut active_runner,
        &chosen,
        command.as_str(),
        argument_words.as_slice(),
        log.as_str(),
        timeout_milliseconds,
    );
    let outcome: Value = support::normalize(&support::void_outcome(&result), case_dir);
    return support::object_of(vec![
        ("outcome", outcome),
        ("calls", support::read_calls(case_dir)),
        (
            "logFile",
            support::file_record(case_dir, format!("logs/{log}").as_str()),
        ),
        (
            "failedFile",
            support::file_record(case_dir, format!("logs/{log}.failed").as_str()),
        ),
    ]);
}

/// Run one captured recipe case and compare its whole record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await recipe({ chosen, step, extraArgumentWords, backend });
/// ```
fn run_recipe_case(
    case_dir: &Path,
    input: &Value,
) -> Value {
    // Install the stand-in `node`, build the backend and run one visible recipe step.
    // Why: The fixture checks the recipe arguments and the step failure sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeStandIn('node', [answer]);
    // const outcome = await recipe({ chosen, step, extraArgumentWords, backend });
    // return { outcome, calls };
    // ```
    let answer: Value = support::materialize(&input["answer"], case_dir);
    let answers: Value = Value::Array(vec![answer]);
    support::write_stand_in(case_dir, "node", &answers);
    let backend = backend_of_kind(support::field(input, "backendKind"));
    let chosen: GuestFacts = GuestFacts {
        name: support::field(&input["chosen"], "name").to_owned(),
        log_dir: case_dir.join("logs").to_string_lossy().into_owned(),
    };
    let step: String = support::field(input, "step").to_owned();
    let extra_argument_words: Vec<String> = match input["extraArgumentWords"].as_array() {
        Some(_words) => support::string_list(&input["extraArgumentWords"]),
        None => Vec::new(),
    };
    let runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(support::environment_for(case_dir));
    let mut active_runner = runner;
    let result: Result<(), GuestScriptRefusal> = recipe(
        &mut active_runner,
        &chosen,
        step.as_str(),
        extra_argument_words.as_slice(),
        &backend,
    );
    let outcome: Value = support::normalize(&support::void_outcome(&result), case_dir);
    return support::object_of(vec![
        ("outcome", outcome),
        ("calls", support::read_calls(case_dir)),
    ]);
}

/// Build a tiny package tree holding every wrapper snapshot entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const crate of wrapperCrates) for (const name of entries[crate]) mkdir/write(...);
/// ```
fn tiny_package_root(case_dir: &Path) -> PathBuf {
    // Create one small file for each entry the snapshot list reads.
    // Why: The test exercises the real copy without copying the repository tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(caseDir, 'package-source'); ...
    // ```
    let root: PathBuf = case_dir.join("package-source");
    for crate_entries in CRATE_ENTRIES {
        for name in crate_entries.names {
            let entry_path: PathBuf = root.join(crate_entries.crate_folder).join(name);
            if let Some(parent) = entry_path.parent() {
                fs::create_dir_all(parent).expect("snapshot parent folder");
            }
            fs::write(entry_path.as_path(), "source\n").expect("snapshot source entry");
        }
    }
    return root;
}

/// Run one captured snapshot push case and compare its whole record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await pushWorktreeSnapshot({ chosen });
/// ```
fn run_push_case(
    case_dir: &Path,
    input: &Value,
) -> Value {
    // Prepare a stale snapshot, a tiny source tree and two stand-ins, then push.
    // Why: The fixture checks removal, commands and both host logs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdir(join(logDir, 'snapshot')); writeFile(stale);
    // writeStandIn('tar', [{ status: 0 }]); writeStandIn('mvm', [{ status: 0 }]);
    // const outcome = await pushWorktreeSnapshot({ chosen });
    // ```
    let snapshot_dir: PathBuf = case_dir.join("logs").join("snapshot");
    fs::create_dir_all(snapshot_dir.as_path()).expect("old snapshot folder");
    fs::write(snapshot_dir.join("stale.txt"), "stale\n").expect("stale snapshot entry");
    let empty_answers: Value = support::materialize(
        &serde_json::from_str::<Value>("[{\"status\":0}]").expect("zero answer"),
        case_dir,
    );
    support::write_stand_in(case_dir, "tar", &empty_answers);
    support::write_stand_in(case_dir, "mvm", &empty_answers);
    let package_root: PathBuf = tiny_package_root(case_dir);
    let backend = backend_of_kind(support::field(input, "backendKind"));
    let chosen: GuestFacts = GuestFacts {
        name: support::field(&input["chosen"], "name").to_owned(),
        log_dir: case_dir.join("logs").to_string_lossy().into_owned(),
    };
    let runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(support::environment_for(case_dir));
    let mut active_runner = runner;
    let result: Result<(), GuestScriptRefusal> = push_worktree_snapshot(
        &mut active_runner,
        &backend,
        &chosen,
        package_root.as_path(),
    );
    let outcome: Value = support::normalize(&support::void_outcome(&result), case_dir);
    return support::object_of(vec![
        ("outcome", outcome),
        ("calls", support::read_calls(case_dir)),
        (
            "staleRemoved",
            Value::Bool(!snapshot_dir.join("stale.txt").exists()),
        ),
        ("snapshotExists", Value::Bool(snapshot_dir.exists())),
        (
            "hostPackageLog",
            support::file_record(case_dir, "logs/host-package.log"),
        ),
        (
            "guestPushLog",
            support::file_record(case_dir, "logs/guest-push.log"),
        ),
    ]);
}

#[test]
fn host_recipe_and_snapshot_cases_match_captured_records() {
    let document: Value = support::fixture("host-command.json");
    let mut seen_host: usize = 0;
    let mut seen_recipe: usize = 0;
    let mut seen_push: usize = 0;
    for test_case in support::cases(&document) {
        let name: &str = support::field(test_case, "name");
        let operation: &str = support::field(test_case, "operation");
        let scratch: tempfile::TempDir = support::fresh_case("host");
        let case_dir: &Path = scratch.path();
        let input: Value = support::materialize(&test_case["input"], case_dir);
        let actual: Value = match operation {
            "host" => {
                seen_host += 1;
                run_host_case(case_dir, &input)
            }
            "recipe" => {
                seen_recipe += 1;
                run_recipe_case(case_dir, &input)
            }
            "pushWorktreeSnapshot" => {
                seen_push += 1;
                run_push_case(case_dir, &input)
            }
            other => panic!("{name}: unknown operation {other}"),
        };
        assert_eq!(actual, test_case["expected"], "{name} record");
    }
    assert!(seen_host > 0, "host cases ran");
    assert!(seen_recipe > 0, "recipe cases ran");
    assert!(seen_push > 0, "push cases ran");
}

/// The shared snapshot folder step replaces stale entries and forces owner-only mode.
#[test]
fn prepare_snapshot_folder_replaces_stale_entries_and_forces_owner_only_mode() {
    let scratch: tempfile::TempDir = support::fresh_case("snapshot-folder");
    let case_dir: &Path = scratch.path();
    let context: PathBuf = case_dir.join("logs").join("snapshot");
    fs::create_dir_all(context.as_path()).expect("stale snapshot folder is made");
    fs::write(context.join("stale.txt"), "stale\n").expect("stale snapshot entry is written");
    prepare_snapshot_folder(context.as_path()).expect("snapshot folder is prepared");
    assert!(
        !context.join("stale.txt").exists(),
        "stale entry is removed"
    );
    let metadata = fs::metadata(context.as_path()).expect("snapshot folder exists");
    assert_eq!(metadata.permissions().mode() & 0o777, FOLDER_MODE);
}

/// The shared push with a shared folder makes the folder between tar and push.
#[test]
fn push_with_shared_folder_prepares_the_folder_between_tar_and_push() {
    let scratch: tempfile::TempDir = support::fresh_case("push-shared");
    let case_dir: &Path = scratch.path();
    let snapshot_dir: PathBuf = case_dir.join("logs").join("snapshot");
    fs::create_dir_all(snapshot_dir.as_path()).expect("old snapshot folder is made");
    fs::write(snapshot_dir.join("stale.txt"), "stale\n").expect("stale snapshot entry is written");
    let tar_answers: Value = support::materialize(
        &serde_json::from_str::<Value>("[{\"status\":0}]").expect("tar answer is JSON"),
        case_dir,
    );
    support::write_stand_in(case_dir, "tar", &tar_answers);
    let mvm_answers: Value = support::materialize(
        &serde_json::from_str::<Value>("[{\"status\":0},{\"status\":0}]")
            .expect("mvm answers are JSON"),
        case_dir,
    );
    support::write_stand_in(case_dir, "mvm", &mvm_answers);
    let package_root: PathBuf = tiny_package_root(case_dir);
    let backend = backend_of_kind("ovh");
    let chosen: GuestChosen = GuestChosen {
        name: String::from("guest-a"),
        log_dir: case_dir.join("logs").to_string_lossy().into_owned(),
    };
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(support::environment_for(case_dir));
    let mut active_runner = runner;
    push_worktree_snapshot_with_shared_folder(
        &mut active_runner,
        &mut prepared,
        &backend,
        &chosen,
        package_root.as_path(),
    )
    .expect("snapshot is pushed after the shared folder is prepared");
    assert!(
        !snapshot_dir.join("stale.txt").exists(),
        "stale entry is removed"
    );
    let calls: Value = support::read_calls(case_dir);
    let list = calls.as_array().expect("calls are a list");
    assert_eq!(list.len(), 3, "tar, shared folder and push run");
    assert_eq!(list[0]["program"].as_str(), Some("tar"));
    let tar_words = list[0]["args"]
        .as_array()
        .expect("tar arguments are a list");
    assert!(
        !tar_words
            .iter()
            .any(|word| return word.as_str() == Some("--exclude=node_modules")),
        "the shared tar words carry no doctor-only exclusion"
    );
    assert_eq!(list[1]["program"].as_str(), Some("mvm"));
    let folder_words = list[1]["args"]
        .as_array()
        .expect("folder arguments are a list");
    assert!(
        folder_words
            .iter()
            .any(|word| return word.as_str() == Some("exec")),
        "the shared folder is made before the push"
    );
    assert_eq!(list[2]["program"].as_str(), Some("mvm"));
    let push_words = list[2]["args"]
        .as_array()
        .expect("push arguments are a list");
    assert!(
        push_words
            .iter()
            .any(|word| return word.as_str() == Some("push")),
        "the archive is pushed last"
    );
}
