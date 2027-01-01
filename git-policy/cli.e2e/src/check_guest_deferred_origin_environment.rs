//! What:
//!  The process facts and guest-script execution the deferred-origin driver
//!  needs on top of the shared guest operations.
//! Why:
//!  A `auto` guest answers the hostname of the concrete provider its record names,
//!  and the shared `run_guest_script` helper builds its guest command line without that record.
//!  This module resolves the record through the shared provider lookup and then runs the script through the shared
//!  words helper so every other word stays identical.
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

/// Import the shared backend-words builder and the shared script-with-words run.
/// What:
///     `execution_backend_words_with_provider` rebuilds the words with a recorded virtual provider;
///     `run_guest_script_with_words` runs one script with already-resolved words and reads its log.
/// Why:
///     `run_guest_script_with_provider` resolves the provider and delegates the command line,
///     step and log read to the shared helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { executionBackendWordsWithProvider, runGuestScriptWithWords } from './guest-execution-hooks.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    execution_backend_words_with_provider,
    run_guest_script_with_words,
};
/// Import the injectable runner the step runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run one step with both streams in its log.
/// Why:
///     Tests and production use the same step path through the supervisor or a scripted runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the chosen guest record the script helpers take.
/// What:
///     `GuestChosen` holds the guest name and log folder.
/// Why:
///     The shared helper names the guest and finds its log from one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;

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
    ///  Only `auto` reads its record;
    ///  every other backend answers an empty provider word that its hostname rule ignores.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (backend.kind !== 'auto') return '';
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
        // if (backend.kind !== 'auto') return '';
        // ```
        if backend.kind != GuestBackendKind::AsksEachPlaceInTurn {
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
    return run_guest_script_with_words(runner, &words, chosen, script, log, timeout_milliseconds);
}
