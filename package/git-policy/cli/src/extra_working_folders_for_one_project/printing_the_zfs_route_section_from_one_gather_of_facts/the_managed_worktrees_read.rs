//! Which worktrees can `doctor` describe on this invocation?
//!
//! The repository's bindings name clones,
//! even if the mount or registration was lost.
//! A direct child's registration can instead describe a worktree Git made on its own.
//! Verify that case in both directions against the same checkout and mount table.
//! All reads run as the calling account and never take a lock or start a helper.

use super::the_names_in_the_clone_record_folder::{
    SlotNames,
    entries,
    names_in,
};
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_registration_proof::registration_of;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    WORKTREES_PARENT_NAMES,
    slot_name_refusal,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_gitdir::{
    ARegistrationsGitdir,
    the_gitdir_a_registration_names,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::the_lexical_path;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_facts_gathering::gather_clone_facts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_facts_live_reads::LiveCloneFactsReads;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_facts_reads::CloneFactsRequest;
use super::the_owed_destruction_notes::{owed_destruction_notes, owed_plan_notes_without_cache};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::CheckOutcome;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::mount_checks::{
    MountCheckFacts,
    check_checkout_mount,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks::CloneFacts;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::open_folder;
use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};

/// The check inputs and the observations that cannot be attributed to a clone.
pub(super) struct WorktreesRead {
    /// Each binding earns a read,
    /// even if a damaged file yields unknowns.
    pub(super) clones: Vec<CloneFacts>,
    /// A missing binding,
    /// a read failure or an ordinary registration.
    pub(super) notes: Vec<String>,
    /// Whether a read this listing needed was refused,
    /// so the clones it holds are not the whole set.
    pub(super) incomplete: bool,
}

/// Do not canonicalize a destination taken from a registration and follow it out of the checkout.
/// Resolve a relative reverse pointer against the registration,
/// the way Git wrote it.
fn target_of(registration: &Path) -> Result<PathBuf, String> {
    if let Err(error) = open_folder(registration) {
        return Err(format!(
            "could not open Git registration {registration:?} ({error})"
        ));
    }
    return match the_gitdir_a_registration_names(registration) {
        ARegistrationsGitdir::Named(named) => Ok(the_lexical_path(&named)),
        ARegistrationsGitdir::NoFile => {
            Err(format!("no gitdir in Git registration {registration:?}"))
        }
        ARegistrationsGitdir::Unreadable {
            why,
        } => Err(format!("Git registration {registration:?} ({why:?})")),
    };
}

/// A registration's directory name need not be the slot name.
/// Ignore complete registrations elsewhere,
/// including siblings of the managed parent.
fn registration_without_a_binding(
    common: &Path,
    parent: &Path,
    registration: &Path,
    mounted: &BTreeSet<&Path>,
    slots: &mut SlotNames,
) {
    let pointer = match target_of(registration) {
        Ok(named) => named,
        Err(why) => {
            slots.unknown(why);
            return;
        }
    };
    let Some(worktree) = pointer.parent() else {
        slots.unknown(format!(
            "Git registration {registration:?} names {pointer:?}"
        ));
        return;
    };
    if worktree.parent() != Some(parent) {
        return;
    }
    let Some(slot) = (match worktree.file_name() {
        Some(name) => name.to_str(),
        None => None,
    }) else {
        slots.unknown(format!(
            "Git registration {registration:?} names {pointer:?}"
        ));
        return;
    };
    if slots.bindings.contains(slot) {
        return;
    }
    if slot_name_refusal(slot).is_some() || pointer != worktree.join(".git") {
        slots.unknown(format!(
            "Git registration {registration:?} names {pointer:?}"
        ));
        return;
    }
    let same_registration: bool = match registration_of(common, worktree) {
        Ok(verified) => verified == registration,
        Err(_) => false,
    };
    if !slots.incomplete
        && !slots.other_records.contains(slot)
        && !mounted.contains(worktree)
        && open_folder(worktree).is_ok()
        && same_registration
    {
        slots.notes.push(format!(
            "ordinary Git worktree `{slot}` at {worktree:?} has a registration and no clone binding or mount"
        ));
        return;
    }
    slots.notes.push(format!(
        "registration without a binding established for `{slot}`: inspect {registration:?} and {worktree:?} before deciding whether they belong to a clone"
    ));
}

/// Keep an incomplete view of the mount table from certifying a worktree as ordinary.
fn inspect_unbound(
    checkout: &Path,
    common: &Path,
    parent: &Path,
    rows: &[MountFacts],
    slots: &mut SlotNames,
) {
    for slot in slots.other_records.difference(&slots.bindings) {
        slots.notes.push(format!(
            "clone records: unknown: an inventory, claim or add record stands for `{slot}` without a binding"
        ));
    }
    let mut mounted: BTreeSet<&Path> = BTreeSet::new();
    for row in rows.iter() {
        let path = row.mount_point.as_path();
        if path.parent() == Some(parent) {
            mounted.insert(path);
        }
    }
    for path in &mounted {
        let bound = match path.file_name() {
            Some(name) => match name.to_str() {
                Some(slot) => slots.bindings.contains(slot),
                None => false,
            },
            None => false,
        };
        if !bound {
            slots.notes.push(format!(
                "clone records: unknown: {path:?} is mounted without a proven binding"
            ));
        }
    }
    let folder = common.join("worktrees");
    let names = match entries(checkout, &folder) {
        Ok(found) if found.is_empty() => return,
        Ok(found) => found,
        Err(why) => {
            slots.unknown(why);
            return;
        }
    };
    for name in names {
        registration_without_a_binding(common, parent, &folder.join(name), &mounted, slots);
    }
}

/// Read the live pool only when the account actually has clone bindings.
pub(super) fn the_worktrees_read(
    mounts: &MountCheckFacts,
    cache: Result<PathBuf, String>,
) -> WorktreesRead {
    let checkout = mounts.checkout_path.as_path();
    let rows = mounts.rows.as_slice();
    // A second row can cover the expected dataset even if the dataset itself is present.
    let mut rows_on_checkout: usize = 0;
    for row in rows.iter() {
        if row.mount_point == checkout {
            rows_on_checkout += 1;
        }
    }
    if !matches!(check_checkout_mount(mounts), CheckOutcome::Pass { .. }) || rows_on_checkout != 1 {
        return WorktreesRead {
            clones: Vec::new(),
            notes: vec![format!(
                "clone records: unknown: the mount table did not prove a single visible checkout dataset at {checkout:?}. Check its mount and encryption key before reading bindings."
            )],
            incomplete: true,
        };
    }
    let common = checkout.join(".git");
    let parent = checkout.join(WORKTREES_PARENT_NAMES.iter().collect::<PathBuf>());
    let mut slots = names_in(checkout, &common);
    inspect_unbound(checkout, &common, &parent, rows, &mut slots);
    let mut clones = Vec::new();
    let cache_error: Option<String> = match cache {
        Ok(folder) => {
            let reads = LiveCloneFactsReads::open();
            for bound in &slots.bindings {
                let slot: String = bound.clone();
                let request = CloneFactsRequest {
                    common_dir: common.clone(),
                    slot_path: parent.join(&slot),
                    slot,
                    cache: folder.clone(),
                    caller_task: std::process::id(),
                    owed_plan_guid: None,
                };
                clones.push(gather_clone_facts(&request, &reads));
            }
            for line in owed_destruction_notes(checkout, &common, &reads) {
                if line.starts_with("clone records: unknown:") {
                    slots.unknown(line);
                } else {
                    slots.notes.push(line);
                }
            }
            None
        }
        Err(why) => Some(why),
    };
    if let Some(why) = cache_error {
        if !slots.bindings.is_empty() {
            slots.unknown(format!(
                "the cache for the clone checks is unknown ({why}), so these bindings could not be checked: {:?}",
                slots.bindings
            ));
        }
        for line in owed_plan_notes_without_cache(checkout, &common) {
            if line.starts_with("clone records: unknown:") {
                slots.unknown(line);
            } else {
                slots.notes.push(line);
            }
        }
    }
    return WorktreesRead {
        clones,
        notes: slots.notes,
        incomplete: slots.incomplete,
    };
}
