//! What:
//!  The production preparation and worktree snapshot hooks of one rented
//!  machine call.
//! Why:
//!  `remote_machine_main` owns the call order and delegates preparation and
//!  snapshot push to this trait.
//!  This module binds those two steps to the actual preparation script and
//!  worktree snapshot helpers over the injected program runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await prepareTheMachine({ chosen, backend, callToken });
//! await pushTheWorktreeSnapshot({ chosen, root });
//! ```

use crate::guest_execution_guest_cli_hooks::execution_backend_words_of;
use crate::guest_options_backend::GuestBackend;
use crate::guest_options_error::GuestDriverError;
use crate::guest_options_guest_facts::GuestFacts;
use crate::guest_script_backend_words::GuestScriptBackendWords;
use crate::guest_script_chosen_run::GuestChosen;
use crate::guest_script_refusal::GuestScriptRefusalKind;
use crate::guest_script_shared_folder::PreparedGuests;
use crate::remote_machine_error::{
    RemoteMachineFailure,
    RentedMachineError,
};
use crate::remote_machine_hooks_snapshot_hosts::RunnerSnapshotHosts;
use crate::remote_machine_main::RemoteMachineHooks;
use crate::remote_machine_program_runner::RemoteMachineProgramRunner;
use crate::remote_machine_steps::prepare_the_machine;
use crate::remote_prepare_prepare_script::prepare_script_of;
use crate::remote_prepare_release_types::{
    DownloadedRelease,
    RentedMachinePins,
};
use crate::remote_prepare_snapshot_host::SnapshotPushError;
use crate::remote_prepare_worktree_snapshot::push_the_worktree_snapshot_with;
use std::path::Path;

/// The production hooks bound into the rented machine binary.
#[derive(Default)]
pub struct ProductionRemoteMachineHooks {
    prepared_guests: PreparedGuests,
    lock_path: Option<String>,
}

impl ProductionRemoteMachineHooks {
    /// Build the production hooks with the repository lockfile.
    pub fn new() -> Self {
        return Self::default();
    }

    /// Build hooks whose preparation reads one fixture lockfile when the call
    /// names no lock path.
    pub fn with_lock_path(lock_path: Option<String>) -> Self {
        return Self {
            prepared_guests: PreparedGuests::new(),
            lock_path,
        };
    }
}

fn downloaded_release_of(
    artifact: &crate::remote_machine_pins::RentedMachinePinArtifact
) -> DownloadedRelease {
    return DownloadedRelease {
        release: artifact.release.clone(),
        tarball_url: artifact.tarball_url.clone(),
        tarball_sha256: artifact.tarball_sha256.clone(),
    };
}

fn prepare_pins_of(pins: &crate::remote_machine_pins::RentedMachinePins) -> RentedMachinePins {
    return RentedMachinePins {
        rust: pins.rust.clone(),
        nextest: pins.nextest.clone(),
        pnpm: downloaded_release_of(&pins.pnpm),
        node: downloaded_release_of(&pins.node),
        lint: downloaded_release_of(&pins.lint),
        pants: downloaded_release_of(&pins.pants),
    };
}

fn validate_worktree_entries(root: &str) -> Result<(), RemoteMachineFailure> {
    let repo_package: std::path::PathBuf =
        crate::container_image_base_image_constants::repository_root().join("package");
    let root_path: &Path = Path::new(root);
    let mut entries =
        crate::fuzz_options_snapshot::wrapper_snapshot_entries(repo_package.as_path(), root_path);
    entries.extend(
        crate::remote_prepare_snapshot_entries::repository_root_entries(root_path)
            .map_err(|error| return RemoteMachineFailure::Plain(error.to_string()))?,
    );
    entries.extend(
        crate::remote_prepare_snapshot_entries::sidecar_entries_of(root_path)
            .map_err(|error| return RemoteMachineFailure::Plain(error.to_string()))?,
    );
    let names =
        crate::remote_prepare_snapshot_entries::snapshot_entry_names(root_path, entries.as_slice());
    return match names {
        Ok(_names) => Ok(()),
        Err(error) => Err(RemoteMachineFailure::Refusal(RentedMachineError::new(
            error.message().to_owned(),
        ))),
    };
}

fn snapshot_push_failure(failure: SnapshotPushError) -> RemoteMachineFailure {
    return match failure {
        SnapshotPushError::NativeGate {
            error,
        } => RemoteMachineFailure::Plain(error.message().to_owned()),
        SnapshotPushError::RentedMachine {
            error,
        } => RemoteMachineFailure::Refusal(RentedMachineError::new(error.message().to_owned())),
        SnapshotPushError::GuestScript {
            refusal,
        } => match refusal.kind() {
            GuestScriptRefusalKind::GuestDriverError => RemoteMachineFailure::GuestDriver(
                GuestDriverError::new(refusal.message().to_owned()),
            ),
            GuestScriptRefusalKind::PlainError => {
                RemoteMachineFailure::Plain(refusal.message().to_owned())
            }
        },
        SnapshotPushError::Io {
            message,
        } => RemoteMachineFailure::Plain(message),
    };
}

impl RemoteMachineHooks for ProductionRemoteMachineHooks {
    fn prepare<R: RemoteMachineProgramRunner>(
        &mut self,
        runner: &mut R,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        call_token: &str,
        lock_path: Option<&str>,
        write: &mut dyn FnMut(&str),
    ) -> Result<(), RemoteMachineFailure> {
        let effective_lock_path: Option<&str> = match lock_path {
            Some(given) => Some(given),
            None => self.lock_path.as_deref(),
        };
        return prepare_the_machine(
            runner,
            chosen,
            backend,
            Some(call_token),
            effective_lock_path,
            |pins| {
                let converted: RentedMachinePins = prepare_pins_of(pins);
                return prepare_script_of(&converted);
            },
            write,
        );
    }

    fn push_worktree_snapshot<R: RemoteMachineProgramRunner>(
        &mut self,
        runner: &mut R,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        root: &str,
    ) -> Result<(), RemoteMachineFailure> {
        validate_worktree_entries(root)?;
        let chosen_view: GuestChosen = GuestChosen {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        let backend_words: GuestScriptBackendWords = execution_backend_words_of(backend);
        let mut hosts = RunnerSnapshotHosts::new(runner, &mut self.prepared_guests);
        return push_the_worktree_snapshot_with(
            &chosen_view,
            Path::new(root),
            &backend_words,
            &mut hosts,
        )
        .map_err(snapshot_push_failure);
    }
}
