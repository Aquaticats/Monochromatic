//! What:
//!  What one fill reads and what a filled clone hands back.
//! Why:
//!  The fill touches the clone,
//!  the registration and the records,
//!  and each of them is named once by the caller that proved it,
//!  so one value carries every input and a reader of any step sees what it may read without opening the fill itself.
//!  `add_fill.rs` runs the steps in order and would go over the file-size limit carrying the two types,
//!  the restore is `add_fill_restore.rs`'s,
//!  the leave-out is `add_fill_leave_outs.rs`'s,
//!  and the check is `add_fill_check.rs`'s.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type FillInput = { source; plan; cloneRoot; slot; capture; pointer; nonce; adminPath; quiet };
//! type Filled = { trash?: PendingTrash };
//! ```

use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::Capture;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use std::ffi::OsString;
use std::path::Path;

/// What:
///  Everything one fill reads.
/// Why:
///  The fill touches the clone,
///  the registration and the records,
///  and each of them is named once by the caller that proved it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FillInput = { source; plan; cloneRoot; slot; capture; pointer; nonce; adminPath; quiet };
/// ```
pub struct FillInput<'a> {
    /// The proven clean source.
    pub source: &'a SnapshotSource,
    /// The add's plan,
    /// which names the destination the stand-ins compare with.
    pub plan: &'a AddPlan,
    /// The slot,
    /// which the trash's record names.
    pub slot: &'a str,
    /// The mounted clone's root,
    /// which is the slot.
    pub clone_root: &'a Path,
    /// The repository's common Git directory.
    pub common_dir: &'a Path,
    /// The capture the proof compares with.
    pub capture: &'a Capture,
    /// The repository's object name length in bytes.
    pub hash_length: usize,
    /// The bytes Git wrote into the slot's `.git`.
    pub pointer: &'a [u8],
    /// This add's nonce,
    /// which the marker and the record home are keyed by.
    pub nonce: &'a crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::RequestNonce,
    /// The wrapper's record home.
    pub home: &'a Path,
    /// The registration's directory,
    /// which receives the private index.
    pub admin_path: &'a Path,
    /// The repository's Git context,
    /// which the restore's own Git runs start through.
    pub context: &'a GitContext,
    /// The real Git this command resolved.
    pub real_git: &'a Path,
    /// The variables every Git child of this command receives.
    pub overlay: &'a [(OsString, OsString)],
    /// Whether the person asked for no lines.
    pub quiet: bool,
    /// The test-only switch that ends a control run at one step.
    pub stops: &'a crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops,
    /// This add's origin snapshot name.
    pub(crate) origin_snapshot: &'a str,
    /// This add's origin snapshot GUID,
    /// when the record names one.
    pub(crate) origin_snapshot_guid: Option<DatasetGuid>,
    /// This add's origin snapshot creation transaction group,
    /// when the record names one.
    pub(crate) origin_snapshot_createtxg: Option<u64>,
    /// The checkout dataset the earlier snapshot must belong to.
    pub(crate) checkout_dataset: &'a str,
    /// The pool device the add already opened behind its gate.
    pub(crate) device: &'a OpenedDevice,
}

/// What:
///  What a filled clone hands back.
/// Why:
///  The trash the leave-out made and the exchange extended is the disposal's work,
///  and the add hands it over after the fill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Filled = { trash?: PendingTrash };
/// ```
#[derive(Debug)]
pub struct Filled {
    /// The trash the add leaves for the service.
    pub trash: Option<PendingTrash>,
}
