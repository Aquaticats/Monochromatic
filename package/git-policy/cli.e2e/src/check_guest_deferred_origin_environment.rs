//! What:
//!  The process facts and guest-script execution the deferred-origin driver
//!  needs on top of the shared guest operations.
//! Why:
//!  A `local-beam-gcloud` guest answers the hostname of the concrete provider its record names,
//!  and the shared `run_guest_script` helper builds its guest command line without that record.
//!  This module resolves the record through the shared provider lookup and then runs the script through the shared
//!  step,
//!  script and log operations so every other word stays identical.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const backend = guestBackend();
//! const provider = recordedProviderOf({ name });
//! const words = executionBackendWordsWithProvider(backend, provider);
//! const status = await runStepCommand({ program: 'mvm', argumentWords: guestStepArgumentWords(words, name, guestCommandLine({ name, timeoutMilliseconds, script, backend })) , ... });
//! ```

/// Import `PathBuf` for the provider record folder.
/// What:
///     `PathBuf` owns one filesystem path (siblings `Path` borrows one and `String` is text without path handling).
/// Why:
///     The provider record folder comes from the home folder and an optional override word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the backend record and its virtual-provider kind.
/// What:
///     `GuestBackend` owns the `mvm` words,
/// hostname rule and shared folder
///     (sibling `GuestBackendKind` is the small tag it holds).
/// Why:
///     The environment resolves the concrete provider only for the virtual
///     provider and hands all other backends an empty provider word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    provider_records_folder,
    recorded_provider_of,
};

/// Import the shared backend-words record and its provider-aware builder.
/// What:
///     `GuestScriptBackendWords` is the smaller record guest script helpers
///     read (sibling `GuestBackend` adds create words and flags).
/// Why:
///     Building the words with the recorded provider makes the guest command
///     line check the hostname the concrete provider names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { executionBackendWordsWithProvider } from './guest-execution-hooks.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::execution_backend_words_with_provider;

/// Import the guest script command builders and refusal helper.
/// What:
///     `guest_command_line` quotes one script under the hostname check;
///     `guest_step_argument_words` places it after `exec <name> --`;
///     `guest_command_exit_refusal` names a nonzero status.
/// Why:
///     These are the shared operations the single guest script helper uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestCommandLine } from './mvm-guest-command-line.ts';
/// import { guestStepArgumentWords, guestCommandExitRefusal } from './mvm-guest-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::guest_command_line;
/// Import the two shared command builders a guest script call needs.
/// What:
///     `guest_command_exit_refusal(status, log)` answers the `GuestDriverError` sentence for a nonzero `mvm exec`
///     status;
///     `guest_step_argument_words(words, name, line)` places the quoted command line after `exec <name> --`.
/// Why:
///     `run_guest_script_with_provider` builds the argument words with the first and refuses a failed call with the second,
///     so its words and refusal stay identical to the shared single-script helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestStepArgumentWords, guestCommandExitRefusal } from './mvm-guest-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_single_command::{
    guest_command_exit_refusal,
    guest_step_argument_words,
};

/// Import the chosen guest record and step request model.
/// What:
///     `GuestChosen` holds the guest name and log folder (sibling `GuestStepCommandRequest` adds program,
/// arguments,
/// log and bound).
/// Why:
///     The runner seam takes one typed step request and returns its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// import type { GuestStepCommandRequest } from './mvm-guest-step-command-the-step-ending.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed step request record.
/// What:
///     `GuestStepCommandRequest` holds the log folder,
///     the program,
///     its complete argument array,
///     the log name and the bound,
///     which the runner's step call takes as one value.
/// Why:
///     `run_guest_script_with_provider` packages one `mvm exec` call into this record before handing it to the shared step
///     helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GuestStepCommandRequest { logDirectory: string; program: string; argumentWords: string[]; log: string; timeoutMilliseconds: number }
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::GuestStepCommandRequest;

