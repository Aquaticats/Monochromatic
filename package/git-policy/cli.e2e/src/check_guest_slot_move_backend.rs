//! What:
//!  The slot-state driver's backend resolution and the host facts its run reads.
//! Why:
//!  The TypeScript driver resolves `--backend` then `MVM_BACKEND`,
//!  reads the virtual provider's record for its hostname,
//!  and reads the home,
//!  provider record folder and checkout package root from the run.
//!  Passing those as one typed record keeps the reusable module free of process state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const backend = guestBackend();
//! const records = providerRecordsFolder();
//! const words = executionBackendWordsWithProvider(backend, recordedProviderOf(name, records));
//! ```

use crate::check_guest_slot_move_error::CheckGuestSlotMoveError;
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
use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The host facts one slot-state driver invocation reads from its environment and checkout.
/// Why:
///  Backend resolution,
///  provider record reading and the wrapper snapshot copy need these inputs
///  without reading process state inside the reusable module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = { home: string; backendEnvWord?: string; providerRecordsOverride?: string; packageRoot: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckGuestSlotMoveEnvironment {
    /// The account home the virtual provider's default record folder sits under.
    pub home: PathBuf,
    /// The `MVM_BACKEND` value,
    /// absent when unset.
    pub backend_env_word: Option<String>,
    /// The `MVM_PROVIDER_RECORDS_DIR` value,
    /// absent when unset.
    pub provider_records_override: Option<String>,
    /// The `package` folder of the checkout the snapshot copies from.
    pub package_root: PathBuf,
}

impl CheckGuestSlotMoveEnvironment {
    /// What:
    ///  The folder holding the virtual provider records for this run.
    /// Why:
    ///  A `local-beam-gcloud` guest's hostname comes from its record under this folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// providerRecordsFolder();
    /// ```
    pub fn records_directory(&self) -> PathBuf {
        return provider_records_folder(
            self.home.as_path(),
            self.provider_records_override.as_deref(),
        );
    }
}

/// What:
///  Resolve one run's backend from its `--backend` word and `MVM_BACKEND`.
/// Why:
///  The shared resolver produces the exact captured refusal sentences,
///  and this converts its typed error into the driver's error record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolveGuestBackend({ raw, env: { MVM_BACKEND: envWord } });
/// ```
pub fn resolve_backend(
    raw: Option<&str>,
    env_word: Option<&str>,
) -> Result<GuestBackend, CheckGuestSlotMoveError> {
    let backend: GuestBackend = match resolve_guest_backend(raw, env_word) {
        Ok(backend) => backend,
        Err(error) => {
            return Err(CheckGuestSlotMoveError::plain(error.message().to_owned()));
        }
    };
    return Ok(backend);
}

/// What:
///  The backend's command words with the virtual provider's hostname rule applied.
/// Why:
///  A `local-beam-gcloud` guest hosted on libvirt answers its own name,
///  while the same backend on Beam or Google Cloud answers `mvm-<name>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// executionBackendWordsWithProvider(backend, recordedProviderOf(name, records));
/// ```
pub fn backend_words_for(
    backend: &GuestBackend,
    name: &str,
    records_directory: &Path,
) -> GuestScriptBackendWords {
    if backend.kind == GuestBackendKind::LocalBeamGcloud {
        let provider: String = recorded_provider_of(name, records_directory);
        return execution_backend_words_with_provider(backend, provider.as_str());
    }
    return execution_backend_words_of(backend);
}

/// What:
///  The `package` folder of the checkout above this crate.
/// Why:
///  The TypeScript driver's `copyWrapperSnapshot` resolves the same folder from its own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', '..', '..');
/// ```
pub fn checkout_package_root() -> PathBuf {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    return match manifest.ancestors().nth(2) {
        Some(found) => found.to_path_buf(),
        None => PathBuf::new(),
    };
}
