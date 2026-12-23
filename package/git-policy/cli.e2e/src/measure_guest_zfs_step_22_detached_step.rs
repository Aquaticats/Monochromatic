//! What:
//!  The step 22 driver's selection of log readers by backend and its detached script start,
//!  wait,
//!  pull and discard sequence.
//! Why:
//!  A backend that mounts the shared folder is read on this host,
//!  while a backend that makes the folder inside the guest is asked through `mvm`,
//!  and every step 22 script runs detached with its own status line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/e2e/step-22-arms/detached-step.ts
//! const readers = readersOfOneRun({ home, backend: guestBackend() });
//! await readers.discard({ chosen, file: log });
//! await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck: 'step' });
//! return await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds, lastLine: readers.lastLine, pull: readers.pull });
//! ```

/// What:
///  `RefCell` lets the step start and completion closures share one mutable
///  runner and one prepared-guest set without changing the process.
/// Why:
///  The shared start and pull helpers each take several callbacks that all issue runner calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closures close over the same `runner` variable.
/// ```
use std::cell::RefCell;

/// What:
///  `GuestBackend` is the full backend record;
///  `execution_backend_words_of` projects it into the smaller script-helper record.
/// Why:
///  Whether a backend mounts the share decides which readers a run gets,
///  and the guest-asking readers take the script-helper record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // backend.makesTheSharedFolder decides the reader pair.
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    complete_detached_guest_script,
    ensure_guest_shared_folder,
    execution_backend_words_of,
    execution_backend_words_with_provider,
};

/// What:
///  `ProgramRunner` is the injectable program boundary every step command uses.
/// Why:
///  Production uses the shared supervisor while tests record intended calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(program, args)
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;

/// What:
///  `GuestBackend` is the full backend record the folder rule reads.
/// Why:
///  Whether a backend mounts the shared folder decides its readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    recorded_provider_of,
};

/// What:
///  `Path` borrows the provider record folder when building the script words.
/// Why:
///  A virtual provider guest answers the hostname its record names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path.join(recordsDirectory, `${name}.json`)
/// ```
use std::path::Path;

/// What:
///  The step command helpers run through the shared runner seam and keep failed output and timeouts.
/// Why:
///  Starting a detached script pushes two files and starts one launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runRequiredStepCommand, runQuietStepCommand } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
};

/// What:
///  The script-level backend words and the chosen guest facts.
/// Why:
///  The shared detached helpers name the guest and place commands by these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// What:
///  `GuestChosen` is the host-side identity of one guest run:
///  the guest name it drives and the folder its host logs land in.
///  Its sibling `GuestScriptBackendWords` above is the words record the detached helpers read.
/// Why:
///  the log readers and the detached start below name the guest and place their host logs through this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-chosen-run';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;

/// What:
///  The detached-script log readers that ask the guest through `mvm`,
///  and the discard command that removes an earlier log inside the guest.
/// Why:
///  A backend that makes the shared folder inside the guest keeps its log there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { discardGuestLog, lastLineFromTheGuest, pullGuestLog } from './mvm-guest-detached-script-the-guest-log-files.ts';
/// ```
use git_policy_cli_container_tests::guest_script_detached_log_files::{
    discard_guest_log,
    last_line_from_the_guest,
    pull_guest_log,
};

/// What:
///  The shared detached-script start and its guest-name check placement.
/// Why:
///  Step 22 scripts carry the guest-name check in their step file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startDetachedGuestScript } from './mvm-guest-detached-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;

/// What:
///  The refusal type and the step request records.
/// Why:
///  Every reader and start call answers or reports through those shared types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestDriverError } from './mvm-guest-error.ts';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// What:
///  `GuestNameCheck` says which of a detached script's two files carries the check that the guest name matches:
///  `Launcher`,
///  `Step` or `None`.
///  Its sibling `detached_script_files` in the same module builds those two files.
/// Why:
///  the detached starts below pass the caller's choice of where the name check runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestNameCheck } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-script-text';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
/// What:
///  `PreparedGuests` records the guests a process has already prepared its shared folder
///  for,
///  so the folder-making command runs once per guest name.
///  Its sibling `GuestChosen` above names the guest that record is keyed by.
/// Why:
///  the detached start below hands the caller's record on,
///  keeping that one command shared across the arms' pushes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-shared-folder';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// What:
///  `GuestHostCommandRequest` is one host query run without a log,
///  `GuestQuietCommandRequest` is one step whose output is not read,
///  and `GuestStepCommandRequest` is one logged step command with its log folder and name.
/// Why:
///  the detached start and its readers below take and hand out these request shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestHostCommandRequest, GuestQuietCommandRequest, GuestStepCommandRequest } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-step-ending';
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};

