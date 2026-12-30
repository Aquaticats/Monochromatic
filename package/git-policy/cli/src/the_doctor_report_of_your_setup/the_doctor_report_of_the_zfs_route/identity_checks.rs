//! What:
//!  The recorded parent and slot identities against the live folders,
//!  naming the failing field or path component.
//! Why:
//!  The route attaches a clone to the folder whose identity the store recorded,
//!  compares it field by field and refuses on any difference,
//!  and `doctor` reports the same comparison without attaching anything
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Descriptor mount and unmount";
//!  plan step 18,
//!  "the recorded parent and slot identities with the failing field or component").
//!  A changed identity is never permission to refresh the record,
//!  so a finding names the field and the administrator's adoption command,
//!  and a walk that could not read a folder is unknown rather than a difference.
//!  The refusals are the route's own,
//!  so a control hands in the one it built and no folder is walked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = checkSlotIdentity({ slot: 'one', refusal }); // pass | finding('mode') | unknown
//! ```

use super::check_outcome::{
    CheckOutcome,
    finding,
    pass,
    unknown,
};
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::clone_folder_identity::field_names;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    CloneFolderField,
    CloneFolderIdentity,
    CloneSlotRefusal,
    WalkRefusal,
    WalkRefusalReason,
    WORKTREES_PARENT_NAMES,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_clone_check::verify;
use super::zfs_checks_reading::Reading;
// What:     `BTreeSet` is a set that keeps its members in order; its sibling `HashSet` keeps none.
// Why:      the slot names a record accounts for are printed and compared, so two runs must list them alike.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: new Set<string>(), sorted when listed.
// ```
use super::mount_checks::MountCheckFacts;
use super::store_listing::{
    RecordFacts,
    StoreListingFacts,
};
use super::zfs_checks_dataset_roles::{
    DatasetFacts,
    DatasetRole,
};
use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What the store's `.parent` record answered.
/// Why:
///  A store with no parent record,
///  a record this account could not read and a record that parsed are three states,
///  and only the last can be compared with a live folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedIdentity = { kind: 'read'; identity } | { kind: 'absent'; why } | { kind: 'unreadable'; why };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RecordedIdentity {
    /// The record parsed and carries the parent's identity.
    Read(Box<CloneFolderIdentity>),
    /// No parent record is filed.
    Absent {
        /// What the read answered.
        why: String,
    },
    /// The record could not be read.
    Unreadable {
        /// What the read answered.
        why: String,
    },
}

/// What:
///  What the walk to the live `.claude/worktrees` folder answered.
/// Why:
///  A folder that is not there,
///  one a link stands in the way of and one this account could not open are different answers,
///  and the walk's own refusal already names the component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiveIdentity = { kind: 'held'; identity } | { kind: 'refused'; refusal: WalkRefusal };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LiveIdentity {
    /// The walk held the folder and read its identity.
    Held(Box<CloneFolderIdentity>),
    /// The walk refused,
    /// naming the component and why.
    Refused(WalkRefusal),
}

/// What:
///  The parent folder's recorded identity and the live folder's.
/// Why:
///  Both sides travel together,
///  so no check compares one store's record with another checkout's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParentIdentityFacts = { recorded: RecordedIdentity; live: LiveIdentity };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParentIdentityFacts {
    /// What the store's `.parent` record answered.
    pub recorded: RecordedIdentity,
    /// What the walk answered.
    pub live: LiveIdentity,
}

/// One slot's recorded identity against its live folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SlotIdentityFacts = { slot: string; refusal?: CloneSlotRefusal };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SlotIdentityFacts {
    /// The slot's name.
    pub slot: String,
    /// What the walk answered,
    /// or nothing when it held the slot and every field agreed.
    pub refusal: Option<CloneSlotRefusal>,
}

/// What:
///  Whether a walk's refusal proves a missing or wrong component,
///  or only that this caller could not read it.
/// Why:
///  A missing folder,
///  a planted link and a name no slot may hold are findings a person fixes,
///  while a permission refusal or an unread `/proc` entry proves nothing about the folder and must stay unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unproved = (reason) => ['unreadable', 'unreadable-fields', 'unverified-checkout-mount', 'checkout'].includes(reason);
/// ```
pub fn walk_refusal_is_unproved(reason: WalkRefusalReason) -> bool {
    return matches!(
        reason,
        WalkRefusalReason::Unreadable
            | WalkRefusalReason::UnreadableFields
            | WalkRefusalReason::UnreadableEntries
            | WalkRefusalReason::UnverifiedCheckoutMount
            | WalkRefusalReason::Checkout
    );
}

