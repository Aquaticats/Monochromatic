//! What:
//!  The host facts the step 22 driver reads for its virtual provider record:
//!  the provider record folder and the backend hostname including that record.
//! Why:
//!  The TypeScript driver derives a virtual provider guest's hostname
//!  without touching any process-wide state.
//!  The check-home child environment lives in `guest_check_home`;
//!  this module keeps only the separate provider logic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/mvm-guest-backend.ts
//! const backendHostname = backend.hostnameOf(name);
//! ```

/// What:
///  `GuestBackend` and `GuestBackendKind` are the shared backend record and
///  its closed kind enum;
///  `provider_records_folder` and `recorded_provider_of` read the virtual
///  provider store.
///  They stay shared so this module never repeats backend tables.
/// Why:
///  The hostname rule differs only for the virtual provider,
///  whose record names the concrete provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GUEST_BACKENDS, recordedProviderOf } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    provider_records_folder,
    recorded_provider_of,
};

/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths for the
///  provider record folder.
/// Why:
///  The shared provider record reader takes a borrowed folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path.join(recordsDirectory, `${name}.json`)
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The directory holding the virtual provider's machine records.
///  `process_home` and `override_value` are borrowed and the result owns the
///  path because callers keep it while reading one record.
/// Why:
///  The virtual provider's `hostnameOf` reads a record from
///  `MVM_PROVIDER_RECORDS_DIR` or below the account's home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// providerRecordsFolder();
/// ```
pub fn provider_records_directory(
    process_home: &str,
    override_value: Option<&str>,
) -> PathBuf {
    // Delegate to the shared provider record folder builder.
    // Why: One module owns the record folder layout and override trimming.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(homedir(), '.local', 'share', 'mvm', 'provider-records');
    // ```
    return provider_records_folder(Path::new(process_home), override_value);
}

/// What:
///  The hostname one guest answers on,
///  reading the virtual provider's record for the virtual backend.
///  `backend`,
///  `name` and the records folder are borrowed;
///  the answer owns
///  its hostname text.
/// Why:
///  A libvirt machine made by the virtual provider answers the run name,
///  while a cloud machine answers `mvm-<name>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// backend.hostnameOf(name);
/// ```
pub fn backend_hostname_of(
    backend: &GuestBackend,
    name: &str,
    records_directory: &Path,
) -> String {
    // Only the virtual provider reads a record;
    // every concrete backend answers from its own kind.
    // Why: The virtual provider lands on libvirt,
    // Beam or Google Cloud and only the record tells which.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (backend.kind !== 'local-beam-gcloud') return backend.hostnameOf(name);
    // ```
    if backend.kind != GuestBackendKind::LocalBeamGcloud {
        return backend.hostname_of(name);
    }
    // Read the concrete provider word from the machine's record.
    // Why: The record distinguishes a libvirt machine from a cloud instance.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const provider = recordedProviderOf({ name });
    // ```
    let provider: String = recorded_provider_of(name, records_directory);
    // Apply the virtual provider's hostname rule with that record.
    // Why: Libvirt answers the run name while other providers answer `mvm-<name>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return virtualGuestHostnameOf({ name, provider });
    // ```
    return backend.hostname_of_with_provider(name, provider.as_str());
}

/// Sidecar tests for the step 22 provider environment helpers.
#[cfg(test)]
#[path = "measure_guest_zfs_step_22_environment_tests.rs"]
mod tests;
