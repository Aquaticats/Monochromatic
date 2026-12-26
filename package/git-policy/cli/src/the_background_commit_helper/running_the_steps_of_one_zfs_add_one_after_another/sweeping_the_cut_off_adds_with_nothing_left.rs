//! What:
//!  Removing the records of a cut-off ZFS add that left nothing behind:
//!  no clone in the pool,
//!  no snapshot in the pool,
//!  no Git registration,
//!  no mount at its slot,
//!  and no folder at its slot.
//! Why:
//!  Such a record names an add that can neither be resumed nor rolled back:
//!  every object it would speak of is gone,
//!  so it only makes `doctor` and every `git worktree` command name it for ever.
//!  The records go under the slot's own claim,
//!  so a living add and another service's pass are never touched or blocked by this sweep.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = sweepCutOffAddsWithNothingLeft(commonDir, new LivePoolLook());
//! ```

use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    take_claim,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    capture_name,
    clone_written_name,
    kept_path_name,
    left_out_changes_name,
    marker_name,
    remove_capture,
    restore_changes_name,
    settle_name,
    unanswered_proof_name,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::fill_tree_name;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    read_attempt,
    write_attempt,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_record_names::{
    attempt_name,
    clean_removes_name,
    give_way_name,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::{
    RecordRefusalAtTheFile,
    read_binding,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    CLONE_INVENTORY_SUFFIX,
    ORIGIN_INVENTORY_SUFFIX,
    SWEPT_CUT_OFF_ADD_SUFFIX,
    binding_name,
    claim_prefix,
    home_folder,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The two questions the pool is asked before a record may go:
///  whether one named object is absent,
///  and whether the pool answers at all.
/// Why:
///  A pool that cannot be asked is no proof that a clone or a snapshot is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface PoolLook { objectIsAbsent(name: string): boolean; poolIsReadable(): void; }
/// ```
pub(crate) trait PoolLook {
    /// Whether the named dataset or snapshot is absent from the pool,
    /// or the pool refused the read.
    fn object_is_absent(
        &self,
        name: &str,
    ) -> Result<bool, String>;
    /// Whether the pool could be opened and read.
    fn pool_is_readable(&self) -> Result<(), String>;
}

/// What:
///  The release's answer to [`PoolLook`],
///  through the kernel's ZFS device.
/// Why:
///  The commit service's sweep asks the real pool once,
///  while the controls answer with a stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LivePoolLook implements PoolLook { ... }
/// ```
pub(crate) struct LivePoolLook {
    /// The opened device,
    /// or the refusal that kept it closed.
    device: Result<OpenedDevice, String>,
}

impl LivePoolLook {
    /// Open the kernel's ZFS device once for this sweep.
    pub(crate) fn open() -> LivePoolLook {
        return LivePoolLook {
            device: OpenedDevice::open(),
        };
    }
}

impl PoolLook for LivePoolLook {
    fn object_is_absent(
        &self,
        name: &str,
    ) -> Result<bool, String> {
        let device: &OpenedDevice = match &self.device {
            Ok(device) => device,
            Err(reason) => return Err(reason.clone()),
        };
        return match device.identity_of(name) {
            Ok(_identity) => Ok(false),
            Err(reason)
                if reason.contains("ENOENT") || reason.contains("No such file or directory") =>
            {
                Ok(true)
            }
            Err(reason) => Err(reason),
        };
    }

    fn pool_is_readable(&self) -> Result<(), String> {
        return match &self.device {
            Ok(_device) => Ok(()),
            Err(reason) => Err(reason.clone()),
        };
    }
}

/// The records one add at one slot leaves in the record folder.
fn add_record_names(slot: &str) -> Vec<String> {
    return vec![
        String::from(binding_name(slot)),
        capture_name(slot),
        marker_name(slot),
        settle_name(slot),
        fill_tree_name(slot),
        kept_path_name(slot),
        unanswered_proof_name(slot),
        left_out_changes_name(slot),
        restore_changes_name(slot),
        clone_written_name(slot),
        clean_removes_name(slot),
        attempt_name(slot),
        give_way_name(slot),
        format!("{slot}.capture.pending"),
        format!("{slot}.compare-clone"),
        format!("{slot}{ORIGIN_INVENTORY_SUFFIX}"),
        format!("{slot}{CLONE_INVENTORY_SUFFIX}"),
    ];
}

/// The slot whose add record a file name is,
/// or nothing for another file such as a claim or a retirement receipt.
fn slot_of_add_record(name: &str) -> Option<String> {
    let suffixes: [&str; 15] = [
        ".binding",
        ".capture",
        ".capture.passed",
        ".settle",
        ".fill-tree",
        ".kept-tree",
        ".proof-unanswered",
        ".left-out-changes",
        ".restore-changes",
        ".clone-written",
        ".clean-removes",
        ".capture.pending",
        ".compare-clone",
        ORIGIN_INVENTORY_SUFFIX,
        CLONE_INVENTORY_SUFFIX,
    ];
    for suffix in suffixes {
        if let Some(slot) = name.strip_suffix(suffix)
            && !slot.is_empty()
        {
            return Some(String::from(slot));
        }
    }
    return None;
}

/// Each slot with an add record in the record folder.
fn slots_to_look_at(home: &Path) -> Result<BTreeSet<String>, String> {
    let listing: std::fs::ReadDir = match std::fs::read_dir(home) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        Err(error) => {
            return Err(format!(
                "the record folder {} cannot be listed ({error})",
                home.display()
            ));
        }
    };
    let mut slots: BTreeSet<String> = BTreeSet::new();
    for listed in listing {
        let entry: std::fs::DirEntry = match listed {
            Ok(found) => found,
            Err(error) => {
                return Err(format!(
                    "the record folder {} cannot be listed ({error})",
                    home.display()
                ));
            }
        };
        let Some(name) = entry.file_name().to_str().map(String::from) else {
            continue;
        };
        if let Some(slot) = slot_of_add_record(name.as_str()) {
            slots.insert(slot);
        }
    }
    return Ok(slots);
}

/// Why a slot's record cannot go yet,
/// naming the proof that is missing.
enum Left {
    /// Something the record names still stands.
    Still(String),
    /// A check could not be made.
    Unknown(String),
}

/// Check the five proofs and remove the records when all hold.
/// What proves each of the five:
///  - no clone:
///    the pool answers that the record's clone dataset is absent;
///    a record naming no clone dataset has none to own,
///    and the pool is still asked to answer first;
///  - no snapshot:
///    the pool answers that the record's origin snapshot is absent;
///  - no registration:
///    neither the registration the record names nor one under
///    the common directory's `worktrees` folder stands for the slot;
///  - no mount:
///    opening the slot answers nothing mounted there,
///    which fails as a missing slot before any mount is read;
///  - no folder:
///    `symlink_metadata` answers `NotFound` for the slot.
fn settle_this_slot(
    common_dir: &Path,
    home: &Path,
    slot: &str,
    pool: &dyn PoolLook,
) -> Result<Option<String>, Left> {
    let binding: Option<BindingRecord> = match read_binding(home, slot) {
        Ok(record) => Some(record),
        Err(RecordRefusalAtTheFile::Missing) => None,
        Err(refusal) => {
            return Err(Left::Unknown(format!(
                "the binding record of `{slot}` cannot be read ({})",
                refusal.message(&home.join(binding_name(slot)))
            )));
        }
    };
    if let Some(record) = binding.as_ref()
        && record.phase == Phase::Filled
    {
        return Ok(None);
    }
    let checkout: PathBuf = common_dir.parent().unwrap_or(common_dir).to_path_buf();
    let parent: PathBuf = checkout.join(".claude").join("worktrees");
    let slot_path: PathBuf = match binding.as_ref().and_then(BindingRecord::slot_path) {
        Some(path) => path,
        None => parent.join(slot),
    };
    // Proof five: no folder stands at the slot, so no mount point is there either.
    match std::fs::symlink_metadata(slot_path.as_path()) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Ok(_) => {
            return Err(Left::Still(format!(
                "the slot folder {} still stands",
                slot_path.display()
            )));
        }
        Err(error) => {
            return Err(Left::Unknown(format!(
                "the slot folder {} cannot be examined ({error})",
                slot_path.display()
            )));
        }
    }
    // Proof four: the mount table shows nothing mounted at the slot.
    let clone_name: &str = match binding.as_ref() {
        Some(record) => record.clone_dataset.as_str(),
        None => "",
    };
    match crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at(
        slot_path.as_path(),
        clone_name,
    ) {
        Ok(None) => {}
        Ok(Some(_mount)) => {
            return Err(Left::Still(format!(
                "a mount still stands at {}",
                slot_path.display()
            )));
        }
        Err(error) => return Err(Left::Unknown(error)),
    }
    // Proof three: Git holds no registration for this slot.
    if let Some(record) = binding.as_ref()
        && let Some(registration) = record.registration_path()
        && std::fs::symlink_metadata(registration.as_path()).is_ok()
    {
        return Err(Left::Still(format!(
            "the Git registration {} still stands",
            registration.display()
        )));
    }
    let registered: PathBuf = common_dir.join("worktrees").join(slot);
    if std::fs::symlink_metadata(registered.as_path()).is_ok() {
        return Err(Left::Still(format!(
            "the Git registration {} still stands",
            registered.display()
        )));
    }
    // Proofs one and two: the pool says no clone and no snapshot is left.
    match binding.as_ref() {
        Some(record) => {
            match pool.object_is_absent(record.clone_dataset.as_str()) {
                Ok(true) => {}
                Ok(false) => {
                    return Err(Left::Still(format!(
                        "the clone `{}` still stands in the pool",
                        record.clone_dataset
                    )));
                }
                Err(reason) => return Err(Left::Unknown(reason)),
            }
            match pool.object_is_absent(record.origin_snapshot.as_str()) {
                Ok(true) => {}
                Ok(false) => {
                    return Err(Left::Still(format!(
                        "the origin snapshot `{}` still stands in the pool",
                        record.origin_snapshot
                    )));
                }
                Err(reason) => return Err(Left::Unknown(reason)),
            }
        }
        None => {
            if let Err(reason) = pool.pool_is_readable() {
                return Err(Left::Unknown(reason));
            }
        }
    }
    leave_the_mark_and_remove_the_records(home, slot).map_err(Left::Unknown)?;
    return Ok(Some(format!(
        "removed the cut-off add record of `{slot}`: no clone, no snapshot, no registration, no mount and no folder is left"
    )));
}

