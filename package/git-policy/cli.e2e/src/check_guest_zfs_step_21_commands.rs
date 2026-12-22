//! The concrete command binding the step 21 driver uses over the shared guest helpers.
//! Why:
//!  The shared container test crate already owns step commands,
//!  detached scripts,
//!  shared-folder preparation,
//!  completion and log pulls.
//!  This module binds those pieces to one `ProgramRunner`,
//!  one backend record and one prepared-guest set without copying their logic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runStepCommand(...); await startDetachedGuestScript(...); await awaitDetachedGuestScript(...);
//! ```

/// Import the shared program runner and step-command wrappers.
/// What:
///  `ProgramRunner` is the injectable process seam (sibling direct spawn would hide calls from tests);
///  `run_quiet_step_command` and `run_required_step_command` run logged or quiet steps.
/// Why:
///  Every driver command goes through the shared supervisor and refusal records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runQuietStepCommand, runRequiredStepCommand } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
};

/// Import shared-folder preparation and the completion seam.
/// What:
///  `ensure_guest_shared_folder` makes a backend's shared folder once;
///  `complete_detached_with_runner` waits for a `DONE=` line and pulls the log.
/// Why:
///  Both detached starts and completions call these shared state machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureTheGuestSharedFolder } from './mvm-guest-shared-folder.ts';
/// import { awaitDetachedGuestScript } from './mvm-guest-detached-script.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;

/// Import the detached start and log pull helpers.
/// What:
///  `start_detached_guest_script` writes,
///  pushes and launches a detached script;
///  `pull_guest_log` copies a guest log back and probes a failed copy.
/// Why:
///  The driver's arms use both helpers directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startDetachedGuestScript, pullGuestLog } from './mvm-guest-detached-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_detached_log_files::pull_guest_log;
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;

/// Import backend conversion and virtual provider lookup.
/// What:
///  `execution_backend_words_of` and `execution_backend_words_with_provider` build the script words record;
///  `recorded_provider_of` reads the virtual provider record.
/// Why:
///  Detached scripts and `mvm` argument arrays read the smaller words record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GUEST_BACKENDS, recordedProviderOf } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    execution_backend_words_of,
    execution_backend_words_with_provider,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    recorded_provider_of,
};
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;

/// Import the chosen guest and refused-step models.
/// What:
///  `GuestChosen` holds the guest name and log folder;
///  `GuestScriptRefusal` carries the error class name and sentence.
/// Why:
///  Every helper in this module names one guest and reports one typed refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// import { GuestDriverError } from './mvm-guest-error.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;

/// Import the detached start's request records.
/// What:
///  The start helper takes one logged step request and one quiet request (sibling raw argv would skip the shared log model).
/// Why:
///  The closures hand the shared start helper the exact request types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestQuietCommandRequest, GuestStepCommandRequest } from './mvm-guest-step-command-the-step-ending.ts';
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};

/// Import the shared folder preparation state.
/// What:
///  `PreparedGuests` remembers which guest names already had their shared folder made (sibling `HashSet` would lose the refusal state).
/// Why:
///  One `all` run shares this state across tools,
///  build and run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// Import the shared host command and step bounds.
/// What:
///  `host` runs a logged required command;
///  `LOG_FILE_MODE` is the owner-only file mode;
///  `POOL_INTERVAL` is unused here but bounded waits come from the shared timeout constants.
/// Why:
///  Stamp writes and host pushes keep the same mode and logged behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { host } from './mvm-guest-host-command.ts';
/// import { LOG_FILE_MODE } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::host;
use git_policy_cli_container_tests::guest_options_bounds::LOG_FILE_MODE;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestLogFolder;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// Import filesystem writing and mode options for owner-only files.
/// What:
///  `OpenOptions` creates or truncates a file;
///  `OpenOptionsExt::mode` sets its creation mode;
///  `Write` writes its bytes.
/// Why:
///  The stamp file and detached scripts are readable by their owner alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFile } from 'node:fs/promises';
/// ```
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// Import the cell wrapper that lets two closures share one runner.
/// What:
///  `RefCell` gives interior mutability at run time (sibling `Cell` cannot hold a `&mut` runner).
/// Why:
///  The shared start and pull helpers take separate closures over one runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let runner;
/// ```
use std::cell::RefCell;

