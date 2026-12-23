//! Runner adapters shared by the forced-act guest driver operations.
//!
//! What:
//!  Resolves backend words with a recorded virtual provider,
//!  runs one guest script through the injectable program runner and pulls one guest log.
//! Why:
//!  The forced-act driver uses the existing guest script,
//!  step command and log helpers while keeping the provider hostname and the runner seam.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! guest({ chosen, script, log, timeoutMilliseconds });
//! pullGuestLog({ chosen, file, log, backend });
//! ```

/// Import this driver's error type.
/// What:
///     `CheckGuestForcedActError` is the driver's failure value,
///     carrying the original error class name and the refusal sentence;
///     `plain` builds a plain `Error`.
/// Why:
///     Every helper here answers `Result<_, CheckGuestForcedActError>`,
///     so a refused script,
///     pull or missing marker keeps the class and words the captured TypeScript threw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('the pulled log lacks ...; ...');
/// ```
use crate::check_guest_forced_act_error::CheckGuestForcedActError;
/// Import the three shared backend-word and chosen-guest builders.
/// What:
///     `execution_backend_words_of(backend)` builds a guest's backend words from the backend alone;
///     `execution_backend_words_with_provider(backend, provider)` rebuilds them with a virtual provider's concrete
///     provider;
///     `guest_cli_chosen_of(options)` answers the chosen guest record from parsed driver options.
/// Why:
///     `backend_words_of` picks the first two by backend kind,
///     and `chosen_of` delegates to the third so the option conversion stays shared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { executionBackendWordsOf, executionBackendWordsWithProvider, guestCliChosenOf } from './guest-execution-hooks.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    execution_backend_words_of,
    execution_backend_words_with_provider,
    guest_cli_chosen_of,
};
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run one step with both streams in its log and one quiet step;
///     a production runner starts real `mvm`,
///     and a scripted runner records the commands instead.
/// Why:
///     The script,
///     pull and log helpers here are generic in `Runner: ProgramRunner`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the shared log reader.
/// What:
///     `read_log(path)` reads a log file back as text and answers the missing-file sentence when it is absent.
/// Why:
///     `run_guest_script_with_words` reads the step's own log back through it after a zero status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readFile(join(chosen.logDir, log), 'utf8');
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::read_log;
/// Import the backend record and the provider lookups.
/// What:
///     `GuestBackend` owns the backend kind and its `mvm` words;
///     `GuestBackendKind` is its kind tag;
///     `provider_records_folder(home, override)` resolves the folder holding virtual-provider records;
///     `recorded_provider_of(name, folder)` reads one guest's recorded provider.
/// Why:
///     `backend_words_of` reads the provider record only for a `local-beam-gcloud` backend,
///     and hands every other backend the plain words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type GuestBackend, GuestBackendKind, providerRecordsFolder, recordedProviderOf } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    provider_records_folder,
    recorded_provider_of,
};
/// Import the guest facts record the recipe step takes.
/// What:
///     `GuestFacts` holds the guest's name and log folder.
/// Why:
///     `facts_of` builds one from parsed driver options for the recipe helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the shared parsed driver options record.
/// What:
///     `GuestDriverOptions` holds the parsed step,
///     guest name,
///     log folder and `--keep-guest` flag.
/// Why:
///     `chosen_of` and `facts_of` read the guest name and log folder from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestDriverOptions = { step: string; name: string; logDir: string; keepGuest: boolean };
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the provider-aware backend words record.
/// What:
///     `GuestScriptBackendWords` holds the guest name words,
///     hostname rule and shared folder that guest script helpers read.
/// Why:
///     The helpers here take those words to build command lines,
///     start and pull logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptBackendWords } from './mvm-guest-backend-words.ts';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     The helpers here take one to name their guest and find its logs,
///     and `chosen_of` answers one from the options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the shared guest-log pull.
/// What:
///     `pull_guest_log(chosen, file, log, words, runStep, runQuiet)` runs `mvm pull` through the two runner closures and
///     answers the pulled log's text.
/// Why:
///     `pull_log_with_runner` wraps it with its shared runner closures so the arm steps pull their evidence logs the same
///     way the other drivers do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pullGuestLog } from './mvm-guest-detached-script-the-guest-log-files.ts';
/// ```
use git_policy_cli_container_tests::guest_script_detached_log_files::pull_guest_log;
/// Import the POSIX path joiner.
/// What:
///     `join_posix` joins path parts with `/` and collapses repeated slashes,
///     the way Node's `path.join` does.
/// Why:
///     `run_guest_script_with_words` builds the host log path from the log folder and log name with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// join(chosen.logDir, log);
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
/// Import the builder of one guest's command line.
/// What:
///     `guest_command_line(name, timeout, script, words)` wraps a script in the hostname check,
///     root words,
///     `timeout` and shell quoting for the backend words.
/// Why:
///     `run_guest_script_with_words` sends every script through that line so no call runs outside its guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestCommandLine } from './mvm-guest-command-line.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::guest_command_line;
/// Import the shared exit-status refusal and argument-word builders.
/// What:
///     `guest_exit_status(status, log)` answers the `GuestDriverError` refusal for a nonzero step status;
///     `guest_step_argument_words(words, name, line)` places the quoted line after `exec <name> --`.
/// Why:
///     `run_guest_script_with_words` builds its argument words with the second and refuses a failed script with the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestExitStatus, guestStepArgumentWords } from './mvm-guest-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_single_command::{
    guest_exit_status,
    guest_step_argument_words,
};
/// Import the two request records the runner closures take.
/// What:
///     `GuestStepCommandRequest` holds a logged step's log folder,
///     program,
///     argument words,
///     log and bound;
///     `GuestQuietCommandRequest` is the same without a log.
/// Why:
///     `run_guest_script_with_words` sends its step as the first,
///     and `pull_log_with_runner` writes one closure over each record type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GuestStepCommandRequest { logDirectory: string; program: string; argumentWords: string[]; log: string; timeoutMilliseconds: number }
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
/// Import the shared mutable cell the pull closures borrow through.
/// What:
///     `RefCell` lets a value be borrowed mutably through a shared reference,
///     checking the borrow at run time instead of compile time (its sync sibling is `Mutex`).
/// Why:
///     `pull_log_with_runner` hands two closures to the shared pull,
///     and both need the same runner mutably at call time;
///     the cell is what lets both share it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cell = { current: runner };
/// ```
use std::cell::RefCell;
/// Import the borrowed and owned path types.
/// What:
///     `Path` is a borrowed filesystem path,
///     whose owned sibling is `PathBuf`;
///     `metadata_or_plain_error` takes the borrowed one and `backend_words_of` builds an owned home path.
/// Why:
///     The provider record folder is built from the home folder as an owned `PathBuf` and passed borrowed to the lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Resolve the backend words a resolved backend gives one guest name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// backend.hostnameOf(name);
/// ```
pub fn backend_words_of(
    backend: &GuestBackend,
    name: &str,
) -> GuestScriptBackendWords {
    // Only the virtual provider reads a record to decide its concrete hostname.
    if backend.kind == GuestBackendKind::LocalBeamGcloud {
        let home: PathBuf = match std::env::var_os("HOME") {
            Some(value) => PathBuf::from(value),
            None => PathBuf::from("/"),
        };
        let override_value: Option<String> = std::env::var("MVM_PROVIDER_RECORDS_DIR").ok();
        let folder: PathBuf =
            provider_records_folder(home.as_path(), override_value.as_deref());
        let provider: String = recorded_provider_of(name, folder.as_path());
        return execution_backend_words_with_provider(backend, provider.as_str());
    }
    return execution_backend_words_of(backend);
}