/// What:
///  Leave the sweep's mark in place of one slot's records and then remove them,
///  keeping the claim generation files.
/// Why:
///  Doctor must still tell a swept cut-off add from a folder a person deleted by hand,
///  and writing the mark before removing anything keeps that truth if the pass is killed
///  between the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveTheMarkAndRemoveTheRecords(home: string, slot: string): Result<void, string>;
/// ```
fn leave_the_mark_and_remove_the_records(
    home: &Path,
    slot: &str,
) -> Result<(), String> {
    // What: the mark is one private file named for the slot, beside the records it replaces.
    // Why:  it survives the removal without growing the store by more than the records took.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mark = join(home, `${slot}${SWEPT_CUT_OFF_ADD_SUFFIX}`);
    // ```
    let mark: PathBuf = home.join(format!("{slot}{SWEPT_CUT_OFF_ADD_SUFFIX}"));
    // What: `replace_private_file` publishes the mark whole in one rename.
    // Why:  a kill leaves either no mark with the records still standing or the whole mark.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // replacePrivateFile(mark, 'swept\n');
    // ```
    if let Err(error) = replace_private_file(mark.as_path(), b"swept\n") {
        return Err(format!(
            "the mark of the swept cut-off add `{slot}` cannot be written at {} ({error}), so its records stay",
            mark.display()
        ));
    }
    remove_capture(home, slot);
    for name in add_record_names(slot) {
        let path: PathBuf = home.join(name.as_str());
        let _removed: std::io::Result<()> = std::fs::remove_file(path.as_path());
    }
    return Ok(());
}

