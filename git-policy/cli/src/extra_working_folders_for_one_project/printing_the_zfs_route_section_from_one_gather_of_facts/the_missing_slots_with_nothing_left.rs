//! What:
//!  The recorded slots whose folder is missing and of which no clone,
//!  snapshot,
//!  registration,
//!  mount or clone record is left,
//!  and the pool and store facts that decide which slots those are.
//! Why:
//!  A folder with nothing left cannot be brought back or removed,
//!  so `doctor` counts it as needing nobody while `--every-line` still prints it.
//!  A pool answer that did not come proves no absence,
//!  so the slot stays a finding then.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = missingSlotsFacts(datasets, store, containerDataset, unread);
//! const gone = slotsWithNothingLeft(storeSlots, slots, common, parent, rows, cloneSlots, poolListingKnown);
//! ```

/// The slot names from the clone record folder's own reader.
use super::the_names_in_the_clone_record_folder::SlotNames;
/// One report line for a failed read,
/// which the pool listing's unknown is read from.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::CheckReport;
/// One check's stable name,
/// which the failed pool listing is recognised by.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::Check;
/// The slots whose records account for a missing folder.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::identity_checks::RecordsLeft;
/// One dataset of the route and its role,
/// so the clone datasets are picked out of them.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_roles::{
    DatasetFacts,
    DatasetRole,
};
/// The identity store's listing,
/// whose slot names an absent folder is counted for.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::store_listing::StoreListingFacts;
/// One mount row of the caller's table,
/// so a mount at the slot keeps it a finding.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
/// The ordered set of clone slot names,
/// whose sibling `HashSet` keeps no order.
use std::collections::BTreeSet;
/// A borrowed path,
/// and the owned one a mounted slot path is built as.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The pool and record facts that decide which missing slots have nothing left.
/// Why:
///  The gather reads them once before it calls the worktrees reader,
///  and a control can state each one without reading a pool or a record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MissingSlotsFacts = { poolListingKnown: boolean; storeSlots: string[]; cloneSlots: Set<string> };
/// ```
pub(super) struct MissingSlotsFacts {
    /// Whether the pool's clone container listing answered whole.
    pub(super) pool_listing_known: bool,
    /// The slot names the identity store's listing recorded.
    pub(super) store_slots: Vec<String>,
    /// The slot names of the clone datasets the pool listed.
    pub(super) clone_slots: BTreeSet<String>,
}

/// What:
///  Gather the pool answer,
///  the recorded slot names and the clone slot names from the gathered facts.
/// Why:
///  One place reads the three answers the worktrees reader needs,
///  and a failed pool listing stays a failed answer rather than an empty clone set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingSlotsFacts(datasets, store, containerDataset, unread): MissingSlotsFacts
/// ```
pub(super) fn missing_slots_facts(
    datasets: &[DatasetFacts],
    store: &StoreListingFacts,
    container_dataset: &str,
    unread: &[CheckReport],
) -> MissingSlotsFacts {
    // What:     whether any failed read was the clone container listing.
    // Why:      the two checks that listing feeds are its unknown reports.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let poolListingKnown = true;
    // ```
    let mut pool_listing_known: bool = true;
    for report in unread {
        if matches!(
            report.check,
            Check::CloneProperties | Check::UnresolvedRequests
        ) {
            pool_listing_known = false;
            break;
        }
    }
    // What:     the slot names the store recorded.
    // Why:      only a recorded slot has a folder whose absence doctor could report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const storeSlots = store.slots.map((slot) => slot.name);
    // ```
    let mut store_slots: Vec<String> = Vec::new();
    for slot in &store.slots {
        store_slots.push(slot.name.clone());
    }
    // What:     the slot name each clone dataset sits under the container with.
    // Why:      a clone still in the pool means something of the slot can be restored or removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cloneSlots = new Set(datasets.filter(isClone).map((d) => d.name.slice(prefix.length)));
    // ```
    let container_prefix: String = format!("{container_dataset}/");
    let mut clone_slots: BTreeSet<String> = BTreeSet::new();
    for dataset in datasets {
        if !matches!(dataset.role, DatasetRole::Clone) {
            continue;
        }
        if let Some(slot) = dataset.name.strip_prefix(container_prefix.as_str()) {
            clone_slots.insert(String::from(slot));
        }
    }
    return MissingSlotsFacts {
        pool_listing_known,
        store_slots,
        clone_slots,
    };
}

/// Whether no entry of any kind stands at a path;
/// a path that cannot be read counts as standing.
pub(super) fn nothing_stands(path: &Path) -> bool {
    return matches!(
        std::fs::symlink_metadata(path),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound
    );
}

