//! What:
//!  The resolved backend and the smaller backend-words record one adoption run passes to the shared guest helpers.
//! Why:
//!  A virtual-provider guest's hostname comes from its provider record,
//!  while the shared backend-words conversion keeps the recorded provider separate from the immutable backend record.

/// Import the backend-words resolver that takes the provider as a separate word.
///
/// What:
///     `execution_backend_words_with_provider` builds the script words of a backend
///     and keeps the virtual provider its record names beside the immutable backend record;
///     its sibling `execution_backend_words_of` would treat a virtual provider like a concrete one.
/// Why:
///     the adoption run passes a virtual provider's hostname to the shared guest helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { executionBackendWordsWithProvider } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::execution_backend_words_with_provider;
/// Import the backend record and the helpers that find a virtual provider's record.
///
/// What:
///     `GuestBackend` is the resolved backend record and `GuestBackendKind` names its kind,
///     `provider_records_folder` resolves the folder virtual provider records live in,
///     and `recorded_provider_of` reads one guest's recorded provider from it;
///     their sibling a plain backend name would lose the recorded provider.
/// Why:
///     the target record keeps the backend for the recipe helpers and reads its provider record here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   GuestBackend, GuestBackendKind, providerRecordsFolder, recordedProviderOf,
/// } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    provider_records_folder,
    recorded_provider_of,
};
/// Import the smaller backend-words record the guest script helpers consume.
///
/// What:
///     `GuestScriptBackendWords` holds the `mvm` argument words,
///     the guest shared folder and the hostname rule of the chosen backend;
///     its sibling the full `GuestBackend` carries record fields the scripts never read.
/// Why:
///     the target pairs these words with the backend so both are passed as one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptBackendWords } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// Import the owned filesystem path type used for the home and record folders.
///
/// What:
///     `PathBuf` is an owned growable filesystem path whose borrowed sibling is `Path`;
///     its sibling `String` would keep the platform separator in the path text.
/// Why:
///     the folder paths are built from the process environment and handed to the record reader
///     as owned values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// One backend record together with the backend words resolved for it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdoptionGuestTarget {
    /// The full backend record the recipe and snapshot helpers read.
    pub backend: GuestBackend,
    /// The backend words the guest script helpers read.
    pub words: GuestScriptBackendWords,
}

/// Build,
/// resolve and classify the adoption guest target.
///
/// What:
///     this `impl` block gives `AdoptionGuestTarget` two ways to pair a backend with its words:
///     `from_backend` with a provider named by the caller and `for_process` reading the provider record;
///     its sibling a free function would make the pairing an optional step a caller could skip.
/// Why:
///     every adoption run needs the backend record and its script words resolved together.
impl AdoptionGuestTarget {
    /// Pair one backend with the concrete provider its virtual record names.
    pub fn from_backend(
        backend: GuestBackend,
        recorded_provider: &str,
    ) -> AdoptionGuestTarget {
        let words: GuestScriptBackendWords =
            execution_backend_words_with_provider(&backend, recorded_provider);
        return AdoptionGuestTarget {
            backend,
            words,
        };
    }

    /// Resolve one backend for the process environment and guest name.
    pub fn for_process(
        backend: GuestBackend,
        guest_name: &str,
    ) -> AdoptionGuestTarget {
        let provider: String = if reads_provider_record(&backend) {
            recorded_provider_for_process(guest_name)
        } else {
            String::new()
        };
        return Self::from_backend(backend, provider.as_str());
    }
}

/// The provider a virtual-provider record names for this run's guest name.
pub fn recorded_provider_for_process(name: &str) -> String {
    let home: PathBuf = match std::env::var_os("HOME") {
        Some(value) => PathBuf::from(value),
        None => PathBuf::from("/"),
    };
    let override_value: Option<String> = std::env::var("MVM_PROVIDER_RECORDS_DIR").ok();
    let folder: PathBuf = provider_records_folder(home.as_path(), override_value.as_deref());
    return recorded_provider_of(name, folder.as_path());
}

/// Whether one backend's hostname reads a virtual provider record.
pub fn reads_provider_record(backend: &GuestBackend) -> bool {
    return backend.kind == GuestBackendKind::AsksEachPlaceInTurn;
}