/// Convert the driver options into the chosen guest record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = { name: options.name, logDir: options.logDir };
/// ```
pub fn chosen_of(options: &GuestDriverOptions) -> GuestChosen {
    return guest_cli_chosen_of(options);
}

/// Convert the driver options into the smaller guest facts record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = { name: options.name, logDir: options.logDir };
/// ```
pub fn facts_of(options: &GuestDriverOptions) -> GuestFacts {
    return GuestFacts {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
}

/// Run one guest script through `mvm exec` and answer its log text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await guest({ chosen, script, log, timeoutMilliseconds });
/// ```
pub fn run_guest_script_with_words<Runner: ProgramRunner>(
    runner: &mut Runner,
    words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
) -> Result<String, CheckGuestForcedActError> {
    // Build the hostname check, timeout and quoted script as one guest command.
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
    guest_exit_status(status, log)?;
    let log_path: String = join_posix(&[chosen.log_dir.clone(), log.to_owned()]);
    let text: String = read_log(log_path.as_str())?;
    return Ok(text);
}

/// Pull one guest log through the runner and answer its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pullGuestLog({ chosen, file, log, backend });
/// ```
pub fn pull_log_with_runner<Runner: ProgramRunner>(
    runner: &mut Runner,
    words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    file: &str,
    log: &str,
) -> Result<String, CheckGuestForcedActError> {
    // Share one mutable runner between the step and quiet probe closures.
    let cell: RefCell<&mut Runner> = RefCell::new(runner);
    let mut run_step = |request: &GuestStepCommandRequest| {
        let mut guard = cell.borrow_mut();
        let runner_ref: &mut Runner = &mut **guard;
        return runner_ref.run_step(request);
    };
    let mut run_quiet = |request: &GuestQuietCommandRequest| {
        let mut guard = cell.borrow_mut();
        let runner_ref: &mut Runner = &mut **guard;
        return runner_ref.run_quiet(request);
    };
    let pulled: String =
        pull_guest_log(chosen, file, log, words, &mut run_step, &mut run_quiet)?;
    return Ok(pulled);
}

/// Check that one pulled log holds every marker in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const marker of markers) if (!pulled.includes(marker)) throw new Error(`... lacks ${marker}; ...`);
/// ```
pub fn require_log_markers(
    pulled: &str,
    markers: &[&str],
    subject: &str,
    because: &str,
) -> Result<(), CheckGuestForcedActError> {
    for marker in markers {
        if !pulled.contains(marker) {
            return Err(CheckGuestForcedActError::plain(format!(
                "{subject} lacks {marker}; {because}"
            )));
        }
    }
    return Ok(());
}

/// Check that one path exists,
/// naming the absent path in the failure.
pub fn metadata_or_plain_error(
    path: &Path,
) -> Result<std::fs::Metadata, CheckGuestForcedActError> {
    return match std::fs::metadata(path) {
        Ok(metadata) => Ok(metadata),
        Err(error) => Err(CheckGuestForcedActError::plain(error.to_string())),
    };
}