/// Import the injectable runner and the shared step and log reads.
/// What:
///     `ProgramRunner` is the runner trait;
/// `run_step_command` runs one step request and `read_log` reads its named log.
/// Why:
///     Tests and production use the same step path through the supervisor or a scripted runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runStepCommand, readLog } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the two shared step and log reads.
/// What:
///     `run_step_command(runner, request)` runs one typed step request and answers its status;
///     `read_log(path)` reads a log file back as text.
/// Why:
///     `run_guest_script_with_provider` runs its `mvm exec` request through the first and returns the pulled log through
///     the second,
///     so its process handling and missing-log error stay the shared ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readLog, runStepCommand } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::{
    read_log,
    run_step_command,
};
/// Import the POSIX path joiner.
/// What:
///     `join_posix` joins path parts with `/` and collapses repeated slashes,
///     the way Node's `path.join` does for guest paths.
/// Why:
///     `run_guest_script_with_provider` builds the pulled log's host path from the log folder and log name with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// join(chosen.logDir, log);
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// Import the guest refusal type every step reports.
/// What:
///     `GuestScriptRefusal` carries the TypeScript error class name and
///     sentence (sibling plain strings carry only one of them).
/// Why:
///     A failed `mvm exec` refuses with `GuestDriverError` carrying the log name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptRefusal } from './mvm-guest-error.ts';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// What:
///  The process environment facts the deferred-origin driver reads.
///  `backend_env` owns `MVM_BACKEND` when present (sibling `&str` would borrow process state),
///  `home` owns the account's home folder,
///  and `provider_records_override` owns `MVM_PROVIDER_RECORDS_DIR` when present.
/// Why:
///  A real run reads them from its process,
///  while a test supplies a disposable home and override without changing process-wide variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeferredOriginEnvironment = {
///   readonly backendEnv?: string;
///   readonly home: string;
///   readonly providerRecordsOverride?: string;
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DeferredOriginEnvironment {
    /// The environment word `MVM_BACKEND`,
    /// or absent.
    pub backend_env: Option<String>,
    /// The home folder under which the default provider record folder lives.
    pub home: PathBuf,
    /// The override word `MVM_PROVIDER_RECORDS_DIR`,
    /// or absent.
    pub provider_records_override: Option<String>,
}

/// What:
///     `impl DeferredOriginEnvironment` gives the environment record its process reader and its provider lookups:
///     `from_process` reads the three variables,
///     `provider_records_directory` resolves the record folder,
///     `provider_word` reads the virtual provider's record for one guest,
///     and `backend_words_for` builds the provider-aware backend words.
/// Why:
///     One record carries the variables from the executable or a test to every call that needs a hostname rule,
///     so no function reads the process environment itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DeferredOriginEnvironment { static fromProcess() {} providerRecordsDirectory() {} providerWord(...) {} backendWordsFor(...) {} }
/// ```
impl DeferredOriginEnvironment {
    /// What:
    ///  Read the three environment facts from this process.
    /// Why:
    ///  The CLI binary hands its own process environment to the reusable
    ///  command without tests changing process-wide variables.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// {
    ///   backendEnv: process.env.MVM_BACKEND,
    ///   home: os.homedir(),
    ///   providerRecordsOverride: process.env.MVM_PROVIDER_RECORDS_DIR,
    /// }
    /// ```
    pub fn from_process() -> DeferredOriginEnvironment {
        // What: Read the optional backend word from this process.
        // Why:  An absent variable leaves backend resolution to `--backend`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const backendEnv = process.env.MVM_BACKEND;
        // ```
        let backend_env: Option<String> = match std::env::var("MVM_BACKEND") {
            Ok(word) => Some(word),
            Err(_missing) => None,
        };
        // What: Read the home folder, defaulting to an empty path when absent.
        // Why:  The default provider record folder is built below it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const home = os.homedir();
        // ```
        let home: PathBuf = match std::env::var_os("HOME") {
            Some(path) => PathBuf::from(path),
            None => PathBuf::new(),
        };
        // What: Read the optional provider record override word.
        // Why:  The shared folder lookup trims it and falls back to the home.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const providerRecordsOverride = process.env.MVM_PROVIDER_RECORDS_DIR;
        // ```
        let provider_records_override: Option<String> =
            match std::env::var("MVM_PROVIDER_RECORDS_DIR") {
                Ok(word) => Some(word),
                Err(_missing) => None,
            };
        // What: Return the three owned facts as one record.
        // Why:  The command reads them without touching process state again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { backendEnv, home, providerRecordsOverride };
        // ```
        return DeferredOriginEnvironment {
            backend_env,
            home,
            provider_records_override,
        };
    }

    /// What:
    ///  The folder holding the virtual provider's machine records.
    /// Why:
    ///  The shared lookup applies the override trim and the home fallback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// providerRecordsFolder();
    /// ```
    pub fn provider_records_directory(&self) -> PathBuf {
        // What: Ask the shared provider lookup for the folder.
        // Why:  One function owns the default and override rules.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return providerRecordsFolder();
        // ```
        return provider_records_folder(
            self.home.as_path(),
            self.provider_records_override.as_deref(),
        );
    }

    /// What:
    ///  The concrete provider word for one guest of a backend.
    /// Why:
    ///  Only `local-beam-gcloud` reads its record;
    ///  every other backend answers an empty provider word that its hostname rule ignores.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (backend.kind !== 'local-beam-gcloud') return '';
    /// return recordedProviderOf({ name });
    /// ```
    pub fn provider_word(
        &self,
        backend: &GuestBackend,
        name: &str,
    ) -> String {
        // What: Check whether the backend is the virtual provider.
        // Why:  A concrete backend's hostname does not depend on a record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (backend.kind !== 'local-beam-gcloud') return '';
        // ```
        if backend.kind != GuestBackendKind::LocalBeamGcloud {
            return String::new();
        }
        // What: Read the machine's record from the shared provider folder.
        // Why:  The record names libvirt, beam or gcloud, and an absent or
        //       unreadable record answers empty text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return recordedProviderOf({ name });
        // ```
        let folder: PathBuf = self.provider_records_directory();
        return recorded_provider_of(name, folder.as_path());
    }

