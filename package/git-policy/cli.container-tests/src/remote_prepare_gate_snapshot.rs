//! What:
//!  The whole-worktree archive a rented gate receives when its remote cannot be fetched.
//! Why:
//!  A gate tests a commit,
//!  so its snapshot is every path `git ls-files --cached` lists,
//!  pushed into the machine's shared folder with a longer transfer bound.
//!  Captured from `package/git-policy/cli/bin/native-rented-gate-snapshot.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // trackedNamesOf({ root }), pushTheGateSnapshot({ chosen, root, backend })
//! ```

/// What:
/// imports path_text,
/// resolve_lexically.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::fuzz_options_paths::{
    path_text,
    resolve_lexically,
};
/// What:
/// imports git_policy_rented_try::guest_script_backend_words::GuestScriptBackendWords.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::guest_script_backend_words::GuestScriptBackendWords;
/// What:
/// imports crate::guest_script_chosen_run::GuestChosen.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::guest_script_chosen_run::GuestChosen;
/// What:
/// imports crate::release_smoke_paths::resolve_path.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::release_smoke_paths::resolve_path;
/// What:
/// imports GateCommandRequest,
/// GateCommandRunner,
/// PlainGateCommands,
/// run_gate_command_or_th.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_command::{
    GateCommandRequest,
    GateCommandRunner,
    PlainGateCommands,
    run_gate_command_or_throw,
};
/// What:
/// imports crate::remote_prepare_snapshot_entries::relative_path_components.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_snapshot_entries::relative_path_components;
/// What:
/// imports crate::remote_prepare_snapshot_entries::snapshot_tar_words_of.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_snapshot_entries::snapshot_tar_words_of;
/// What:
/// imports RealSnapshotHostCommands,
/// SnapshotHostCommands,
/// SnapshotPushError,
/// write_snapsho.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_snapshot_host::{
    RealSnapshotHostCommands,
    SnapshotHostCommands,
    SnapshotPushError,
    write_snapshot_list,
};
/// What:
/// imports git_policy_rented_try::rented_commit_error::RentedMachineError.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::rented_commit_error::RentedMachineError;
/// What:
/// imports GIT_DEADLINE_MILLISECONDS,
/// GIT_PROGRAM.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::rented_commit_git_query::{
    GIT_DEADLINE_MILLISECONDS,
    GIT_PROGRAM,
};
/// What:
/// imports monochromatic_javascript_text::trim_javascript.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// What:
/// imports std::path::Path.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::Path;
/// What:
/// imports std::path::PathBuf.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::PathBuf;

/// What:
///  `GATE_SNAPSHOT_ARCHIVE` is the archive name inside the machine's shared folder.
/// Why:
///  The gate script unpacks this pushed archive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GATE_SNAPSHOT_ARCHIVE = 'gate-subject.tar.gz';
/// ```
pub const GATE_SNAPSHOT_ARCHIVE: &str = "gate-subject.tar.gz";

/// What:
///  `GATE_SNAPSHOT_LIST` is the host file holding the tracked path names.
/// Why:
///  tar reads one tracked path per line from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SNAPSHOT_LIST = 'gate-snapshot-files.txt';
/// ```
const GATE_SNAPSHOT_LIST: &str = "gate-snapshot-files.txt";

/// What:
///  `GATE_SNAPSHOT_PUSH_TIMEOUT_MS` is the transfer bound for a gate archive.
/// Why:
///  A measured 444 MB gate snapshot needs about 650 s on Beam,
///  and 30 minutes leaves room for slower providers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GATE_SNAPSHOT_PUSH_TIMEOUT_MS = 1_800_000;
/// ```
pub const GATE_SNAPSHOT_PUSH_TIMEOUT_MS: u64 = 1_800_000;

/// What:
///  `tracked_names_of_with` asks Git for every cached path and checks each sits inside the worktree.
/// Why:
///  Tests run real Git with an isolated child environment through an injected runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function trackedNamesOf({ root }): Promise<string[]>
/// ```
pub fn tracked_names_of_with(
    git_commands: &mut dyn GateCommandRunner,
    root: &str,
) -> Result<Vec<String>, SnapshotPushError> {
    let additions: Vec<(String, String)> = vec![
        (String::from("GIT_ASKPASS"), String::new()),
        (String::from("GIT_TERMINAL_PROMPT"), String::from("0")),
    ];
    let args: Vec<String> = vec![
        String::from("-C"),
        root.to_owned(),
        String::from("ls-files"),
        String::from("--cached"),
    ];
    let request: GateCommandRequest<'_> = GateCommandRequest {
        program: GIT_PROGRAM,
        args: args.as_slice(),
        deadline_milliseconds: GIT_DEADLINE_MILLISECONDS,
        working_directory: None,
        environment_additions: additions.as_slice(),
        environment_removals: &[],
    };
    let outcome = run_gate_command_or_throw(git_commands, &request).map_err(|error| {
        return SnapshotPushError::NativeGate {
            error,
        };
    })?;
    let root_path: PathBuf = match resolve_path(Path::new(root)) {
        Ok(path) => path,
        Err(error) => {
            return Err(SnapshotPushError::Io {
                message: error.to_string(),
            });
        }
    };
    let mut names: Vec<String> = Vec::new();
    for line in outcome.stdout.split('\n') {
        let trimmed: &str = trim_javascript_whitespace(line);
        if trimmed.is_empty() {
            continue;
        }
        let name: String = trimmed.to_owned();
        let absolute: PathBuf = resolve_lexically(root_path.as_path(), Path::new(name.as_str()));
        let relative: String = relative_path_components(root_path.as_path(), absolute.as_path());
        if Path::new(relative.as_str()).is_absolute() || relative.starts_with("..") {
            return Err(SnapshotPushError::RentedMachine {
                error: RentedMachineError::new(format!(
                    "the tracked path {name} is not inside the worktree {root}"
                )),
            });
        }
        names.push(name);
    }
    return Ok(names);
}