/// Record why the sweep could not settle one slot,
/// once for the slot,
/// where `doctor` shows it.
fn note_why(
    home: &Path,
    slot: &str,
    nonce: &str,
    why: &str,
) {
    let same: bool = read_attempt(home, slot, None)
        .is_some_and(|attempt| return attempt.state == AttemptState::Stays && attempt.said == why);
    if same {
        return;
    }
    let attempt: Attempt = Attempt {
        state: AttemptState::Stays,
        pid: std::process::id(),
        seen: String::new(),
        said: String::from(why),
        tries: 0,
    };
    let _written: std::io::Result<()> = write_attempt(home, slot, nonce, &attempt);
}

/// What:
///  Sweep one repository's record folder:
///  every cut-off add whose five proofs hold loses its records and yields one line saying so,
///  and every other record yields the reason it stays in its attempt record for `doctor`.
/// Why:
///  The pass needs no pass-wide claim:
///  each slot is claimed on its own,
///  so two services finish their own rounds and a living add is never touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sweepCutOffAddsWithNothingLeft(commonDir: string, pool: PoolLook): string[];
/// ```
pub(crate) fn sweep_cut_off_adds_with_nothing_left(
    common_dir: &Path,
    pool: &dyn PoolLook,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let home: PathBuf = home_folder(common_dir);
    let slots: BTreeSet<String> = match slots_to_look_at(home.as_path()) {
        Ok(slots) => slots,
        Err(reason) => {
            lines.push(reason);
            return lines;
        }
    };
    for slot in slots {
        // Leave a finished worktree and a late-phase unfinished add before anything of theirs is touched.
        // Why: a finished worktree stands and owes nothing, and there are many of them, so neither a claim nor a note
        //      is made for one; a late-phase add has its own settle, which reads the clone's tree.
        if let Ok(record) = read_binding(home.as_path(), slot.as_str())
            && matches!(
                record.phase,
                Phase::Snapshotted
                    | Phase::Cloned
                    | Phase::Mounted
                    | Phase::Settling
                    | Phase::Filled
            )
        {
            continue;
        }
        let prefix: OsString = claim_prefix(slot.as_str());
        let mut claim = match take_claim(home.as_path(), prefix.as_os_str()) {
            Ok(ClaimOutcome::Held(claim)) => claim,
            // Whoever holds the claim is a living command at work on this slot.
            // Why: its attempt record is its own, with the tries it has counted, so no note is written over it.
            Ok(ClaimOutcome::Busy(_owner)) => continue,
            Err(error) => {
                let why: String = format!(
                    "the records of `{slot}` were not looked at: the slot's claim cannot be taken ({error:?})"
                );
                note_why(home.as_path(), slot.as_str(), "", why.as_str());
                continue;
            }
        };
        let nonce: String = read_binding(home.as_path(), slot.as_str())
            .map(|record| return String::from(record.nonce.as_str()))
            .unwrap_or_default();
        let result = settle_this_slot(common_dir, home.as_path(), slot.as_str(), pool);
        let _released: Result<(), _> = claim.release();
        match result {
            Ok(Some(line)) => lines.push(format!("`{slot}`: {line}")),
            // The add finished between the first read and the claim, so the slot is a worktree now.
            Ok(None) => {}
            Err(Left::Still(why)) | Err(Left::Unknown(why)) => {
                note_why(home.as_path(), slot.as_str(), nonce.as_str(), why.as_str());
            }
        }
    }
    return lines;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "sweeping_the_cut_off_adds_with_nothing_left_tests.rs"]
mod tests;