/// What:
///  The host-side share path reader and file operations.
/// Why:
///  A backend that mounts the share lets this host read its log directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { discardSharedLog, lastLineWithText, pullSharedLog, sharedFile } from './host-shared-log.ts';
/// ```
use crate::measure_guest_zfs_step_22_host_shared_log::{
    discard_shared_log,
    last_line_with_text,
    pull_shared_log,
    shared_file,
};

/// What:
///  The reader pair a step 22 run uses for one backend.
///  The enum keeps the two backend shapes apart (sibling struct with optional
///  fields would allow an impossible mixed state).
/// Why:
///  The mounted backend reads the host share while the guest-asking backend executes `mvm` calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Readers = { lastLine: LastLine; pull: Pull; discard: Discard };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Step22LogReaders {
    /// A backend that mounts the shared folder on this host.
    HostShare {
        /// The home the guest's machine store stands under.
        home: String,
    },
    /// A backend that keeps the shared folder inside the guest.
    GuestAsking {
        /// The backend record whose words the guest-asking commands name.
        backend: GuestBackend,
    },
}

/// What:
///  Choose one run's three log readers by the backend's folder rule.
///  `home` and `backend` are borrowed and the returned reader record owns its home or backend copy.
/// Why:
///  A backend that names `makesTheSharedFolder` keeps the log out of this host's reach,
///  so its three readers must ask the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (backend.makesTheSharedFolder !== undefined) return guestAskingReaders;
/// return hostShareReaders;
/// ```
pub fn readers_of_one_run(
    home: &str,
    backend: &GuestBackend,
) -> Step22LogReaders {
    // A backend that makes the shared folder keeps it inside the guest.
    // Why: There is no host share to read for that backend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (backend.makesTheSharedFolder !== undefined) return ...;
    // ```
    if backend.makes_the_shared_folder.is_some() {
        return Step22LogReaders::GuestAsking {
            backend: backend.clone(),
        };
    }
    // A mounting backend reads its log from the host's own share folder.
    // Why: A busy guest agent then hides no finished script's log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { lastLine: hostLastLine, pull: hostPull, discard: hostDiscard };
    // ```
    return Step22LogReaders::HostShare {
        home: home.to_owned(),
    };
}