/// What:
///  Whether the recorded `.claude/worktrees` identity is the live folder's.
/// Why:
///  A difference names the fields and the administrator's adoption command,
///  because the record is never refreshed by this route,
///  and a store with no parent record sends a person to the same administrator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = checkParentIdentity(facts); // pass | finding(field) | unknown
/// ```
pub fn check_parent_identity(facts: &ParentIdentityFacts) -> CheckOutcome {
    let recorded: &CloneFolderIdentity = match &facts.recorded {
        RecordedIdentity::Read(identity) => identity,
        RecordedIdentity::Absent {
            why,
        } => {
            return finding(
                "parent-record",
                format!(
                    "the store files no `{PARENT_RECORD}`, so no live folder can be compared ({why}); an administrator records the intended replacement by running the words `monochromatic-git-policy-cli zfs-root adopt-worktree-parent`, after the root-owned file's path, as root with the replacement's device and inode; plan step 19's setup installs that root-owned file and links it for ZED, and no release installs it yet, so nothing on this machine starts those words today, and nothing is attached meanwhile",
                    PARENT_RECORD = crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::PARENT_RECORD_NAME
                ),
            );
        }
        RecordedIdentity::Unreadable {
            why,
        } => {
            return unknown(format!(
                "`{PARENT_RECORD}` could not be read ({why}), so the parent's identity is unproved",
                PARENT_RECORD = crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::PARENT_RECORD_NAME
            ));
        }
    };
    let found: &CloneFolderIdentity = match &facts.live {
        LiveIdentity::Held(identity) => identity,
        LiveIdentity::Refused(refusal) => {
            if walk_refusal_is_unproved(refusal.reason) {
                return unknown(format!(
                    "{} could not be read ({}), so the parent's live identity is unproved",
                    refusal.component,
                    refusal.message()
                ));
            }
            return finding(refusal.component.clone(), refusal.message());
        }
    };
    let fields: Vec<CloneFolderField> = recorded.differences_after_mount(found);
    if fields.is_empty() {
        return pass(String::from(
            "the live `.claude/worktrees` folder is the one the store recorded",
        ));
    }
    return finding(
        field_names(&fields),
        format!(
            "the live `.claude/worktrees` folder is not the recorded one: the {} differs. Recorded: {}. Found: {}. Ways forward: restore the recorded folder, or let an administrator run `monochromatic-git-policy-cli zfs-root adopt-worktree-parent` as root with the replacement's device and inode",
            field_names(&fields),
            recorded.describe(),
            found.describe()
        ),
    );
}

/// What:
///  Whether one slot's live folder is the folder its record holds.
/// Why:
///  The walk's refusal already names the field or the component,
///  so a report line repeats it rather than inventing a second vocabulary,
///  and a refusal that proves nothing about the folder stays unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = checkSlotIdentity({ slot, refusal }); // pass | finding(field) | unknown
/// ```
pub fn check_slot_identity(facts: &SlotIdentityFacts) -> CheckOutcome {
    let slot: &str = facts.slot.as_str();
    let Some(refusal) = &facts.refusal else {
        return pass(format!("slot `{slot}` is the folder its record holds"));
    };
    return match refusal {
        CloneSlotRefusal::SlotIdentity {
            fields,
            ..
        } => finding(field_names(fields), refusal.message()),
        CloneSlotRefusal::ParentIdentity {
            fields,
            ..
        } => finding(field_names(fields), refusal.message()),
        CloneSlotRefusal::TargetAnotherObject {
            ..
        } => finding("slot", refusal.message()),
        CloneSlotRefusal::Walk(walk) => {
            if walk_refusal_is_unproved(walk.reason) {
                unknown(format!(
                    "slot `{slot}` could not be read: {}",
                    walk.message()
                ))
            } else {
                finding(walk.component.clone(), walk.message())
            }
        }
        CloneSlotRefusal::Store(_) => unknown(format!(
            "slot `{slot}`'s record could not be read: {}",
            refusal.message()
        )),
    };
}