/// Import the linked wrapper library's SHA-256 and lowercase hex encoder.
/// What:
///  `sha256` returns the digest bytes;
///  `hexadecimal_of_bytes` spells them in lowercase hex (sibling hand-written SHA-256 is banned).
/// Why:
///  The build stamp records the archive digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;

/// Build the script-helper backend words for one guest.
/// What:
///  `backend_words_for` returns the shared words record,
///  reading a virtual provider record only for `local-beam-gcloud`.
///  `chosen` and `provider_records_directory` are borrowed;
///  the result owns its word lists.
/// Why:
///  A local virtual-provider machine answers its hostname from the record `mvm` wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// backend.hostnameOf(name) reads recordedProviderOf({ name }) for local-beam-gcloud;
/// ```
pub fn backend_words_for(
    backend: &GuestBackend,
    chosen: &GuestChosen,
    provider_records_directory: &Path,
) -> GuestScriptBackendWords {
    // The virtual provider's hostname depends on its machine record.
    // Why: Concrete backends ignore provider text while local-beam-gcloud reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (backend.kind === 'local-beam-gcloud') { ... }
    // ```
    if backend.kind == GuestBackendKind::LocalBeamGcloud {
        // Read the concrete provider word for this machine name.
        // Why: `libvirt` answers the run name and cloud providers answer `mvm-<name>`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const provider = recordedProviderOf({ name: chosen.name });
        // ```
        let provider: String = recorded_provider_of(chosen.name.as_str(), provider_records_directory);
        // Return words carrying that concrete provider rule.
        // Why: Detached script hostname checks read the words record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { ...executionBackendWordsOf(backend), hostnameRule: { kind: 'from-provider', provider } };
        // ```
        return execution_backend_words_with_provider(backend, provider.as_str());
    }
    // Return the concrete backend's words unchanged.
    // Why: Ordinary backends need no record read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return executionBackendWordsOf(backend);
    // ```
    return execution_backend_words_of(backend);
}

/// Start one detached guest script through one runner and prepared state.
/// What:
///  `start_detached` writes the step and launcher files,
///  pushes both after preparing the shared folder,
///  and starts the launcher with the shared detached helper.
///  The runner and state are borrowed;
/// the result is the shared refusal type.
/// Why:
///  The driver's tools,
///  build,
///  pool and arms steps all start scripts this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startDetachedGuestScript({ chosen, script, log, timeoutMilliseconds, nameCheck, backend });
/// ```
#[allow(clippy::too_many_arguments)]
pub fn start_detached<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
    name_check: GuestNameCheck,
) -> Result<(), GuestScriptRefusal> {
    // Share the borrowed runner and prepared state between the three closures.
    // Why: The shared start helper asks for three separate callbacks around one state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let runner = ...; let prepared = ...;
    // ```
    let runner_cell: RefCell<&mut Runner> = RefCell::new(runner);
    let prepared_cell: RefCell<&mut PreparedGuests> = RefCell::new(prepared);
    // Run the shared detached start with closures over that state.
    // Why: Its file writes,
    // pushes and launcher refusal stay the shared implementation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await startDetachedGuestScript(..., ensure, runRequired, runQuiet);
    // ```
    return start_detached_guest_script(
        chosen,
        script,
        log,
        timeout_milliseconds,
        name_check,
        words,
        |call_chosen: &GuestChosen, _call_words: &GuestScriptBackendWords| {
            // Borrow runner and prepared state for the shared folder command.
            // Why: The shared state machine runs one `mvm exec install` at most once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await ensureTheGuestSharedFolder({ chosen: callChosen, backend });
            // ```
            let mut borrowed_runner = runner_cell.borrow_mut();
            let mut borrowed_prepared = prepared_cell.borrow_mut();
            return ensure_guest_shared_folder(
                &mut **borrowed_runner,
                &mut **borrowed_prepared,
                backend,
                call_chosen,
            );
        },
        |request: &GuestStepCommandRequest| {
            // Borrow runner for one required push step.
            // Why: A failed push keeps its failed output as a required step.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await runRequiredStepCommand(request);
            // ```
            let mut borrowed_runner = runner_cell.borrow_mut();
            return run_required_step_command(&mut **borrowed_runner, request);
        },
        |request: &GuestQuietCommandRequest| {
            // Borrow runner for the quiet launcher command.
            // Why: The launcher prints nothing the run reads and its status is the answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await runQuietStepCommand(request);
            // ```
            let mut borrowed_runner = runner_cell.borrow_mut();
            return run_quiet_step_command(&mut **borrowed_runner, request);
        },
    );
}