/// What:
///  This `impl` block gives `Step22LogReaders` its three log operations on the host share:
///  reading the last line of a detached script's log,
///  pulling that log back,
///  and discarding an earlier copy inside the guest.
/// Why:
///  a backend that makes the shared folder inside the guest keeps its logs there,
///  so the completion loop needs a reader,
///  a pull and a discard for that shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { lastLine: hostLastLine, pull: hostPull, discard: hostDiscard }
/// ```
impl Step22LogReaders {
    /// What:
    ///  Read the last line of one detached script's log.
    ///  `chosen` and `file` are borrowed;
    ///  the answer owns the line because it comes from a file or a command's captured output.
    /// Why:
    ///  The completion loop asks for this line until it carries a status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readers.lastLine({ chosen, file });
    /// ```
    pub fn last_line<Runner: ProgramRunner>(
        &self,
        runner: &mut Runner,
        chosen: &GuestChosen,
        file: &str,
    ) -> Result<String, GuestScriptRefusal> {
        match self {
            // Read the mounted share's own file on this host.
            // Why: No guest command is needed when the share is mounted here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await lastLineWithText({ path: sharedFile({ home, name: chosen.name, file }) });
            // ```
            Step22LogReaders::HostShare {
                home,
            } => {
                // Build the share file path for this guest and file.
                // Why: The mounted share lives under the guest's machine folder.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const path = sharedFile({ home, name: chosen.name, file });
                // ```
                let path: String =
                    shared_file(home.as_str(), chosen.name.as_str(), file);
                return Ok(last_line_with_text(path.as_str()));
            }
            // Ask the guest for the log's last line through `mvm exec`.
            // Why: The backend keeps the log inside the guest's own folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await lastLineFromTheGuest({ chosen, file, backend });
            // ```
            Step22LogReaders::GuestAsking {
                backend,
            } => {
                // Project the backend into the smaller script-helper record.
                // Why: The guest-asking helper takes that record's words.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const words = backend;
                // ```
                let words: GuestScriptBackendWords =
                    execution_backend_words_of(backend);
                // Run the bounded host query and keep its standard output.
                // Why: `tail --lines=1` prints the status line once the script ends.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const answer = await runGateCommand({ program: 'mvm', args: [...], deadlineMilliseconds: HOST_COMMAND_TIMEOUT_MS });
                // return answer.stdout;
                // ```
                return last_line_from_the_guest(
                    chosen,
                    file,
                    &words,
                    |request: &GuestHostCommandRequest| {
                        // Run the host query through the shared runner.
                        // Why: The runner captures both streams and its status.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // return await runner.runHost(request);
                        // ```
                        let outcome = runner.run_host(request)?;
                        // Project to the older status-and-stdout answer.
                        // Why: The shared last-line helper reads that record.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // return { status: outcome.status, stdout: outcome.stdout };
                        // ```
                        return Ok(outcome.as_host_answer());
                    },
                );
            }
        };
    }

    /// What:
    ///  Pull one detached script's log into the run's log folder and answer its whole text.
    ///  `chosen`,
    ///  `file` and `log` are borrowed;
    ///  the answer owns the copied text.
    /// Why:
    ///  The run keeps the guest's log as evidence and judges its status and markers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readers.pull({ chosen, file, log });
    /// ```
    pub fn pull<Runner: ProgramRunner>(
        &self,
        runner: &mut Runner,
        chosen: &GuestChosen,
        file: &str,
        log: &str,
    ) -> Result<String, GuestScriptRefusal> {
        match self {
            // Copy the mounted share's log into the run's log folder.
            // Why: The mounted share is a host folder and needs no guest copy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await pullSharedLog({ home, name: chosen.name, file, logDir: chosen.logDir });
            // ```
            Step22LogReaders::HostShare {
                home,
            } => {
                return pull_shared_log(
                    home.as_str(),
                    chosen.name.as_str(),
                    file,
                    chosen.log_dir.as_str(),
                );
            }
            // Pull the log through `mvm pull` and probe the guest on failure.
            // Why: The guest keeps the log inside its own folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await pullGuestLog({ chosen, file, log, backend });
            // ```
            Step22LogReaders::GuestAsking {
                backend,
            } => {
                // Project the backend into the smaller script-helper record.
                // Why: The guest pull helper takes that record's words.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const words = backend;
                // ```
                let words: GuestScriptBackendWords =
                    execution_backend_words_of(backend);
                // Share the mutable runner between the pull and probe closures.
                // Why: The helper calls both callbacks in one operation.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // both closures call the same runner
                // ```
                let runner_cell: RefCell<&mut Runner> = RefCell::new(&mut *runner);
                // Pull the log through a logged step.
                // Why: `mvm pull` writes the host copy and keeps its own log.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return await runner.runStep(request);
                // ```
                let run_step = |request: &GuestStepCommandRequest| {
                    let mut borrowed = runner_cell.borrow_mut();
                    return borrowed.run_step(request);
                };
                // Ask whether the guest holds the file when the copy failed.
                // Why: A log the guest never wrote answers empty text.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return await runner.runQuiet(request);
                // ```
                let run_quiet = |request: &GuestQuietCommandRequest| {
                    let mut borrowed = runner_cell.borrow_mut();
                    return borrowed.run_quiet(request);
                };
                return pull_guest_log(
                    chosen,
                    file,
                    log,
                    &words,
                    run_step,
                    run_quiet,
                );
            }
        };
    }

