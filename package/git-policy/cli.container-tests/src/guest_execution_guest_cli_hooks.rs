//! What:
//!  The hooks that connect one guest CLI's existing typed options to its backend words,
//!  guest script argument array,
//!  shared folder preparation,
//!  detached script completion and refusal records.
//! Why:
//!  The option,
//!  backend,
//!  script-text and refusal models are already ported;
//!  this module is the execution seam that runs their commands through one
//!  injectable program runner and keeps the captured outcomes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
//! const backend = resolveGuestBackend({ raw, env });
//! await ensureTheGuestSharedFolder({ chosen, backend });
//! const printed = await guest({ chosen, script, log, timeoutMilliseconds });
//! const pulled = await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds });
//! ```

/// Import the existing option parser and clap command record.
/// Why:
/// The guest CLI's public flags and defaults stay in the option module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestDriverOptions } from './mvm-guest-options.ts';
/// ```
use crate::guest_options_options::{
    GuestDriverOptions,
    guest_driver_options,
};

/// Import the clap command and its conversion to shared options.
/// Why:
/// A production Rust runner parses its flags with clap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'commander';
/// ```
use crate::guest_options_clap::{
    GuestDriverCommand,
    guest_driver_options_from_command,
};

/// Import the backend table and resolution helpers.
/// Why:
/// The run's word and environment resolve to the typed backend record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGuestBackend, guestBackendWordOf } from './mvm-guest-backend.ts';
/// ```
use git_policy_rented_try::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
};

/// Import the backend resolution and its typed refusal.
/// Why:
/// A run that names no backend refuses before any step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGuestBackend } from './mvm-guest-backend.ts';
/// ```
use crate::guest_options_backend_resolution::{
    GuestBackendChoiceError,
    guest_backend_word_of,
    resolve_guest_backend,
};

/// Import the chosen guest record and the existing backend-words record.
/// Why:
/// The older pure guest helpers take these two smaller models.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_rented_try::guest_script_backend_words::{
    GuestHostnameRule,
    GuestScriptBackendWords,
};
/// Import the chosen guest record that names the guest,
/// its log folder and its backend to every hook below.
use crate::guest_script_chosen_run::GuestChosen;

/// Import the single guest script command builder and refusal.
/// Why:
/// `guest` places one quoted script after the guest name and `--`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestStepArgumentWords, guestExitStatus } from './mvm-guest-script.ts';
/// ```
use crate::guest_script_single_command::{
    guest_command_exit_refusal,
    guest_step_argument_words,
};

/// Import the command-line builder for a guest script.
/// Why:
/// It checks the guest hostname and runs the script under the guest timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestCommandLine } from './mvm-guest-command-line.ts';
/// ```
use git_policy_rented_try::guest_script_script_text::guest_command_line;

/// Import the shared-folder preparation,
/// refusal and answer reader.
/// Why:
/// A backend without a mounted share makes the folder once per guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureTheGuestSharedFolder, sharedFolderAnswer } from './mvm-guest-shared-folder.ts';
/// ```
use crate::guest_script_shared_folder::{
    PreparedGuests,
    SHARED_FOLDER_LOG,
    ensure_the_guest_shared_folder,
    shared_folder_answer,
    shared_folder_command_argument_words,
};

/// Import the step and host request models.
/// Why:
/// The runner receives the same typed records every helper uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestStepCommandRequest, GuestHostCommandRequest } from './mvm-guest-step-command-the-step-ending.ts';
/// ```
use git_policy_rented_try::guest_script_step_ending::GuestStepCommandRequest;

/// Import the timeout bounds and path join used by the hooks.
/// Why:
/// The shared-folder command and pulled log path use those captured rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOST_COMMAND_TIMEOUT_MS } from './mvm-guest-bounds.ts';
/// import { join } from 'node:path';
/// ```
use git_policy_rented_try::guest_script_host_paths::join_posix;
/// Import the host command bound that the shared-folder command runs under.
use git_policy_rented_try::guest_script_time_bounds::HOST_COMMAND_TIMEOUT_MS;

/// Import the detached completion and its real log readers.
/// Why:
/// Completion waits for `DONE=`,
/// pulls the log and judges its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { awaitDetachedGuestScript } from './mvm-guest-detached-script.ts';
/// import { lastLineFromTheGuest, pullGuestLog } from './mvm-guest-detached-script-the-guest-log-files.ts';
/// ```
use crate::guest_script_detached_await::await_detached_guest_script;

