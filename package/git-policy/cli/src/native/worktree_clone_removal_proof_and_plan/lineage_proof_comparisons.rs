//! What:
//!  The comparisons one lineage proof makes:
//!  every live object against the clone's own creation group and the
//!  origin-side inventory,
//!  and one pool reply as the pair a removal compares.
//! Why:
//!  They are the rules the two proofs share,
//!  and they belong beside the proofs rather than inside one of them:
//!  a proof that passes every identity against the add's record and a forced
//!  proof that reads them live both judge the same inventory by them.
//!  They move no decision and write nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! proveEveryObjectBelongsToTheClone(inventory, recorded, originInventory);
//! ```

use crate::worktree_clone_binding_record::binding_inventory::{
    EntryKind,
    InventoryRecord,
};
use crate::worktree_clone_removal_proof_and_plan::removal_identities::RecordedBinding;
use crate::worktree_clone_removal_proof_and_plan::removal_inventory::{
    LiveInventory,
    LiveObject,
};
use crate::worktree_clone_removal_proof_and_plan::removal_stop::RemovalStop;

/// What:
///  Whether every live object is the clone's own:
///  each snapshot newer than the clone,
///  and no object carrying a GUID the origin side recorded.
/// Why:
///  A promoted clone's snapshot list holds the transferred origin names at or below the origin
///  snapshot's group,
///  and item 13 saw a bookmark travel with an unchanged tuple,
///  so the transaction group and the origin-side GUIDs are the two facts that tell inherited history
///  from a clone's own.
///
/// # Throws
/// The first object that is not the clone's own,
/// which is the one a person needs to see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// proveEveryObjectBelongsToTheClone(inventory, recorded, originInventory);
/// ```
pub(super) fn prove_every_object_belongs(
    inventory: &LiveInventory,
    recorded: &RecordedBinding,
    origin_inventory: &InventoryRecord,
) -> Result<(), RemovalStop> {
    for object in &inventory.objects {
        if object.kind == EntryKind::Snapshot && object.createtxg <= recorded.clone_createtxg {
            return Err(RemovalStop::TransferredHistory {
                clone: recorded.clone_dataset.clone(),
                snapshot: object.full_name(),
                createtxg: object.createtxg,
                clone_createtxg: recorded.clone_createtxg,
            });
        }
        if let Some(held) = origin_side_hit(object, origin_inventory) {
            return Err(RemovalStop::OriginSideHit {
                kind: object.kind,
                name: object.full_name(),
                guid: held.guid,
            });
        }
    }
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
pub(super) fn origin_side_hit(
    object: &LiveObject,
    origin_inventory: &InventoryRecord,
) -> Option<crate::worktree_clone_binding_record::binding_inventory::InventoryEntry> {
    for entry in &origin_inventory.entries {
        if entry.guid == object.guid {
            return Some(entry.clone());
        }
    }
    return None;
}