    /// What:
    ///  Remove a previous attempt's log before a new detached script starts.
    ///  `chosen` and `file` are borrowed;
    ///  the answer is unit or a refusal.
    /// Why:
    ///  An old status line would otherwise be read as the new script's end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readers.discard({ chosen, file });
    /// ```
    pub fn discard<Runner: ProgramRunner>(
        &self,
        runner: &mut Runner,
        chosen: &GuestChosen,
        file: &str,
    ) -> Result<(), GuestScriptRefusal> {
        match self {
            // Remove the mounted share's old log from this host.
            // Why: The share is a host folder, so a host file removal suffices.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await discardSharedLog({ home, name: chosen.name, file });
            // ```
            Step22LogReaders::HostShare {
                home,
            } => {
                return discard_shared_log(
                    home.as_str(),
                    chosen.name.as_str(),
                    file,
                );
            }
            // Remove the old log inside the guest through `mvm exec`.
            // Why: The backend keeps the log inside the guest's own folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await discardGuestLog({ chosen, file, backend });
            // ```
            Step22LogReaders::GuestAsking {
                backend,
            } => {
                // Project the backend into the smaller script-helper record.
                // Why: The guest discard helper takes that record's words.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const words = backend;
                // ```
                let words: GuestScriptBackendWords =
                    execution_backend_words_of(backend);
                // Run the quiet removal command through the shared runner.
                // Why: A nonzero removal is a guest driver refusal.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return await runner.runQuiet(request);
                // ```
                return discard_guest_log(
                    chosen,
                    file,
                    &words,
                    |request: &GuestQuietCommandRequest| {
                        return runner.run_quiet(request);
                    },
                );
            }
        };
    }
}