/// Import the injectable runner and log reader.
/// Why:
/// The hooks run real commands through the runner seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runStepCommand, readLog } from './mvm-guest-step-command.ts';
/// ```
use crate::guest_execution_program_runner::ProgramRunner;
/// Import the log reader that the completion hook reads the guest log file through.
use crate::guest_execution_step_commands::read_log;

/// Import the guest refusal type and clock pieces.
/// Why:
/// Completion measures its bound on the wall clock and reports refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now(); await wait(ms);
/// ```
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusal;
/// Import the wall clock pieces:
/// completion measures its bound from `SystemTime::now` and sleeps through `Duration`.
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// What:
///  The typed values one guest CLI selection read from its command line and environment.
///  `backend` is a Result because a mistyped environment word refuses here.
/// Why:
///  The options,
///  the legacy backend word and the resolved backend are read from the same argv and compared as one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestCliSelection = { options: GuestDriverOptions; backendWord: string; backend: GuestBackend };
/// ```
pub struct GuestCliSelection {
    /// The parsed step,
    /// guest name,
    /// log folder and keep flag.
    pub options: GuestDriverOptions,
    /// The backend word the command line gave after its step,
    /// or empty text.
    pub backend_word: String,
    /// The resolved backend,
    /// or the typed refusal.
    pub backend: Result<GuestBackend, GuestBackendChoiceError>,
}

/// Read the legacy guest CLI words and resolve the run's backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// const backend = resolveGuestBackend({ raw: guestBackendWordOf({ argv }) || undefined, env });
/// ```
pub fn select_guest_cli(
    argv: &[String],
    default_name: &str,
    default_log_dir: &str,
    env_word: Option<&str>,
) -> GuestCliSelection {
    // Read the shared options with the caller's defaults.
    // Why: The legacy scanner keeps the first word as the step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = guestDriverOptions({ argv, defaultName, defaultLogDir });
    // ```
    let options: GuestDriverOptions = guest_driver_options(argv, default_name, default_log_dir);
    // Read the backend word after the step.
    // Why: An empty word falls through to the environment variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backendWord = guestBackendWordOf({ argv });
    // ```
    let backend_word: String = guest_backend_word_of(argv);
    let raw: Option<&str> = if backend_word.is_empty() {
        None
    } else {
        Some(backend_word.as_str())
    };
    let backend: Result<GuestBackend, GuestBackendChoiceError> =
        resolve_guest_backend(raw, env_word);
    return GuestCliSelection {
        options,
        backend_word,
        backend,
    };
}

/// Convert the clap command's flags into the shared driver options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestDriverOptionsFromCommand(command, defaultName, defaultLogDir);
/// ```
pub fn guest_cli_options_from_command(
    command: &GuestDriverCommand,
    default_name: &str,
    default_log_dir: &str,
) -> GuestDriverOptions {
    // Reuse the existing clap-to-model conversion.
    // Why: The parser and defaults stay in one module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return guestDriverOptionsFromCommand(command, defaultName, defaultLogDir);
    // ```
    return guest_driver_options_from_command(command, default_name, default_log_dir);
}

/// Resolve one clap command's backend from its `--backend` flag and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolveGuestBackend({ raw: command.backendWord, env });
/// ```
pub fn guest_cli_backend_from_command(
    command: &GuestDriverCommand,
    env_word: Option<&str>,
) -> Result<GuestBackend, GuestBackendChoiceError> {
    // Read the parsed backend word and fall through to the environment.
    // Why: The clap enum already rejected a mistyped flag word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolveGuestBackend({ raw: command.backendWord, env });
    // ```
    let raw: Option<String> = command.backend_word();
    return resolve_guest_backend(raw.as_deref(), env_word);
}

/// Convert the shared driver options into the chosen guest facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = { name: options.name, logDir: options.logDir };
/// ```
pub fn guest_cli_chosen_of(options: &GuestDriverOptions) -> GuestChosen {
    // Copy the name and log folder into the smaller guest facts record.
    // Why: Every guest script helper names those two host-side facts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: options.name, logDir: options.logDir };
    // ```
    return GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
}