/// Wait for one detached script and pull its log through one runner.
/// What:
///  `complete_detached` answers the pulled log text or the shared refusal.
///  The runner and words are borrowed.
/// Why:
///  The shared completion polls the guest's last line,
///  pulls the log and judges its status line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds });
/// ```
pub fn complete_detached<Runner: ProgramRunner>(
    runner: &mut Runner,
    words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    log: &str,
    finish_timeout_milliseconds: i64,
) -> Result<String, GuestScriptRefusal> {
    // Delegate to the shared completion hook over the runner.
    // Why: The shared hook wires both real readers to this one process seam.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return completeDetachedWithRunner(runner, backendWords, chosen, log, finishTimeoutMilliseconds);
    // ```
    return complete_detached_with_runner(
        runner,
        words,
        chosen,
        log,
        finish_timeout_milliseconds,
    );
}

/// Pull one guest log through one runner.
/// What:
///  `pull_log` answers the pulled text or the shared refusal.
///  The runner,
///  words and chosen guest are borrowed.
/// Why:
///  The arms step pulls its arm log and reports a failed copy with the guest's own file probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return await pullGuestLog({ chosen, file, log, backend });
/// ```
pub fn pull_log<Runner: ProgramRunner>(
    runner: &mut Runner,
    words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    file: &str,
    log: &str,
) -> Result<String, GuestScriptRefusal> {
    // Share the runner between the pull step and the file-hold probe.
    // Why: The shared pull helper takes both callbacks over one runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await pullGuestLog({ chosen, file, log, backend });
    // ```
    let runner_cell: RefCell<&mut Runner> = RefCell::new(runner);
    // Run the shared log pull.
    // Why: Its absent,
    // held and unknown probe oracles stay shared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await pullGuestLog(...);
    // ```
    return pull_guest_log(
        chosen,
        file,
        log,
        words,
        |request: &GuestStepCommandRequest| {
            // Borrow runner for the pull step.
            // Why: A failed pull is judged by the following quiet file probe.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await runner.runStep(request);
            // ```
            let mut borrowed_runner = runner_cell.borrow_mut();
            return borrowed_runner.run_step(request);
        },
        |request: &GuestQuietCommandRequest| {
            // Borrow runner for the quiet `test -e` probe.
            // Why: Status 0 means held,
            // 1 absent and any other answer unknown.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await runner.runQuiet(request);
            // ```
            let mut borrowed_runner = runner_cell.borrow_mut();
            return borrowed_runner.run_quiet(request);
        },
    );
}