/// What:
///  `tracked_names_of` asks the real plain Git program for the tracked paths.
/// Why:
///  Production gate snapshot calls need no injected runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await trackedNamesOf({ root });
/// ```
pub fn tracked_names_of(root: &str) -> Result<Vec<String>, SnapshotPushError> {
    let mut commands: PlainGateCommands = PlainGateCommands::new();
    return tracked_names_of_with(&mut commands, root);
}

/// What:
///  `push_the_gate_snapshot_with` writes the tracked-name list and pushes the archive through injected runners.
/// Why:
///  Tests record tar and mvm calls while the real list file is written in a disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pushTheGateSnapshot({ chosen, root, backend }): Promise<void>
/// ```
pub fn push_the_gate_snapshot_with(
    chosen: &GuestChosen,
    root: &str,
    backend: &GuestScriptBackendWords,
    git_commands: &mut dyn GateCommandRunner,
    hosts: &mut dyn SnapshotHostCommands,
) -> Result<(), SnapshotPushError> {
    let archive_path: PathBuf = match resolve_path(
        Path::new(chosen.log_dir.as_str())
            .join(GATE_SNAPSHOT_ARCHIVE)
            .as_path(),
    ) {
        Ok(path) => path,
        Err(error) => {
            return Err(SnapshotPushError::Io {
                message: error.to_string(),
            });
        }
    };
    let list_path: PathBuf = match resolve_path(
        Path::new(chosen.log_dir.as_str())
            .join(GATE_SNAPSHOT_LIST)
            .as_path(),
    ) {
        Ok(path) => path,
        Err(error) => {
            return Err(SnapshotPushError::Io {
                message: error.to_string(),
            });
        }
    };
    let names: Vec<String> = tracked_names_of_with(git_commands, root)?;
    write_snapshot_list(list_path.as_path(), names.as_slice())?;
    let tar_words: Vec<String> = snapshot_tar_words_of(
        path_text(archive_path.as_path()).as_str(),
        path_text(list_path.as_path()).as_str(),
        root,
    );
    hosts
        .host_command(
            chosen,
            "tar",
            tar_words.as_slice(),
            "host-gate-package.log",
            None,
        )
        .map_err(|refusal| {
            return SnapshotPushError::GuestScript {
                refusal,
            };
        })?;
    hosts
        .ensure_shared_folder(chosen, backend)
        .map_err(|refusal| {
            return SnapshotPushError::GuestScript {
                refusal,
            };
        })?;
    let mut push_words: Vec<String> = backend.mvm_argument_words.clone();
    push_words.push(String::from("push"));
    push_words.push(chosen.name.clone());
    push_words.push(path_text(archive_path.as_path()));
    push_words.push(backend.push_destination_of(GATE_SNAPSHOT_ARCHIVE));
    hosts
        .host_command(
            chosen,
            "mvm",
            push_words.as_slice(),
            "guest-gate-push.log",
            Some(GATE_SNAPSHOT_PUSH_TIMEOUT_MS),
        )
        .map_err(|refusal| {
            return SnapshotPushError::GuestScript {
                refusal,
            };
        })?;
    return Ok(());
}

/// What:
///  `push_the_gate_snapshot` pushes the gate snapshot with the production runners.
/// Why:
///  A rented gate's fallback route uses plain Git,
///  tar and mvm directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pushTheGateSnapshot({ chosen, root, backend });
/// ```
pub fn push_the_gate_snapshot(
    chosen: &GuestChosen,
    root: &str,
    backend: &GuestScriptBackendWords,
) -> Result<(), SnapshotPushError> {
    let mut git_commands: PlainGateCommands = PlainGateCommands::new();
    let mut hosts: RealSnapshotHostCommands = RealSnapshotHostCommands::new();
    return push_the_gate_snapshot_with(chosen, root, backend, &mut git_commands, &mut hosts);
}