/// What:
///  The slots whose records account for a folder that is not there.
/// Why:
///  A slot Git still registers,
///  a slot with a binding and a slot a process claims are each still in use,
///  so no record speaks for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const left = recordsThatAccountForAGoneFolder(slots, commonGitDirectory);
/// ```
pub(super) fn the_records_left(
    slots: &SlotNames,
    common: &Path,
) -> RecordsLeft {
    // What:     `default` builds the value with every set empty.
    // Why:      the loop below fills them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = { finishedRemovals: new Set<string>(), cutOffAdds: new Set<string>() };
    // ```
    let mut left: RecordsLeft = RecordsLeft::default();
    // `union` and `extend` gather captured, swept and retired names once in order of precedence.
    let mut names: BTreeSet<&String> = slots.captured.union(&slots.swept_cut_off_adds).collect();
    names.extend(slots.retired.iter());
    for slot in names {
        if slots.bindings.contains(slot)
            || slots.claimed.contains(slot)
            || !nothing_stands(&common.join("worktrees").join(slot))
        {
            continue;
        }
        // A capture outlasts an earlier swept mark or receipt: the name was added again and that add was cut off.
        if slots.captured.contains(slot) {
            left.cut_off_adds.insert(slot.clone());
        } else if slots.swept_cut_off_adds.contains(slot) {
            left.swept_cut_off_adds.insert(slot.clone());
        } else {
            left.finished_removals.insert(slot.clone());
        }
    }
    return left;
}

/// What:
///  The recorded slots whose folder is gone and of which nothing else is left.
/// Why:
///  A missing folder with no clone,
///  snapshot,
///  registration,
///  mount or clone record cannot be restored or removed,
///  so `doctor` counts it as needing nobody.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = slotsWithNothingLeft(storeSlots, slots, common, parent, rows, cloneSlots, poolListingKnown);
/// ```
pub(super) fn slots_with_nothing_left(
    store_slots: &[String],
    slots: &SlotNames,
    common: &Path,
    parent: &Path,
    rows: &[MountFacts],
    clone_slots: &BTreeSet<String>,
    pool_listing_known: bool,
) -> BTreeSet<String> {
    // What:     the slot names proved to have nothing left.
    // Why:      the caller stores them beside the other records that need nobody.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = new Set<string>();
    // ```
    let mut gone: BTreeSet<String> = BTreeSet::new();
    // What:     return early when the pool listing or the clone record listing did not answer.
    // Why:      an answer that did not come is no proof that no clone or record exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!poolListingKnown || slots.incomplete) return gone;
    // ```
    if !pool_listing_known || slots.incomplete {
        return gone;
    }
    // What:     each slot whose store record listed it.
    // Why:      only a recorded slot has a folder whose absence doctor would report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const slot of storeSlots) { ... }
    // ```
    for slot in store_slots {
        // What:     skip a slot a binding, claim, add record or earlier receipt still holds.
        // Why:      one of those gives a person something to act on, and keeps the slot out of this count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (heldByCloneRecords(slots, slot) || cloneSlots.has(slot)) continue;
        // ```
        if slots.bindings.contains(slot)
            || slots.claimed.contains(slot)
            || slots.other_records.contains(slot)
            || slots.captured.contains(slot)
            || slots.retired.contains(slot)
            || slots.swept_cut_off_adds.contains(slot)
            || clone_slots.contains(slot)
        {
            continue;
        }
        // What:     the slot's folder path.
        // Why:      its presence decides whether there is a folder and a mount point at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = parent.join(slot);
        // ```
        let folder: PathBuf = parent.join(slot);
        // What:     skip the slot while its folder or registration stands.
        // Why:      a standing folder is not missing and a standing registration can be repaired or removed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!nothingStands(folder) || !nothingStands(common.join('worktrees').join(slot))) continue;
        // ```
        if !nothing_stands(folder.as_path())
            || !nothing_stands(&common.join("worktrees").join(slot))
        {
            continue;
        }
        // What:     whether a mount row still names this slot's path.
        // Why:      a mount at the slot is something a person can unmount or remove.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (rows.some((row) => row.mountPoint === folder)) continue;
        // ```
        let mut mounted: bool = false;
        for row in rows {
            if row.mount_point == folder {
                mounted = true;
                break;
            }
        }
        if mounted {
            continue;
        }
        // What:     record the slot as proved to have nothing left.
        // Why:      doctor counts it instead of asking a person to act.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // gone.add(slot);
        // ```
        gone.insert(slot.clone());
    }
    return gone;
}

/// What:
///  Add the slots proved to have nothing left to a records-left value.
/// Why:
///  Earlier receipt sets keep precedence over the new count,
///  so one slot is counted once under the words its own record earns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// addNothingLeft(recordsLeft, storeSlots, slots, common, parent, rows, cloneSlots, poolListingKnown);
/// ```
pub(super) fn add_nothing_left(
    records_left: &mut RecordsLeft,
    store_slots: &[String],
    slots: &SlotNames,
    common: &Path,
    parent: &Path,
    rows: &[MountFacts],
    clone_slots: &BTreeSet<String>,
    pool_listing_known: bool,
) {
    // What:     the slots the five proofs hold for.
    // Why:      only those earn the counted line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = slotsWithNothingLeft(...);
    // ```
    let gone: BTreeSet<String> = slots_with_nothing_left(
        store_slots,
        slots,
        common,
        parent,
        rows,
        clone_slots,
        pool_listing_known,
    );
    // What:     add each slot not already accounted for by an earlier receipt.
    // Why:      its own earlier receipt's words must stand instead of this count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const slot of gone) if (!accountedEarlier(recordsLeft, slot)) recordsLeft.nothingLeft.add(slot);
    // ```
    for slot in gone {
        if records_left.finished_removals.contains(&slot)
            || records_left.cut_off_adds.contains(&slot)
            || records_left.swept_cut_off_adds.contains(&slot)
        {
            continue;
        }
        records_left.nothing_left.insert(slot);
    }
}
