//! Host environment and provider-aware guest script words for the ZFS doctor driver.

use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    execution_backend_words_of,
    execution_backend_words_with_provider,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    provider_records_folder,
    recorded_provider_of,
};
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use std::path::PathBuf;

/// The home folder and provider record override a run reads.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckGuestDoctorEnvironment {
    /// The account home used when `MVM_PROVIDER_RECORDS_DIR` is absent.
    pub home: PathBuf,
    /// The provider records override word when the variable is set.
    pub provider_records_override: Option<String>,
}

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
