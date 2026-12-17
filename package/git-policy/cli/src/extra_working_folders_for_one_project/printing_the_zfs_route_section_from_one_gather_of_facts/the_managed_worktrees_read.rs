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
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_an_existing_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_facts_gathering_holders::holder_scan_words;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_retention_checks::AccountingFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::Reading;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::holder_report::TheHoldersOfOneClone;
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
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_facts_reads::{
    CloneFactsReads,
    CloneFactsRequest,
};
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
    open_folder(registration).map_err(|error| {
        return format!("could not open Git registration {registration:?} ({error})");
    })?;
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
    let Some(slot) = worktree.file_name().and_then(|name| return name.to_str()) else {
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
    if !slots.incomplete
        && !slots.other_records.contains(slot)
        && !mounted.contains(worktree)
        && open_folder(worktree).is_ok()
        && registration_of(common, worktree).is_ok_and(|verified| return verified == registration)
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
            "clone records: unknown: an inventory or claim stands for `{slot}` without a binding"
        ));
    }
    let mounted: BTreeSet<&Path> = rows
        .iter()
        .map(|row| return row.mount_point.as_path())
        .filter(|path| return path.parent() == Some(parent))
        .collect();
    for path in &mounted {
        let bound = path
            .file_name()
            .and_then(|name| return name.to_str())
            .is_some_and(|slot| return slots.bindings.contains(slot));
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

/// What:
///  What one owed plan's line needs from this machine: the clone's size and
///  the namespaces that hold it now.
/// Why:
///  A test answers both without a pool or `/proc`, and the release reads them
///  through the same live answers the clone checks use.
pub(super) trait OwedDestructionReads {
    /// The clone's accounting fields, or the read's unreadable answer.
    fn accounting_of(
        &self,
        dataset: &str,
    ) -> Reading<AccountingFacts>;

    /// The holders one scan names, or why no scan could be made.
    fn holder_scan_of(
        &self,
        dataset: &str,
        clone_guid: DatasetGuid,
        plan: &DestructionPlan,
    ) -> Result<TheHoldersOfOneClone, String>;
}

impl OwedDestructionReads for LiveCloneFactsReads {
    fn accounting_of(
        &self,
        dataset: &str,
    ) -> Reading<AccountingFacts> {
        return CloneFactsReads::accounting(self, dataset);
    }

    fn holder_scan_of(
        &self,
        dataset: &str,
        clone_guid: DatasetGuid,
        plan: &DestructionPlan,
    ) -> Result<TheHoldersOfOneClone, String> {
        return CloneFactsReads::holder_scan(
            self,
            dataset,
            clone_guid,
            Some(&plan.facts.unmount_nonce),
        );
    }
}

/// What:
///  The one diagnosis line for a destruction that is owed.
/// Why:
///  A person reading `doctor` learns the clone's name, its size, who holds it
///  and since when, even after the removal removed the binding and the slot.
pub(super) fn the_owed_destruction_line(
    plan: &DestructionPlan,
    plan_path: &Path,
    accounting: &Reading<AccountingFacts>,
    scan: &Result<TheHoldersOfOneClone, String>,
) -> String {
    let size: String = match accounting {
        Reading::Read(facts) => match facts.used.number() {
            Some(bytes) => format!("{bytes} bytes (`used`)"),
            None => String::from("unreadable"),
        },
        Reading::Missing {
            ..
        }
        | Reading::Unreadable {
            ..
        } => String::from("unreadable"),
    };
    let holders: String = match scan {
        Ok(found) => holder_scan_words(found),
        Err(why) => format!("unknown ({why})"),
    };
    return format!(
        "the destruction of `{clone}` is owed at {path}: its folder and Git entry are gone, its size is {size}, it was owed since {started}, and it waits for: {holders}. A later command or the commit service destroys it once its last mount copy is gone, and nothing of the clone's own snapshots is destroyed before then.",
        clone = plan.facts.clone_dataset,
        path = plan_path.display(),
        started = plan.facts.started,
    );
}

/// What:
///  One diagnosis line for every destruction plan whose head is owed,
///  read from the repository's plan folder rather than from a binding.
/// Why:
///  A removal without force removes the binding at once while the plan stays,
///  so the plan folder is the only place doctor can find what is still owed.
pub(super) fn owed_destruction_notes(
    checkout: &Path,
    common: &Path,
    reads: &dyn OwedDestructionReads,
) -> Vec<String> {
    let folder: PathBuf = plans_folder(common);
    let names = match entries(checkout, folder.as_path()) {
        Ok(found) => found,
        Err(why) => return vec![format!("clone records: unknown: {why}")],
    };
    let mut notes: Vec<String> = Vec::new();
    for name in names {
        let Some(text) = name.to_str() else {
            notes.push(format!(
                "clone records: unknown: non-UTF-8 plan entry {name:?} in {folder:?}"
            ));
            continue;
        };
        let Ok(guid) = DatasetGuid::parse(text) else {
            notes.push(format!(
                "clone records: unknown: unrecognized plan entry {name:?} in {folder:?}"
            ));
            continue;
        };
        let plan: DestructionPlan = match read_an_existing_plan(common, guid) {
            Ok(Some(found)) => found,
            Ok(None) => continue,
            Err(refusal) => {
                notes.push(format!(
                    "clone records: unknown: the destruction plan {} could not be read ({})",
                    folder.join(text).display(),
                    refusal.message(folder.join(text).as_path())
                ));
                continue;
            }
        };
        if plan.head != HeadWord::Owed {
            continue;
        }
        let accounting: Reading<AccountingFacts> =
            reads.accounting_of(plan.facts.clone_dataset.as_str());
        let scan: Result<TheHoldersOfOneClone, String> =
            reads.holder_scan_of(plan.facts.clone_dataset.as_str(), guid, &plan);
        notes.push(the_owed_destruction_line(
            &plan,
            folder.join(text).as_path(),
            &accounting,
            &scan,
        ));
    }
    return notes;
}

/// A reader whose pool answer is the cache refusal, so an owed plan still
/// earns its line and says the size and holders are unknown.
struct NoPoolReads {
    why: String,
}

impl OwedDestructionReads for NoPoolReads {
    fn accounting_of(
        &self,
        _dataset: &str,
    ) -> Reading<AccountingFacts> {
        return Reading::Unreadable {
            why: self.why.clone(),
        };
    }

    fn holder_scan_of(
        &self,
        _dataset: &str,
        _clone_guid: DatasetGuid,
        _plan: &DestructionPlan,
    ) -> Result<TheHoldersOfOneClone, String> {
        return Err(self.why.clone());
    }
}

/// The owed plan notes a repository gets when its cache folder could not be named.
fn owed_plan_notes_without_cache(
    checkout: &Path,
    common: &Path,
) -> Vec<String> {
    let reads = NoPoolReads {
        why: String::from("the cache folder is unknown"),
    };
    return owed_destruction_notes(checkout, common, &reads);
}

/// Read the live pool only when the account actually has clone bindings.
pub(super) fn the_worktrees_read(
    mounts: &MountCheckFacts,
    cache: Result<PathBuf, String>,
) -> WorktreesRead {
    let checkout = mounts.checkout_path.as_path();
    let rows = mounts.rows.as_slice();
    // A second row can cover the expected dataset even if the dataset itself is present.
    if !matches!(check_checkout_mount(mounts), CheckOutcome::Pass { .. })
        || rows
            .iter()
            .filter(|row| return row.mount_point == checkout)
            .count()
            != 1
    {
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
            for slot in &slots.bindings {
                let slot: String = slot.clone();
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

#[cfg(test)]
#[path = "the_managed_worktrees_read_tests.rs"]
mod tests;