    /// What:
    ///  The backend words one guest script call uses.
    /// Why:
    ///  The guest command line checks the hostname the provider record names,
    ///  and every `mvm` word comes from the same record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// executionBackendWordsWithProvider(backend, provider);
    /// ```
    pub fn backend_words_for(
        &self,
        backend: &GuestBackend,
        name: &str,
    ) -> git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords {
        // What: Resolve the concrete provider for this guest.
        // Why:  The provider-aware builder replaces the virtual rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const provider = self.providerWord(backend, name);
        // ```
        let provider: String = self.provider_word(backend, name);
        // What: Build the shared backend words with the resolved provider.
        // Why:  The guest script helper reads hostname, root words and folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return executionBackendWordsWithProvider(backend, provider);
        // ```
        return execution_backend_words_with_provider(backend, provider.as_str());
    }
}

/// What:
///  Run one guest script through `mvm exec`,
///  placing the script as one quoted argument after the guest name.
/// `script` and `log` are borrowed and the returned `String` owns the log text.
/// Why:
///  The shared single-script helper does not read the provider record,
///  so this function builds the same command line through the shared operations with the resolved backend words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = backendWordsFor(backend, chosen.name);
/// const line = guestCommandLine({ name: chosen.name, timeoutMilliseconds, script, backend: words });
/// const status = await runStepCommand({ logDirectory: chosen.logDir, program: 'mvm', argumentWords: guestStepArgumentWords(words, chosen.name, line), log, timeoutMilliseconds });
/// if (status !== 0) throw new GuestDriverError(`mvm exec exited ${status}; see ${log}`);
/// return await readLog({ path: join(chosen.logDir, log) });
/// ```
pub fn run_guest_script_with_provider<Runner: ProgramRunner>(
    runner: &mut Runner,
    environment: &DeferredOriginEnvironment,
    backend: &GuestBackend,
    chosen: &GuestChosen,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
) -> Result<String, GuestScriptRefusal> {
    // What: Build the backend words for this call, including any recorded
    // provider.
    // Why:  The hostname check and arguments come from these words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = environment.backendWordsFor(backend, chosen.name);
    // ```
    let words = environment.backend_words_for(backend, chosen.name.as_str());
    // What: Build the guest command line with hostname check, timeout and
    // shell quotation.
    // Why:  A run outside its guest stops before the script's first word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = guestCommandLine({ name: chosen.name, timeoutMilliseconds, script, backend: words });
    // ```
    let line: String =
        guest_command_line(chosen.name.as_str(), timeout_milliseconds, script, &words);
    // What: Build the complete `mvm` argument array for `exec`.
    // Why:  No argument is passed through a shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argumentWords = guestStepArgumentWords(words, chosen.name, line);
    // ```
    let argument_words: Vec<String> =
        guest_step_argument_words(&words, chosen.name.as_str(), line.as_str());
    // What: Package the log folder, program, words, log name and bound into
    // one typed step request.
    // Why:  The shared runner opens the log and enforces the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { logDirectory: chosen.logDir, program: 'mvm', argumentWords, log, timeoutMilliseconds };
    // ```
    let request: GuestStepCommandRequest = GuestStepCommandRequest {
        log_directory: chosen.log_dir.clone(),
        program: String::from("mvm"),
        argument_words,
        log: log.to_owned(),
        timeout_milliseconds,
    };
    // What: Run the step through the shared step command helper.
    // Why:  The runner owns process groups, capture, bounds and signal holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = await runStepCommand(request);
    // ```
    let status: i32 = run_step_command(runner, &request)?;
    // What: Refuse a nonzero `mvm exec` with the captured sentence and log
    // name.
    // Why:  The caller tells the person which log to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status !== 0) throw new GuestDriverError(`mvm exec exited ${status}; see ${log}`);
    // ```
    if status != 0 {
        return Err(guest_command_exit_refusal(status, log));
    }
    // What: Join the log folder and log name with Node's POSIX rules.
    // Why:  The log may be named outside the folder and still lands in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(chosen.logDir, log);
    // ```
    let path: String = join_posix(&[chosen.log_dir.clone(), log.to_owned()]);
    // What: Read and return the whole log text.
    // Why:  The log is the evidence a step judges.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await readLog({ path });
    // ```
    return read_log(path.as_str());
}
