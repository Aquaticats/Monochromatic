//! What:
//!  The backend words and guest hostname one settling-command run uses.
//! Why:
//!  The TypeScript driver takes the shared backend record,
//!  reads a virtual provider's record for its hostname and converts the record into the script helper's backend words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const backend = guestBackend();
//! backend.hostnameOf(chosen.name);
//! ```

/// Import the backend kinds,
/// record and provider record lookup.
/// What:
///     `GuestBackendKind`,
/// `GuestBackend`,
/// `provider_records_folder` and `recorded_provider_of` are the shared backend model and record reader.
/// Why:
///     The virtual provider's hostname depends on the concrete provider record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBackend, recordedProviderOf, virtualGuestHostnameOf } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    provider_records_folder,
    recorded_provider_of,
};

/// Import the existing backend-words conversion.
/// What:
///     `execution_backend_words_with_provider` converts the full record into
///     the script helpers' words record for one recorded provider.
/// Why:
///     The script helpers take the smaller words record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { executionBackendWordsWithProvider } from './mvm-guest-backend-words.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::execution_backend_words_with_provider;
/// Import the backend words record the script helpers take.
/// What:
///     `GuestScriptBackendWords` holds the guest name words,
///     hostname rule and shared folder that guest script helpers read,
///     the smaller sibling of the full `GuestBackend`.
/// Why:
///     `backend_words_for` answers one of these after applying a virtual provider's recorded hostname,
///     which is what the script helpers accept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptBackendWords } from './mvm-guest-backend-words.ts';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;

/// Import the typed environment record for the provider record folder.
/// What:
///     `CheckGuestSettlingEnvironment` carries the record folder override and home.
/// Why:
///     The provider record read uses those two values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_environment.ts'
/// ```
use crate::check_guest_settling_environment::CheckGuestSettlingEnvironment;

/// Import `PathBuf` for the provider record folder.
/// What:
///     `PathBuf` owns the computed record folder.
/// Why:
///     The record reader borrows the folder for one lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(homedir(), '.local', 'share', 'mvm', 'provider-records');
/// ```
use std::path::PathBuf;

/// What:
///  The script helper's backend words and the guest hostname derived from them.
/// Why:
///  The arm script names the guest hostname and every `mvm` call uses the words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { words: GuestScriptBackendWords; hostname: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckGuestSettlingBackend {
    /// The backend words every script and `mvm` call reads.
    pub words: GuestScriptBackendWords,
    /// The hostname the guest answers on for this run's name.
    pub hostname: String,
}

/// Build the backend words and guest hostname for one run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = executionBackendWordsWithProvider(backend, providerOf(name));
/// const hostname = words.hostnameOf(name);
/// ```
pub fn check_guest_settling_backend(
    backend: &GuestBackend,
    name: &str,
    environment: &CheckGuestSettlingEnvironment,
) -> CheckGuestSettlingBackend {
    // Read a concrete provider only for the virtual provider backend.
    // Why: A concrete backend's hostname never reads a provider record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const provider = backend.kind === 'local-beam-gcloud' ? recordedProviderOf({ name }) : '';
    // ```
    let provider: String = if backend.kind == GuestBackendKind::LocalBeamGcloud {
        let home: PathBuf = match environment.home.as_ref() {
            Some(path) => path.clone(),
            None => PathBuf::new(),
        };
        let folder: PathBuf = provider_records_folder(
            home.as_path(),
            environment.provider_records_dir.as_deref(),
        );
        recorded_provider_of(name, folder.as_path())
    } else {
        String::new()
    };
    // Convert the record into the script helper's backend words.
    // Why: The script and arm helpers read that smaller record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = executionBackendWordsWithProvider(backend, provider);
    // ```
    let words: GuestScriptBackendWords =
        execution_backend_words_with_provider(backend, provider.as_str());
    // Compute the guest hostname from the converted words.
    // Why: The arm script exports the guest's own hostname.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hostname = words.hostnameOf(name);
    // ```
    let hostname: String = words.hostname_of(name);
    return CheckGuestSettlingBackend {
        words,
        hostname,
    };
}
