//! What:
//!  The reading every live object of a clone must pass before a removal may destroy it:
//!  each snapshot was made after the clone itself,
//!  and no object carries a GUID the origin-side inventory recorded.
//! Why:
//!  A promoted clone's list holds the transferred origin names at or below the origin snapshot's group,
//!  and item 13 saw a bookmark travel with an unchanged tuple,
//!  so the transaction group and the origin-side GUIDs are the two facts that tell a
//!  clone's own history from the history it inherited.
//!  Both proofs a removal makes call this one reading:
//!  the proof of a clone the wrapper proves,
//!  and the proof of a clone two forces go on with,
//!  so neither can disagree with the other about what the clone inherited,
//!  and the group a forced removal compares is the clone's live one rather than a
//!  recorded identity that path could not prove.
//!  This file sits apart from the proof so the two readings have one home and
//!  `lineage_proof.rs` stays within its line bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! proveEveryObjectBelongsToTheClone(inventory, cloneCreatetxg, originInventory);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::{
    EntryKind,
    InventoryEntry,
    InventoryRecord,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::{
    LiveInventory,
    LiveObject,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;

/// What:
///  Whether every live object is the clone's own:
///  each snapshot newer than the clone,
///  and no object carrying a GUID the origin side recorded.
/// Why:
///  The two facts item 13 measured separate a clone's own history from the history it inherited,
///  and a list that fails either is one a removal must not destroy.
///  The clone's own group is the caller's,
///  because the proof of a clone the wrapper proves has compared it with the add's record
///  and the proof of a clone two forces go on with has only the pool's answer.
///
/// # Throws
/// The first object that is not the clone's own,
/// which is the one a person needs to see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// proveEveryObjectBelongsToTheClone(inventory, cloneCreatetxg, originInventory);
/// ```
pub(crate) fn prove_every_object_belongs(
    inventory: &LiveInventory,
    clone_createtxg: u64,
    origin_inventory: &InventoryRecord,
) -> Result<(), RemovalStop> {
    for object in &inventory.objects {
        if object.kind == EntryKind::Snapshot && object.createtxg <= clone_createtxg {
            // What: the inherited snapshot's name, the group it was made in, and the clone's own group go into the refusal.
            // Why: a group at or below the clone's cannot be the clone's own, so a retry cannot change this answer.
            return Err(RemovalStop::TransferredHistory {
                clone: inventory.dataset.clone(),
                snapshot: object.full_name(),
                createtxg: object.createtxg,
                clone_createtxg,
            });
        }
        if let Some(held) = origin_side_hit(object, origin_inventory) {
            // What: the object's kind, its full name and the GUID it carries go into the refusal.
            // Why: a person repairs this by reading which object the add's own inventory holds, so the message names both facts.
            return Err(RemovalStop::OriginSideHit {
                kind: object.kind,
                name: object.full_name(),
                guid: held.guid,
            });
        }
    }
    // What: `Ok(())` is the unit value of a pass, with nothing to hand back.
    // Why: the caller goes on to write its plan from this same list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  The origin-side inventory's entry one live object's GUID matches,
///  whatever its kind.
/// Why:
///  Item 13 saw the bookmark move with an unchanged tuple,
///  so a comparison that read only snapshots would miss the very object it measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hit = originInventory.entries.find(e => e.guid === object.guid);
/// ```
fn origin_side_hit(
    object: &LiveObject,
    origin_inventory: &InventoryRecord,
) -> Option<InventoryEntry> {
    for entry in &origin_inventory.entries {
        if entry.guid == object.guid {
            return Some(entry.clone());
        }
    }
    return None;
}