/// What:
///  The first words of the line for a recorded folder that is missing after its removal finished.
/// Why:
///  The line that says it and the short report that only counts it compare these same words.
pub(crate) const GONE_AFTER_A_FINISHED_REMOVAL: &str =
    "The recorded folder is missing after a removal that finished";

/// The first words of the line for a recorded folder that is missing after an add that was cut off.
pub(crate) const GONE_AFTER_A_CUT_OFF_ADD: &str =
    "The recorded folder is missing after an add that was cut off";

/// What:
///  The words that say a cut-off add left nothing and its records were swept.
/// Why:
///  Doctor tells a person why the recorded folder is gone without asserting
///  that work a person deleted was lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SWEPT_CUT_OFF_ADD_SAYS = 'The cut-off add left no clone, no snapshot, no registration, no mount and no folder';
/// ```
pub(crate) const SWEPT_CUT_OFF_ADD_SAYS: &str =
    "The cut-off add left no clone, no snapshot, no registration, no mount and no folder";

/// The words of the line for a slot whose own mounted clone covers its recorded folder.
pub(crate) const HIDDEN_BY_ITS_OWN_MOUNTED_CLONE: &str =
    "It hides the underlying folder, so its recorded identity cannot be checked while mounted.";

/// What:
///  The words of the line for a recorded folder that is missing while no clone,
///  snapshot,
///  registration,
///  mount or clone record of it is left.
/// Why:
///  Nothing of that folder can be brought back or removed,
///  so `doctor` counts it as needing nobody while `--every-line` still prints it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GONE_WITH_NOTHING_LEFT = 'The recorded folder is missing, and no clone, no snapshot, no registration and no mount is left';
/// ```
pub(crate) const GONE_WITH_NOTHING_LEFT: &str = "The recorded folder is missing, and no clone, no snapshot, no registration and no mount is left";

/// What:
///  The slot names whose records in the clone record folder say what became of a missing folder.
/// Why:
///  A folder that vanished without either record is the only one that can mean lost work,
///  so it alone needs a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordsLeft = { finishedRemovals: Set<string>; cutOffAdds: Set<string> };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct RecordsLeft {
    /// Slots whose removal finished and left its receipt,
    /// `<slot>.retired`.
    pub(crate) finished_removals: BTreeSet<String>,
    /// Slots whose add was cut off and left its `<slot>.capture`,
    /// with no clone bound.
    pub(crate) cut_off_adds: BTreeSet<String>,
    /// Slots whose cut-off add was proved to have left nothing and whose records the sweep replaced with `<slot>.swept`.
    pub(crate) swept_cut_off_adds: BTreeSet<String>,
    /// Slots whose folder is missing and of which no clone,
    /// snapshot,
    /// registration,
    /// mount or clone record is left.
    pub(crate) nothing_left: BTreeSet<String>,
}

