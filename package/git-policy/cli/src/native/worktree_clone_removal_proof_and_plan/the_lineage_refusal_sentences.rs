//! What:
//!  The sentences of the eight refusals a removal makes before its first delete,
//!  which name the dataset,
//!  the snapshot or the dependency the proof compared and found wrong.
//! Why:
//!  The design requires a refusal to name the mismatched object,
//!  to keep the registration and the record,
//!  and to report that an administrator has to recover the lineage
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Removal and recovery",
//!  step 2).
//!  They sit here rather than in the walk over every stop,
//!  which keeps that file to the stops whose words are a clause or two.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = lineageRefusalSentence(stop); // undefined for a stop the proof did not make
//! ```

/// Import the kind of object one refusal names,
///  which decides the word its sentence uses.
use crate::worktree_clone_binding_record::binding_inventory::EntryKind;
/// Import every way a removal stops.
use crate::worktree_clone_removal_proof_and_plan::removal_stop::RemovalStop;

/// What:
///  The sentence one lineage refusal prints,
///  and nothing for a stop the proof did not make.
/// Why:
///  The file that walks every stop asks this before its own arms,
///  so the two files divide the stops without a second list,
///  and a stop added here is a stop that file no longer has to know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = lineageRefusalSentence(stop) ?? theOtherFile(stop);
/// ```
pub(super) fn lineage_refusal_sentence(stop: &RemovalStop) -> Option<String> {
    return match stop {

            RemovalStop::DoesNotAnswer {
                object,
                reason,
            } => format!(
                "the pool does not answer for `{object}` ({reason}), so the removal cannot prove its lineage and stops before its first delete. Nothing was destroyed, and the registration stands. Ways forward: run the removal again once the pool answers for that name."
            ),
            RemovalStop::IdentityDiffers {
                object,
                field,
                recorded,
                live,
            } => format!(
                "`{object}` answers with {field} `{live}` and the add recorded `{recorded}`, so this object is not the one the add made and the removal stops before its first delete. Nothing was destroyed, and the registration stands. Ways forward: an administrator has to recover the lineage; the wrapper never changes a recorded identity to match the pool."
            ),
            RemovalStop::OriginIsNotTheRecordedOne {
                clone,
                recorded,
                live,
            } => format!(
                "the clone `{clone}` answers with origin `{}`, and the add recorded `{recorded}`, so the clone inherited another history than the one this removal proved and stops before its first delete. Nothing was destroyed, and the registration stands. Ways forward: an administrator has to recover the lineage; the wrapper never updates the recorded lineage to match an external change.",
                live.as_deref().unwrap_or("none")
            ),
            RemovalStop::TransferredHistory {
                clone,
                snapshot,
                createtxg,
                clone_createtxg,
            } => format!(
                "the live snapshot `{snapshot}` of `{clone}` was created in transaction group {createtxg}, which is not above the clone's own {clone_createtxg}, so it is history this clone inherited rather than made. Destroying it would delete a snapshot the main checkout still depends on, which item 11 measured as a loss no promotion restores. Nothing was destroyed, and the registration stands. Ways forward: an administrator has to recover the lineage; the removal refuses a promoted or otherwise mismatched clone before its first delete."
            ),
            RemovalStop::OriginSideHit {
                kind,
                name,
                guid,
            } => format!(
                "the live {} `{name}` carries GUID `{}`, which the origin-side inventory the add recorded also holds, so it belongs to the history this clone inherited. Nothing was destroyed, and the registration stands. Ways forward: an administrator has to recover the lineage; a removal destroys only a clone's own snapshots.",
                match kind {
                    EntryKind::Snapshot => "snapshot",
                    EntryKind::Bookmark => "bookmark",
                },
                guid.file_name()
            ),
            RemovalStop::OriginInventoryUnreadable {
                slot,
                reason,
            } => format!(
                "the origin-side inventory the add recorded for the slot `{slot}` could not be read ({reason}), so nothing proves which history this clone inherited. Nothing was destroyed, and the registration stands. Ways forward: read the inventory beside the binding record and run the removal again; the removal never rebuilds or updates one."
            ),
            RemovalStop::OriginInventoryOfAnotherDataset {
                inventory_dataset,
                recorded_dataset,
            } => format!(
                "the origin-side inventory names the dataset `{inventory_dataset}` and the binding records `{recorded_dataset}` as the origin dataset, so the two records disagree about what this clone was cloned from. Nothing was destroyed, and the registration stands. Ways forward: an administrator has to recover the lineage; the removal changes neither record."
            ),
            RemovalStop::InventoryUnreadable {
                clone,
                reason,
            } => format!(
                "the snapshots and bookmarks of `{clone}` could not be listed completely ({reason}), and a list this route could not read is a refusal rather than a short history. Nothing was destroyed, and the registration stands. Ways forward: run the removal again once the pool answers."
            ),
        _ => None,
    };
}