/// Write one host file readable by its owner alone.
/// What:
///  `write_owner_only_file` creates or truncates `path` with the shared log mode and writes `content`.
///  Both texts are borrowed;
/// the result reports a refusal on an I/O failure.
/// Why:
///  The archive stamp carries owner-only permissions in the captured log tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(stamp, `${digest}  subject.tar.gz\n`, { mode: 0o600 });
/// ```
pub fn write_owner_only_file(
    path: &str,
    content: &str,
) -> Result<(), GuestScriptRefusal> {
    // Open the file for writing with owner-only creation mode.
    // Why: A later run truncates the stamp and another account cannot read it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = await open(path, 'w', 0o600);
    // ```
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(LOG_FILE_MODE)
        .open(path)
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    // Write the whole content.
    // Why: The build's digest check reads this exact line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await file.writeFile(content);
    // ```
    file.write_all(content.as_bytes())
        .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
    // Report success after the whole content reached the file.
    // Why: The caller pushes the stamp only on success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// Push one host file into the guest shared folder through the shared host command.
/// What:
///  `push_host_file` builds the `mvm push` words for `from_path` and runs it with its log.
///  The runner and records are borrowed;
/// the result is the shared refusal type.
/// Why:
///  The archive stamp is pushed exactly once before the detached build starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await host({ chosen, command: 'mvm', args: [...backend.mvmArgumentWords, 'push', chosen.name, from, backend.pushDestinationOf(base)], log });
/// ```
#[allow(clippy::too_many_arguments)]
pub fn push_host_file<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    from_path: &str,
    destination_name: &str,
    log: &str,
    timeout_milliseconds: i64,
) -> Result<(), GuestScriptRefusal> {
    // Start with the backend selection words.
    // Why: Every `mvm` command names the backend explicitly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = [...backend.mvmArgumentWords];
    // ```
    let mut argument_words: Vec<String> = backend.mvm_argument_words.clone();
    argument_words.push(String::from("push"));
    argument_words.push(chosen.name.clone());
    argument_words.push(from_path.to_owned());
    argument_words.push(backend.push_destination_of(destination_name));
    // Build the log folder record shared host commands take.
    // Why: The host command writes its output inside the run's log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosenLogFolder = { logDir: chosen.logDir };
    // ```
    let log_folder: GuestLogFolder = GuestLogFolder {
        log_dir: chosen.log_dir.clone(),
    };
    // Run the required logged host command.
    // Why: A failed push keeps its failed output beside its log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await host({ chosen: chosenLogFolder, command: 'mvm', args: argumentWords, log, timeoutMilliseconds });
    // ```
    return host(
        runner,
        &log_folder,
        "mvm",
        argument_words.as_slice(),
        log,
        timeout_milliseconds,
    );
}

/// The lowercase SHA-256 digest of one file.
/// What:
///  `sha256_of_file` reads `path` and returns its hexadecimal digest.
///  The path is borrowed;
/// the result owns the digest text.
/// Why:
///  The build step names the pushed archive's digest in the guest script and stamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(await readFile(path)).digest('hex');
/// ```
pub fn sha256_of_file(path: &str) -> Result<String, GuestScriptRefusal> {
    // Read the whole archive bytes.
    // Why: The digest covers the exact pushed bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = await readFile(path);
    // ```
    let bytes: Vec<u8> = std::fs::read(path)
        .map_err(|error| return GuestScriptRefusal::plain(format!("{path}: {error}")))?;
    // Hash the bytes and spell the digest in lowercase hexadecimal.
    // Why: The build script greps for that exact word in the pushed stamp.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return createHash('sha256').update(bytes).digest('hex');
    // ```
    return Ok(hexadecimal_of_bytes(&sha256(bytes.as_slice())));
}

/// Join a log folder and one log name with POSIX rules.
/// What:
///  `log_path` returns the joined path text (sibling `PathBuf` returned as String is unnecessary here).
/// Why:
///  Every log lookup uses the captured Node `join` spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(chosen.logDir, log);
/// ```
pub fn log_path(
    log_dir: &str,
    log: &str,
) -> String {
    // Join the two words with the shared POSIX joiner.
    // Why: A log name is always relative to the run's log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(logDir, log);
    // ```
    return join_posix(&[log_dir.to_owned(), log.to_owned()]);
}