/// What:
///  Explain why a saved slot is missing or hidden by its own mounted clone.
/// Why:
///  A completed removal can keep its root record while deleting the underlying folder.
///  A live mount hides the identity of that folder.
///  A parent boundary,
///  extra mount or unproved clone keeps the walk's original finding.
///  Only a missing folder with a matching store record uses the advice for this report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const advice = recordedSlotExplanation(slot, store, mounts, datasets, report);
/// ```
pub(super) fn recorded_slot_explanation(
    slot: &SlotIdentityFacts,
    store: &StoreListingFacts,
    mounts: &MountCheckFacts,
    datasets: &[DatasetFacts],
    give_missing_slot_advice: &mut bool,
    records_left: &RecordsLeft,
) -> Option<CheckOutcome> {
    let Some(CloneSlotRefusal::Walk(walk)) = &slot.refusal else {
        return None;
    };
    if !matches!(
        walk.reason,
        WalkRefusalReason::BoundaryCrossed | WalkRefusalReason::Missing
    ) {
        return None;
    }
    let parent: PathBuf = WORKTREES_PARENT_NAMES.iter().collect();
    let relative = parent.join(&slot.slot);
    if relative.as_os_str() != walk.component.as_str() {
        return None;
    }
    let mut found_stored = None;
    for entry in &store.slots {
        if entry.name == slot.slot {
            found_stored = Some(entry);
            break;
        }
    }
    let stored = found_stored?;
    if !matches!(&stored.facts, RecordFacts::Read { recorded } if recorded == &slot.slot) {
        return None;
    }
    if walk.reason == WalkRefusalReason::Missing {
        // What:     `contains` asks the set whether it holds this slot's name.
        // Why:      a record that accounts for the folder makes the line say so, and leaves the full
        //           instructions to the first folder nothing accounts for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (recordsLeft.cutOffAdds.has(slot.slot)) return finding(walk.component, ...);
        // ```
        if records_left.cut_off_adds.contains(&slot.slot) {
            return Some(finding(
                walk.component.clone(),
                format!(
                    "{GONE_AFTER_A_CUT_OFF_ADD} (`{}.capture` stands and no clone is bound). Keep the record. Nothing needs doing.",
                    slot.slot
                ),
            ));
        }
        if records_left.swept_cut_off_adds.contains(&slot.slot) {
            return Some(pass(format!(
                "{SWEPT_CUT_OFF_ADD_SAYS}, so its records were swept (`{}.swept` stands). Keep the record. Nothing needs doing.",
                slot.slot
            )));
        }
        if records_left.finished_removals.contains(&slot.slot) {
            return Some(finding(
                walk.component.clone(),
                format!(
                    "{GONE_AFTER_A_FINISHED_REMOVAL} (`{}.retired` stands). Keep the record. Nothing needs doing.",
                    slot.slot
                ),
            ));
        }
        // What:     a folder with no clone, snapshot, registration, mount or clone record left.
        // Why:      nothing of it can be restored or removed, so the short report counts it as needing nobody.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (recordsLeft.nothingLeft.has(slot.slot)) return finding(walk.component, `${GONE_WITH_NOTHING_LEFT}. Keep the record. Nothing needs doing.`);
        // ```
        if records_left.nothing_left.contains(&slot.slot) {
            return Some(finding(
                walk.component.clone(),
                format!("{GONE_WITH_NOTHING_LEFT}. Keep the record. Nothing needs doing."),
            ));
        }
        // The field already names this path. Give the full instructions on the first such finding.
        if !std::mem::take(give_missing_slot_advice) {
            return Some(finding(
                walk.component.clone(),
                "The recorded folder is missing. Keep the record. See the first missing recorded folder above.",
            ));
        }
        return Some(finding(
            walk.component.clone(),
            format!(
                "The recorded folder `{}` is missing, and neither a finished removal nor a cut-off add is on record for it. If you or a program deleted the folder by hand, work that was not committed there is gone, and its commits stay on its branch. Keep the record. A new folder cannot take its identity. For a new ZFS clone choose a new worktree name. If the old name is free, reusing it takes the reflink or ordinary Git route. If a clone should still be here, have the administrator check its records and the checkout before attempting recovery.",
                walk.component
            ),
        ));
    }
    let target = mounts.checkout_path.join(relative);
    let mut found_row = None;
    let mut matching_rows: usize = 0;
    for candidate in &mounts.rows {
        if candidate.mount_point == target {
            matching_rows += 1;
            if found_row.is_none() {
                found_row = Some(candidate);
            }
        }
    }
    if matching_rows != 1 {
        return None;
    }
    let row = found_row?;
    if row.filesystem_type != "zfs" || row.root != Path::new("/") {
        return None;
    }
    let mut found_container = None;
    for data in datasets {
        if matches!(data.role, DatasetRole::Container) {
            found_container = Some(data);
            break;
        }
    }
    let container = found_container?;
    let mut found_dataset = None;
    for data in datasets {
        if matches!(data.role, DatasetRole::Clone) && data.name == row.source {
            found_dataset = Some(data);
            break;
        }
    }
    let dataset = found_dataset?;
    let Reading::Read(object) = &dataset.reading else {
        return None;
    };
    if object.name != row.source {
        return None;
    }
    let verified = verify(object, &container.name, &mounts.checkout_dataset).ok()?;
    if verified.slot != slot.slot {
        return None;
    }
    let reason = format!(
        "the ZFS clone `{}` is mounted at slot `{}`. {HIDDEN_BY_ITS_OWN_MOUNTED_CLONE} If a check is needed, run doctor again when the clone is unmounted.",
        row.source, slot.slot
    );
    return Some(unknown(reason));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "identity_checks_tests.rs"]
mod tests;
