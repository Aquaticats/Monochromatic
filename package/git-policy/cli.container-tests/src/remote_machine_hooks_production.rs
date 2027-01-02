//! What:
//!  The production preparation and worktree snapshot hooks of one rented machine call.
//! Why:
//!  `remote_machine_main` owns the call order and delegates preparation and snapshot push to this trait.
//!  This module binds those two steps to the actual preparation script and
//!  worktree snapshot helpers over the injected program runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await prepareTheMachine({ chosen, backend, callToken });
//! await pushTheWorktreeSnapshot({ chosen, root });
//! ```

/// Import one row of a snapshot table.
/// What:
///  `CrateSnapshotEntries` is a crate folder with the entry names copied from it.
/// Why:
///  A test replaying a recorded run hands a list of these in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CrateSnapshotEntries } from './fuzz-options-snapshot';
/// ```
use crate::fuzz_options_snapshot::CrateSnapshotEntries;
/// Import the builder of pairs for a table.
/// What:
///  `snapshot_entries_of` turns rows into source and destination pairs.
/// Why:
///  A handed table goes through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { snapshotEntriesOf } from './fuzz-options-snapshot';
/// ```
use crate::fuzz_options_snapshot::snapshot_entries_of;
/// Import the backend-words builder that turns a guest backend into the words the snapshot push takes.
use crate::guest_execution_guest_cli_hooks::execution_backend_words_of;
/// Import the guest backend record whose kind and words the hooks read.
use git_policy_rented_try::guest_options_backend::GuestBackend;
/// Import the guest driver refusal type that a guest script refusal maps onto.
use crate::guest_options_error::GuestDriverError;
/// Import the guest facts record naming the guest and log folder the call works for.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the guest script backend words record the snapshot push takes.
use git_policy_rented_try::guest_script_backend_words::GuestScriptBackendWords;
/// Import the chosen guest record the snapshot push takes as guest and log folder.
use crate::guest_script_chosen_run::GuestChosen;
/// Import the refusal kind that decides whether a guest script refusal is a guest driver error or a plain error.
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusalKind;
/// Import the shared-folder preparation state the hooks keep across pushes.
use crate::guest_script_shared_folder::PreparedGuests;
/// Import the failure type this hooks trait answers with and the rented machine refusal it wraps.
use crate::remote_machine_error::{
    RemoteMachineFailure,
    RentedMachineError,
};
/// Import the host-command seam that runs the snapshot push's commands through the injected runner.
use crate::remote_machine_hooks_snapshot_hosts::RunnerSnapshotHosts;
/// Import the hooks trait these production hooks implement,
/// which the machine call invokes.
use crate::remote_machine_main::RemoteMachineHooks;
/// Import the injectable program runner trait the machine preparation and snapshot push run through.
use git_policy_rented_try::remote_machine_program_runner::RemoteMachineProgramRunner;
/// Import the shared machine preparation that runs the prepare script and records its steps.
use crate::remote_machine_steps::prepare_the_machine;
/// Import the prepare script builder that turns the pins into the shell script the guest runs.
use git_policy_rented_try::remote_prepare_prepare_script::prepare_script_of;
/// Import the downloaded release and rented machine pins records the prepare script takes.
use git_policy_rented_try::remote_prepare_release_types::{
    DownloadedRelease,
    RentedMachinePins,
};
/// Import what a handed table is pushed with.
/// What:
///  `rented_snapshot_entries_after` adds the root files and the sidecar to wrapper entries.
/// Why:
///  A handed table needs the same additions as the manifests' crates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rentedSnapshotEntriesAfter } from './remote-prepare-snapshot-entries';
/// ```
use crate::remote_prepare_snapshot_entries::rented_snapshot_entries_after;
/// Import the snapshot push error type this module maps onto the rented machine failure.
use crate::remote_prepare_snapshot_host::SnapshotPushError;
/// Import what a handed table is pushed with.
/// What:
///  `push_the_snapshot_entries_with` lists,
///  packs and pushes exactly the entries it is handed.
/// Why:
///  The handed table's entries are pushed with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushTheSnapshotEntries } from './remote-prepare-worktree-snapshot';
/// ```
use crate::remote_prepare_worktree_snapshot::push_the_snapshot_entries_with;
/// Import the snapshot push step that runs over the host-command seam.
use crate::remote_prepare_worktree_snapshot::push_the_worktree_snapshot_with;
/// Import the borrowed path type the snapshot root is handed to the push as.
use std::path::Path;

/// The production hooks bound into the rented machine binary.
#[derive(Default)]
pub struct ProductionRemoteMachineHooks {
    /// The guest names this process already prepared a shared folder for,
    /// so each folder is made once.
    prepared_guests: PreparedGuests,
    /// The fixture lockfile path the hooks read when a call names no lock path;
    /// absent means the repository's own lockfile.
    lock_path: Option<String>,
    /// The wrapper's crates and entries a replayed record holds;
    /// absent means they are read from the manifests of the worktree pushed.
    handed_table: Option<&'static [CrateSnapshotEntries]>,
}

/// Builds the production hooks with the repository's lockfile or with one fixture lockfile path.
impl ProductionRemoteMachineHooks {
    /// Build the production hooks with the repository lockfile.
    pub fn new() -> Self {
        return Self::default();
    }

    /// Build hooks whose preparation reads one fixture lockfile when the call names no lock path.
    pub fn with_lock_path(lock_path: Option<String>) -> Self {
        return Self {
            prepared_guests: PreparedGuests::new(),
            lock_path,
            handed_table: None,
        };
    }

