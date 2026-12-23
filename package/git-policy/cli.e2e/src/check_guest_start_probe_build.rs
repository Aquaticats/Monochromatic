//! What:
//! pushing the checkout and building the probe handler in the guest.
//! Why:
//! the build is detached and its refusal carries the log's tail;
//! a missing host copy reports the wait refusal and its diagnostic line.

/// What:
///  `AdoptionGuestTarget` pairs one resolved backend record with the backend words the guest script helpers read.
///  Its sibling `GuestBackend` is the backend record alone.
/// Why:
///  this module pushes the snapshot and starts the build script on that adopted guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// What:
///  `guest_build_end_of` reads the pulled build log and says whether the guest build
///  ended with status zero (`GuestBuildEnd::Ended`) or failed with a status word and
///  the log's last lines (`GuestBuildEnd::Failed`).
///  Its sibling `done_status_of` in the container tests only reads the status line,
///  without the log's tail.
///  `BUILD_LOG` is the build log's name,
///  `CRATE_BUILD_TIMEOUT_MILLISECONDS` the bound the guest build may take,
///  and `BUILD_FINISH_MARGIN_MILLISECONDS` the extra wait the host allows past it.
/// Why:
///  a refused wait is turned into the guest's own build failure this way,
///  and the whole run waits the marker plus the margin before calling the build overdue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BUILD_FINISH_MARGIN_MILLISECONDS, BUILD_LOG, CRATE_BUILD_TIMEOUT_MILLISECONDS, GuestBuildEnd, guestBuildEndOf } from './check-guest-start-probe-fixture.ts';
/// ```
use crate::check_guest_start_probe_fixture::{
    BUILD_FINISH_MARGIN_MILLISECONDS,
    BUILD_LOG,
    CRATE_BUILD_TIMEOUT_MILLISECONDS,
    GuestBuildEnd,
    guest_build_end_of,
};
/// What:
///  `crate_build_script` builds the shell script that compiles the shipped release and
///  the raised-deadline release in the guest from the pushed checkout snapshot.
/// Why:
///  the guest build this module starts runs exactly this script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { crateBuildScript } from './check-guest-start-probe-scripts-build.ts';
/// ```
use crate::check_guest_start_probe_scripts_build::crate_build_script;
/// What:
///  `complete_detached_with_runner` waits for one detached guest script to write its
///  last line and pulls its log through the run's real `mvm` readers.
///  Its sibling `start_detached_guest_script` only starts the script.
/// Why:
///  after starting the build detached,
///  this module waits for its end to learn whether the guest build passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { completeDetachedWithRunner } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-guest-cli-completion';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
/// What:
///  `ensure_guest_shared_folder` makes the guest's shared folder once per process for a backend that mounts none.
///  Its sibling `forget_prepared_guests` in the same module clears that record.
/// Why:
///  the detached launcher file is pushed into that folder,
///  so the folder must exist before the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureGuestSharedFolder } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-guest-cli-hooks';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
/// What:
///  `push_worktree_snapshot` copies this checkout into one archive and pushes it into the guest,
///  ready for the guest to build.
///  Its sibling `push_worktree_snapshot_in_checkout` resolves the package folder itself.
/// Why:
///  the guest builds from that snapshot,
///  never from the caller's working tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushWorktreeSnapshot } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-host-command';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::push_worktree_snapshot;
/// What:
///  `ProgramRunner` is the injectable runner that starts one program with an argument array and answers how it ended.
///  Its sibling in the same module is the production implementation over the shared program supervisor.
/// Why:
///  the build helpers here are generic over it so a test can drive the whole guest build without starting `mvm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-program-runner';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// What:
///  `run_required_step_command` runs one step command that must succeed and keeps its failed output beside its log,
///  while `run_quiet_step_command` runs one step whose output the run does not read and
///  answers the status it exited with.
///  Their sibling `run_step_command` returns the status without keeping a failure.
/// Why:
///  the detached launcher takes one closure of each kind,
///  and this module wires both to the one borrowed runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runQuietStepCommand, runRequiredStepCommand } from '@monochromatic-dev/git-policy-cli-container-tests/guest-execution-step-commands';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
};
/// What:
///  `GuestFacts` is the guest's `mvm` name and its host log folder as one small record.
///  Its sibling `GuestChosen` carries the same two values inside the chosen-run record.
/// Why:
///  the snapshot push takes this narrower record,
///  built here from the chosen run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-guest-facts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// What:
///  `GuestChosen` is the host-side identity of one guest run:
///  the guest name it drives and the folder its host logs land in.
///  Its sibling `GuestFacts` is the same pair under a narrower name.
/// Why:
///  the build start and the log read-back both name the guest and its log folder through this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-chosen-run';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// What:
///  `start_detached_guest_script` writes the step and launcher files,
///  pushes both into the guest's shared folder and starts the launcher detached.
///  Its sibling `detached_launcher_argument_words` names the command it starts.
/// Why:
///  the crate build must outlive the `mvm exec` call that starts it,
///  and this module has to keep watching the runner while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startDetachedGuestScript } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-detached-start';
/// ```
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
/// What:
///  `join_posix` joins path parts with Node's POSIX `node:path` rules.
///  Its sibling `basename_posix` takes the last component alone.
/// Why:
///  the host copy of the build log sits in the chosen log folder,
///  and the refusal sentence must name that path the way the TypeScript driver did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { joinPosix } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-host-paths';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
/// What:
///  `GuestScriptRefusal` is the one failure type of a guest script step:
///  the sentence it carries and which error class it stands for,
///  `GuestDriverError` or a plain `Error`.
///  Its sibling `GuestScriptRefusalKind` names those two classes alone.
/// Why:
///  every refusal this module builds or passes through has this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-refusal';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// What:
///  `GuestNameCheck` says which of a detached script's two files carries the check that the guest name matches:
///  `Launcher`,
///  `Step` or `None`.
/// Why:
///  the detached crate build checks the guest name in its launcher,
///  because a refused launcher must stop the build before the step file runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestNameCheck } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-script-text';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
/// What:
///  `PreparedGuests` records the guests a process has already prepared its shared folder for,
///  so the folder-making command runs once per guest name.
/// Why:
///  the detached start asks to ensure the folder,
///  and passing the caller's record keeps that one command shared across starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-shared-folder';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// What:
///  `GuestStepCommandRequest` is the full description of one logged step command:
///  log folder,
///  program,
///  argument words,
///  log name and bound.
///  Its sibling `GuestQuietCommandRequest` drops the log and keeps program,
///  words and bound.
/// Why:
///  the two closures this module hands to the detached start receive one request of
///  each shape and forward it to the shared command helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestQuietCommandRequest, GuestStepCommandRequest } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-step-ending';
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
/// What:
///  `RefCell` is a run-time checked mutable borrow that can be reached through a shared reference,
///  called interior mutability.
///  Its sibling `Cell` moves values in and out and cannot hand out a `&mut` reference.
/// Why:
///  the detached start needs three closures that all mutate the one borrowed runner,
///  and Rust allows only one mutable borrow of it at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let runner; // one shared closure variable
/// ```
use std::cell::RefCell;
/// What:
///  `ErrorKind` is the small category of a Rust input/output error,
///  such as not found or permission denied,
///  which `io::Error::kind` answers.
/// Why:
///  the read-back of the host build log names the same error message Node does,
///  keyed on these categories instead of message text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ENOENT, EACCES, EISDIR } from 'node:fs';
/// ```
use std::io::ErrorKind;
/// What:
///  `Path` is a borrowed filesystem path slice.
///  Its sibling `PathBuf` owns and grows a path,
///  and `&str` is plain text with no path rules.
/// Why:
///  the snapshot push takes the package folder as a borrowed path and the caller keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Path } from 'node:path';
/// ```
use std::path::Path;