/// Convert the full backend record into the smaller words record the script helpers read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = { mvmArgumentWords, rootWords, actionWords, guestSharedFolder,
///   pushDestinationOf: backend.pushDestinationOf, makesTheSharedFolder, hostnameOf: backend.hostnameOf };
/// ```
pub fn execution_backend_words_of(backend: &GuestBackend) -> GuestScriptBackendWords {
    // Copy every word list and derive the hostname rule from the backend kind.
    // Why: The existing script helpers use the smaller record and a provider name
    // for the virtual provider.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind, mvmArgumentWords, rootWords, hostnameRule, ... };
    // ```
    let rule: GuestHostnameRule = match backend.kind {
        GuestBackendKind::Libvirt => GuestHostnameRule::TheNameItself,
        GuestBackendKind::AsksEachPlaceInTurn => GuestHostnameRule::FromMachineRecord,
        _ => GuestHostnameRule::PrefixedWithMvm,
    };
    return GuestScriptBackendWords {
        mvm_argument_words: backend.mvm_argument_words.clone(),
        root_words: backend.root_words.clone(),
        action_words: backend.action_words.clone(),
        guest_shared_folder: backend.guest_shared_folder.clone(),
        push_destination_prefix: backend.push_destination_of(""),
        makes_the_shared_folder: backend.makes_the_shared_folder.clone(),
        hostname_rule: rule,
    };
}

/// Convert the full backend record with one recorded virtual provider word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = executionBackendWordsOf(backend, provider);
/// ```
pub fn execution_backend_words_with_provider(
    backend: &GuestBackend,
    provider: &str,
) -> GuestScriptBackendWords {
    // Replace only the virtual provider's hostname rule with the recorded provider.
    // Why: A libvirt machine made by the virtual provider answers its run name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...executionBackendWordsOf(backend), hostnameRule: { kind: 'from-provider', provider } };
    // ```
    let words: GuestScriptBackendWords = execution_backend_words_of(backend);
    if backend.kind == GuestBackendKind::AsksEachPlaceInTurn {
        let rule: GuestHostnameRule = GuestHostnameRule::FromProvider(provider.to_owned());
        return GuestScriptBackendWords {
            hostname_rule: rule,
            ..words
        };
    }
    return words;
}

/// Run one guest script with already-resolved backend words and answer the log it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = await runStepCommand({ program: 'mvm', argumentWords: [...words.mvmArgumentWords, 'exec', name, '--', guestCommandLine(...)], log, timeoutMilliseconds });
/// if (status !== 0) throw new GuestDriverError(`mvm exec exited ${status}; see ${log}`);
/// return await readLog(join(chosen.logDir, log));
/// ```
pub fn run_guest_script_with_words<Runner: ProgramRunner>(
    runner: &mut Runner,
    words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
) -> Result<String, GuestScriptRefusal> {
    // Build the guest command line, place it as one argument and run `mvm exec`.
    // Why: The guest checks its own hostname before the script's first word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = guestCommandLine({ name: chosen.name, timeoutMilliseconds, script, backend: words });
    // const status = await runStepCommand({ logDirectory: chosen.logDir, program: 'mvm', argumentWords: guestStepArgumentWords(words, chosen.name, line), log, timeoutMilliseconds });
    // if (status !== 0) throw new GuestDriverError(`mvm exec exited ${status}; see ${log}`);
    // return await readLog(join(chosen.logDir, log));
    // ```
    let line: String =
        guest_command_line(chosen.name.as_str(), timeout_milliseconds, script, words);
    let argument_words: Vec<String> =
        guest_step_argument_words(words, chosen.name.as_str(), line.as_str());
    let request: GuestStepCommandRequest = GuestStepCommandRequest {
        log_directory: chosen.log_dir.clone(),
        program: String::from("mvm"),
        argument_words,
        log: log.to_owned(),
        timeout_milliseconds,
    };
    let status: i32 = runner.run_step(&request)?;
    if status != 0 {
        return Err(guest_command_exit_refusal(status, log));
    }
    let log_path: String = join_posix(&[chosen.log_dir.clone(), log.to_owned()]);
    return read_log(log_path.as_str());
}