/// What:
///  Start one detached guest script,
///  wait for its own `DONE=` line and pull its log.
///  `runner` and `prepared` are mutable shared state;
///  `chosen`,
///  `backend`,
///  `home`,
///  `script` and `log` are borrowed;
///  timeouts are milliseconds and the answer owns the pulled log.
/// Why:
///  The guest build and arm scripts run for minutes and report their status
///  in a log the host reads the way its backend allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readers.discard({ chosen, file: log });
/// await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck: 'step' });
/// return await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds, lastLine: readers.lastLine, pull: readers.pull });
/// ```
pub fn detached_step<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    provider_records_directory: &Path,
    home: &str,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
    finish_timeout_milliseconds: i64,
) -> Result<String, GuestScriptRefusal> {
    // Choose the three readers this backend's folder rule allows.
    // Why: The mounted backend reads this host while the other asks the guest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readers = readersOfOneRun({ home, backend });
    // ```
    let readers: Step22LogReaders = readers_of_one_run(home, backend);
    // Remove the previous attempt's log before the new script starts.
    // Why: A stale status line would end the new wait at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await readers.discard({ chosen, file: log });
    // ```
    readers.discard(runner, chosen, log)?;
    // Project the backend into the script-helper record for the start call.
    // Why: The shared starter names backend words,
    // root words and the shared folder from that record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = backend;
    // ```
    let words: GuestScriptBackendWords = script_words_of(
        backend,
        chosen.name.as_str(),
        provider_records_directory,
    );
    // Start the detached script through the shared starter,
    // sharing the runner and prepared-guest state across its callbacks.
    // Why: The starter pushes two files through the runner and starts the launcher.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck: 'step' }, ...);
    // ```
    let start_result: Result<(), GuestScriptRefusal> = {
        // Share the runner with the ensure, required and quiet callbacks.
        // Why: The starter calls all three callbacks inside one operation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // closures close over the same runner
        // ```
        let runner_cell: RefCell<&mut Runner> = RefCell::new(&mut *runner);
        // Share the prepared-guest set with the ensure callback.
        // Why: A backend without a mounted share makes its folder once per guest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const prepared = new Set<string>();
        // ```
        let prepared_cell: RefCell<&mut PreparedGuests> = RefCell::new(&mut *prepared);
        // Run the shared detached start with one closure per callback.
        // Why: Writes the scripts,
        // pushes them and starts the launcher under its bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck: 'step', backend }, ensure, required, quiet);
        // ```
        start_detached_guest_script(
            chosen,
            script,
            log,
            timeout_milliseconds,
            GuestNameCheck::Step,
            &words,
            |ensure_chosen: &GuestChosen, _ensure_words: &GuestScriptBackendWords| {
                // Borrow the runner and prepared set for this ensure call.
                // Why: The shared folder helper runs one command and marks the guest.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return await ensureTheGuestSharedFolder({ chosen: ensure_chosen, backend });
                // ```
                let mut runner_borrow = runner_cell.borrow_mut();
                let mut prepared_borrow = prepared_cell.borrow_mut();
                return ensure_guest_shared_folder(
                    &mut **runner_borrow,
                    &mut **prepared_borrow,
                    backend,
                    ensure_chosen,
                );
            },
            |request: &GuestStepCommandRequest| {
                // Borrow the runner for one required push step.
                // Why: A push that fails keeps its output and refuses.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return await runRequiredStepCommand(request);
                // ```
                let mut runner_borrow = runner_cell.borrow_mut();
                return run_required_step_command(&mut **runner_borrow, request);
            },
            |request: &GuestQuietCommandRequest| {
                // Borrow the runner for the quiet launcher start.
                // Why: The launcher's own exit status is the only output it has.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return await runQuietStepCommand(request);
                // ```
                let mut runner_borrow = runner_cell.borrow_mut();
                return run_quiet_step_command(&mut **runner_borrow, request);
            },
        )
    };
    // Stop on a refused start before waiting for any log.
    // Why: A refused launcher or push means no script is writing a log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // a throw skips the wait below
    // ```
    start_result?;
    // Share the runner and readers between the completion callbacks.
    // Why: The completion polls the last line and pulls the log through the same runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds, lastLine: readers.lastLine, pull: readers.pull });
    // ```
    let runner_cell: RefCell<&mut Runner> = RefCell::new(&mut *runner);
    let last_line = |call_chosen: &GuestChosen, file: &str| {
        // Borrow the runner for one last-line look.
        // Why: A mounted reader makes no runner call while a guest reader does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await readers.lastLine({ chosen: call_chosen, file });
        // ```
        let mut runner_borrow = runner_cell.borrow_mut();
        return readers.last_line(&mut **runner_borrow, call_chosen, file);
    };
    let pull = |call_chosen: &GuestChosen, file: &str, pull_log: &str| {
        // Borrow the runner for one log pull.
        // Why: A mounted pull reads a host file while a guest pull runs `mvm`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await readers.pull({ chosen: call_chosen, file, log: pull_log });
        // ```
        let mut runner_borrow = runner_cell.borrow_mut();
        return readers.pull(&mut **runner_borrow, call_chosen, file, pull_log);
    };
    // Wait for the status line,
    // pull the log and refuse empty,
    // timed-out or nonzero endings.
    // Why: The shared completion state machine owns those judgements.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds, lastLine, pull });
    // ```
    return complete_detached_guest_script(
        chosen,
        log,
        finish_timeout_milliseconds,
        last_line,
        pull,
    );
}

/// What:
///  The script-helper backend words one detached step names its guest with.
///  `backend`,
///  `name` and the record folder are borrowed;
///  the answer owns its word lists and hostname rule.
/// Why:
///  A virtual provider guest's step file checks the hostname its record names,
///  while other backends use their own hostname rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// backend.hostnameOf(name);
/// ```
fn script_words_of(
    backend: &GuestBackend,
    name: &str,
    provider_records_directory: &Path,
) -> GuestScriptBackendWords {
    // Only the virtual provider needs its machine record for the hostname.
    // Why: Every concrete backend answers from its own kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (backend.kind !== 'local-beam-gcloud') return backend;
    // ```
    if backend.kind == GuestBackendKind::LocalBeamGcloud {
        // Read the concrete provider from the machine's record.
        // Why: Libvirt answers the run name while cloud providers answer `mvm-<name>`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const provider = recordedProviderOf({ name });
        // ```
        let provider: String = recorded_provider_of(name, provider_records_directory);
        return execution_backend_words_with_provider(backend, provider.as_str());
    }
    return execution_backend_words_of(backend);
}

/// Sidecar tests for the step 22 detached step and reader selection.
#[cfg(test)]
#[path = "measure_guest_zfs_step_22_detached_step_tests.rs"]
mod tests;