/// Where one driver reports diagnostic lines that TypeScript wrote to stderr.
pub trait StartProbeDiagnostics {
    /// Report one diagnostic line.
    fn report_line(
        &mut self,
        line: &str,
    );
}

/// The production diagnostic sink that prints to standard error.
pub struct TerminalStartProbeDiagnostics;

/// What:
///  This `impl` block makes `TerminalStartProbeDiagnostics` a `StartProbeDiagnostics` sink by giving its one method,
///  which prints each line with `eprintln!`.
/// Why:
///  the production run reads diagnostic lines back from one trait object,
///  while a test can pass a sink that collects the lines instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// TerminalStartProbeDiagnostics implements StartProbeDiagnostics {
///   reportLine(line: string): void { console.error(line); }
/// }
/// ```
impl StartProbeDiagnostics for TerminalStartProbeDiagnostics {
    /// Print one line to standard error.
    fn report_line(
        &mut self,
        line: &str,
    ) {
        eprintln!("{line}");
    }
}

/// Format one operating-system read error with Node's message shape.
fn node_read_error(
    path: &str,
    error: std::io::Error,
) -> String {
    return match error.kind() {
        ErrorKind::NotFound => format!("ENOENT: no such file or directory, open '{path}'"),
        ErrorKind::PermissionDenied => format!("EACCES: permission denied, open '{path}'"),
        ErrorKind::IsADirectory => String::from("EISDIR: illegal operation on a directory, read"),
        _ => error.to_string(),
    };
}