    /// Push the snapshot of a table handed in,
    /// for a test that replays a recorded run.
    pub fn handing_in(
        mut self,
        table: &'static [CrateSnapshotEntries],
    ) -> Self {
        self.handed_table = Some(table);
        return self;
    }
}

/// What:
///  `fn downloaded_release_of` copies one pinned artifact's release name,
///  tarball URL and SHA-256 into the downloaded-release record the prepare script takes.
/// Why:
///  the rented-machine pins split one artifact record into the smaller release record without changing its fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function downloadedReleaseOf(artifact: RentedMachinePinArtifact): DownloadedRelease { ... }
/// ```
fn downloaded_release_of(
    artifact: &crate::remote_machine_pins::RentedMachinePinArtifact
) -> DownloadedRelease {
    return DownloadedRelease {
        release: artifact.release.clone(),
        tarball_url: artifact.tarball_url.clone(),
        tarball_sha256: artifact.tarball_sha256.clone(),
    };
}

/// What:
///  `fn prepare_pins_of` converts the rented machine pins into the prepare script's pin record,
///  copying the tool versions and turning the four downloadable tools into downloaded-release records.
/// Why:
///  the prepare script takes the pins in that shape and the two pin types carry the same field names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function preparePinsOf(pins: RentedMachinePins): RentedMachinePins { ... }
/// ```
fn prepare_pins_of(pins: &crate::remote_machine_pins::RentedMachinePins) -> RentedMachinePins {
    return RentedMachinePins {
        rust: pins.rust.clone(),
        nextest: pins.nextest.clone(),
        pnpm: downloaded_release_of(&pins.pnpm),
        node: downloaded_release_of(&pins.node),
        lint: downloaded_release_of(&pins.lint),
        pants: downloaded_release_of(&pins.pants),
        pwsh: downloaded_release_of(&pins.pwsh),
    };
}

/// What:
///  `fn validate_worktree_entries` collects the wrapper snapshot entries,
///  the repository root entries and the sidecar entries for one worktree root and checks that their snapshot names are valid.
/// Why:
///  the snapshot push refuses a tree whose entries would collide or name an invalid path before any machine command starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateWorktreeEntries(root: string): void { snapshotEntryNames(root, entries); }
/// ```
fn validate_worktree_entries(
    root: &str,
    handed_table: Option<&[CrateSnapshotEntries]>,
) -> Result<(), RemoteMachineFailure> {
    let repo_package: std::path::PathBuf =
        crate::container_image_base_image_constants::repository_root().join("package");
    let root_path: &Path = Path::new(root);
    let mut entries = match handed_table {
        Some(table) => snapshot_entries_of(table, repo_package.as_path(), root_path),
        None => crate::fuzz_options_snapshot::wrapper_snapshot_entries(
            repo_package.as_path(),
            root_path,
        ),
    };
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

/// What:
///  `fn snapshot_push_failure` maps a snapshot push error's variant onto the rented machine failure carrying the same class name and sentence.
/// Why:
///  the hooks answer one failure type whether the push failed in the wrapper,
///  the machine driver,
///  a guest script or the host filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotPushFailure(failure: SnapshotPushError): RemoteMachineFailure { ... }
/// ```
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

/// Runs the machine preparation and the worktree snapshot push through the production pins,
/// snapshot lists and lockfile.
impl RemoteMachineHooks for ProductionRemoteMachineHooks {
    /// What:
    ///  `fn prepare` prepares the rented machine by running the prepare script built from the production pins,
    ///  preferring the call's lock path over the hooks' own.
    /// Why:
    ///  the shared preparation runs the same steps for production while tests only swap the lockfile.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await hooks.prepare(runner, chosen, backend, callToken, lockPath ?? this.lockPath, write);
    /// ```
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

    /// What:
    ///  `fn push_worktree_snapshot` validates the worktree entries and pushes the snapshot into the guest through the production backend words and the runner snapshot hosts.
    /// Why:
    ///  the hooks' snapshot push is the real one,
    ///  and the validation refuses a bad tree before the machine is touched.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await hooks.pushWorktreeSnapshot(runner, chosen, backend, root);
    /// ```
    fn push_worktree_snapshot<R: RemoteMachineProgramRunner>(
        &mut self,
        runner: &mut R,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        root: &str,
    ) -> Result<(), RemoteMachineFailure> {
        validate_worktree_entries(root, self.handed_table)?;
        let chosen_view: GuestChosen = GuestChosen {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        let backend_words: GuestScriptBackendWords = execution_backend_words_of(backend);
        let mut hosts = RunnerSnapshotHosts::new(runner, &mut self.prepared_guests);
        let root_path: &Path = Path::new(root);
        let Some(table) = self.handed_table else {
            return push_the_worktree_snapshot_with(
                &chosen_view,
                root_path,
                &backend_words,
                &mut hosts,
            )
            .map_err(snapshot_push_failure);
        };
        let wrapper_entries =
            snapshot_entries_of(table, root_path.join("package").as_path(), root_path);
        let entries = rented_snapshot_entries_after(root_path, wrapper_entries)
            .map_err(|error| return RemoteMachineFailure::Plain(error.to_string()))?;
        return push_the_snapshot_entries_with(
            &chosen_view,
            root_path,
            &backend_words,
            &mut hosts,
            entries.as_slice(),
        )
        .map_err(snapshot_push_failure);
    }
}
