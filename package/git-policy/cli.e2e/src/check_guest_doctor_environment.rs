//! Host environment and provider-aware guest script words for the ZFS doctor driver.

/// Import the two shared builders of backend words.
/// What:
///     `execution_backend_words_of(backend)` builds the guest's backend words from the backend alone;
///     `execution_backend_words_with_provider(backend, provider)` rebuilds them with a virtual provider's concrete
///     provider word,
///     so the hostname rule names that provider.
/// Why:
///     `backend_words_for` calls the second for the virtual provider and the first for every other backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { executionBackendWordsOf, executionBackendWordsWithProvider } from './guest-execution-hooks.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    execution_backend_words_of,
    execution_backend_words_with_provider,
};
/// Import the backend record and the provider lookups.
/// What:
///     `GuestBackend` owns the backend kind and its `mvm` words;
///     `GuestBackendKind` is its kind tag;
///     `provider_records_folder(home, override)` resolves the folder holding virtual-provider records;
///     `recorded_provider_of(name, folder)` reads one guest's recorded provider word.
/// Why:
///     This module reads the provider record only for a `local-beam-gcloud` backend,
///     and hands all other backends the plain words.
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
/// Import the provider-aware backend words record.
/// What:
///     `GuestScriptBackendWords` holds the guest name words,
///     hostname rule and shared folder that guest script helpers read.
/// Why:
///     `backend_words_for` answers one of these records for the doctor's script calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptBackendWords } from './mvm-guest-backend-words.ts';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// Import the owned path type of the account home folder.
/// What:
///     `PathBuf` is a heap-allocated owned filesystem path,
///     whose sibling `&Path` is a borrowed path the standard library functions take.
/// Why:
///     The environment record owns the home folder for the run,
///     so it is not tied to the lifetime of the caller's variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readonly home: string;
/// ```
use std::path::PathBuf;

/// The home folder and provider record override a run reads.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckGuestDoctorEnvironment {
    /// The account home used when `MVM_PROVIDER_RECORDS_DIR` is absent.
    pub home: PathBuf,
    /// The provider records override word when the variable is set.
    pub provider_records_override: Option<String>,
}

/// What:
///     `impl CheckGuestDoctorEnvironment` gives the environment record its process reader and provider lookups:
///     `from_process_environment` reads `HOME` and `MVM_PROVIDER_RECORDS_DIR`,
///     `with_values` builds an explicit one for a test,
///     `provider_records_directory` resolves the record folder and `backend_words_for` builds one guest's backend words.
/// Why:
///     One record carries those facts from the executable or a disposable case to every call that names a guest,
///     so no step reads the process environment itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CheckGuestDoctorEnvironment { static fromProcessEnvironment() {} static withValues(...) {} providerRecordsDirectory() {} backendWordsFor(...) {} }
/// ```
impl CheckGuestDoctorEnvironment {
    /// Read the two values from this process.
    pub fn from_process_environment() -> CheckGuestDoctorEnvironment {
        let home: PathBuf = match std::env::var_os("HOME") {
            Some(value) => PathBuf::from(value),
            None => PathBuf::from("/"),
        };
        let provider_records_override: Option<String> =
            std::env::var("MVM_PROVIDER_RECORDS_DIR").ok();
        return CheckGuestDoctorEnvironment {
            home,
            provider_records_override,
        };
    }

    /// Build an explicit environment for a disposable case.
    pub fn with_values(
        home: PathBuf,
        provider_records_override: Option<String>,
    ) -> CheckGuestDoctorEnvironment {
        return CheckGuestDoctorEnvironment {
            home,
            provider_records_override,
        };
    }

    /// The folder holding virtual provider records for this run.
    pub fn provider_records_directory(&self) -> PathBuf {
        return provider_records_folder(
            self.home.as_path(),
            self.provider_records_override.as_deref(),
        );
    }

    /// Build the script words for one guest,
    /// reading its provider record now.
    pub fn backend_words_for(
        &self,
        backend: &GuestBackend,
        name: &str,
    ) -> GuestScriptBackendWords {
        if backend.kind == GuestBackendKind::LocalBeamGcloud {
            let directory: PathBuf = self.provider_records_directory();
            let provider: String = recorded_provider_of(name, directory.as_path());
            return execution_backend_words_with_provider(backend, provider.as_str());
        }
        return execution_backend_words_of(backend);
    }
}