/// Read one host log copy with Node-compatible missing-file wording.
fn read_host_copy(path: &str) -> Result<String, String> {
    return match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) => Err(node_read_error(path, error)),
    };
}

/// The refusal a failed build wait earns,
/// read from the pulled host copy.
fn refusal_from_the_log(
    text: &str,
    caught: GuestScriptRefusal,
) -> GuestScriptRefusal {
    return match guest_build_end_of(text) {
        GuestBuildEnd::Ended => caught,
        GuestBuildEnd::Failed {
            status,
            tail,
        } => GuestScriptRefusal::guest_driver(format!(
            "{BUILD_LOG}: the guest build ended {status}; the last {} line(s) of its own log are:\n{}",
            tail.len(),
            tail.join("\n")
        )),
    };
}

/// Read the host copy back after a wait refusal and answer the refusal to throw.
fn refusal_after_the_wait<Diagnostics: StartProbeDiagnostics>(
    chosen: &GuestChosen,
    caught: GuestScriptRefusal,
    diagnostics: &mut Diagnostics,
) -> GuestScriptRefusal {
    let path: String = join_posix(&[chosen.log_dir.clone(), BUILD_LOG.to_owned()]);
    return match read_host_copy(path.as_str()) {
        Ok(text) => refusal_from_the_log(text.as_str(), caught),
        Err(unreadable) => {
            diagnostics.report_line(format!(
                "{BUILD_LOG}: the host copy could not be read back after the wait refused: {unreadable}"
            ).as_str());
            caught
        }
    };
}

/// Start the detached crate build script through the shared launcher helpers.
fn start_detached_build<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    script: &str,
) -> Result<(), GuestScriptRefusal> {
    let cell: RefCell<&mut Runner> = RefCell::new(runner);
    let mut ensure = |guest: &GuestChosen, _words: &_| {
        let mut guard = cell.borrow_mut();
        let runner_ref: &mut Runner = &mut **guard;
        return ensure_guest_shared_folder(
            runner_ref,
            prepared,
            &target.backend,
            guest,
        );
    };
    let mut run_required = |request: &GuestStepCommandRequest| {
        let mut guard = cell.borrow_mut();
        let runner_ref: &mut Runner = &mut **guard;
        return run_required_step_command(runner_ref, request);
    };
    let mut run_quiet = |request: &GuestQuietCommandRequest| {
        let mut guard = cell.borrow_mut();
        let runner_ref: &mut Runner = &mut **guard;
        return run_quiet_step_command(runner_ref, request);
    };
    return start_detached_guest_script(
        chosen,
        script,
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MILLISECONDS,
        GuestNameCheck::Launcher,
        &target.words,
        &mut ensure,
        &mut run_required,
        &mut run_quiet,
    );
}

/// Push the checkout snapshot and build the probe handler in the guest.
pub fn build_in_guest<Runner: ProgramRunner, Diagnostics: StartProbeDiagnostics>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
    package_root: &Path,
    diagnostics: &mut Diagnostics,
) -> Result<(), GuestScriptRefusal> {
    let facts: GuestFacts = GuestFacts {
        name: chosen.name.clone(),
        log_dir: chosen.log_dir.clone(),
    };
    push_worktree_snapshot(runner, &target.backend, &facts, package_root)?;
    let script: String = crate_build_script();
    start_detached_build(runner, prepared, target, chosen, script.as_str())?;
    let finish_timeout: i64 =
        CRATE_BUILD_TIMEOUT_MILLISECONDS + BUILD_FINISH_MARGIN_MILLISECONDS;
    return match complete_detached_with_runner(
        runner,
        &target.words,
        chosen,
        BUILD_LOG,
        finish_timeout,
    ) {
        Ok(_pulled) => Ok(()),
        Err(caught) => Err(refusal_after_the_wait(chosen, caught, diagnostics)),
    };
}