/// Run one guest script through `mvm exec` and answer the log it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = await runStepCommand({ program: 'mvm', argumentWords: [...backend.mvmArgumentWords, 'exec', name, '--', guestCommandLine(...)], log, timeoutMilliseconds });
/// if (status !== 0) throw new GuestDriverError(`mvm exec exited ${status}; see ${log}`);
/// return await readLog(join(chosen.logDir, log));
/// ```
pub fn run_guest_script<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
) -> Result<String, GuestScriptRefusal> {
    // Resolve the backend's words once and delegate the step to the shared words helper.
    // Why: Every caller that already resolved words shares this one script run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = executionBackendWordsOf(backend);
    // return await runGuestScriptWithWords({ runner, words, chosen, script, log, timeoutMilliseconds });
    // ```
    let words: GuestScriptBackendWords = execution_backend_words_of(backend);
    return run_guest_script_with_words(runner, &words, chosen, script, log, timeout_milliseconds);
}

/// Make the guest shared folder where the backend mounts none,
/// once per process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ensureTheGuestSharedFolder({ chosen, backend });
/// ```
pub fn ensure_guest_shared_folder<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    // Reuse the shared-folder state machine and run its command through the runner.
    // Why: The one `mvm exec install` command is kept by the existing module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = await run({ chosen, argumentWords: backend.makesTheSharedFolder, backend });
    // if (status !== 0) throw new Error(sharedFolderRefusal(...));
    // ```
    let words: GuestScriptBackendWords = execution_backend_words_of(backend);
    let failure: std::cell::RefCell<Option<GuestScriptRefusal>> = std::cell::RefCell::new(None);
    let outcome: Result<(), GuestScriptRefusal> = ensure_the_guest_shared_folder(
        prepared,
        &words,
        chosen.name.as_str(),
        |command: &[String]| {
            // Turn one folder-making command into a logged step request.
            // Why: The existing state machine hands the backend's own command words.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return await runStepCommand({ logDirectory: chosen.logDir, program: 'mvm', argumentWords: [...], log: SHARED_FOLDER_LOG, timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS });
            // ```
            let argument_words: Vec<String> =
                shared_folder_command_argument_words(&words, chosen.name.as_str(), command);
            let request: GuestStepCommandRequest = GuestStepCommandRequest {
                log_directory: chosen.log_dir.clone(),
                program: String::from("mvm"),
                argument_words,
                log: String::from(SHARED_FOLDER_LOG),
                timeout_milliseconds: HOST_COMMAND_TIMEOUT_MS,
            };
            return match runner.run_step(&request) {
                Ok(status) => status,
                Err(error) => {
                    *failure.borrow_mut() = Some(error);
                    return -1;
                }
            };
        },
        || return shared_folder_answer(chosen),
    );
    let started_failure: Option<GuestScriptRefusal> = failure.into_inner();
    if let Some(error) = started_failure {
        return Err(error);
    }
    return outcome;
}

/// The milliseconds of the current wall clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now();
/// ```
fn now_milliseconds() -> i64 {
    // Read the wall clock since the Unix epoch in milliseconds.
    // Why: Completion compares the clock with its deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Date.now();
    // ```
    return match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX),
        Err(_before_epoch) => 0,
    };
}

/// Complete one detached guest script with the injected last-line and pull readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds, lastLine, pull });
/// ```
pub fn complete_detached_guest_script<LastLine, Pull>(
    chosen: &GuestChosen,
    log: &str,
    finish_timeout_milliseconds: i64,
    last_line: LastLine,
    pull: Pull,
) -> Result<String, GuestScriptRefusal>
where
    LastLine: FnMut(&GuestChosen, &str) -> Result<String, GuestScriptRefusal>,
    Pull: FnMut(&GuestChosen, &str, &str) -> Result<String, GuestScriptRefusal>,
{
    // Delegate to the shared completion state machine with the real wall clock
    // and a thread sleep for its poll spacing.
    // Why: The captured completion and refusal records stay owned by the existing module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds, lastLine, pull });
    // ```
    let now = || return now_milliseconds();
    let wait = |milliseconds: i64| {
        // Sleep for the poll spacing without changing any process-wide state.
        // Why: A sync helper keeps this completion usable from plain test threads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await wait(milliseconds);
        // ```
        let bounded: u64 = u64::try_from(milliseconds).unwrap_or(0);
        std::thread::sleep(Duration::from_millis(bounded));
    };
    return await_detached_guest_script(
        chosen,
        log,
        finish_timeout_milliseconds,
        last_line,
        pull,
        now,
        wait,
    );
}
