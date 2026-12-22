//! What:
//!  The resolved backend and the smaller backend-words record one adoption run
//!  passes to the shared guest helpers.
//! Why:
//!  A virtual-provider guest's hostname comes from its provider record,
//!  while the shared backend-words conversion keeps the recorded provider
//!  separate from the immutable backend record.

use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::execution_backend_words_with_provider;
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    provider_records_folder,
    recorded_provider_of,
};
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use std::path::PathBuf;

/// One backend record together with the backend words resolved for it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdoptionGuestTarget {
    /// The full backend record the recipe and snapshot helpers read.
    pub backend: GuestBackend,
    /// The backend words the guest script helpers read.
    pub words: GuestScriptBackendWords,
}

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
    return backend.kind == GuestBackendKind::LocalBeamGcloud;
}
