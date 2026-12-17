//! What:
//!  The two local user properties a managed clone carries beside its mount intent:
//!  the slot its worktree name gives,
//!  and whether its destruction is owed.
//! Why:
//!  A new worktree of a slot name whose earlier clone is still owed writes to a suffixed dataset name,
//!  so the root sweep derives the slot from this property
//!  where the dataset name no longer spells it.
//!  The owed property lets the boot sweep leave an owed clone unmounted.
//!  Both are read with the one local-user-property reader the intent uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const slot = theClonesSlot(properties, clone); // 'topic' | undefined
//! const owed = isDestructionOwed(properties, clone); // boolean
//! ```
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::{
    OWED_DESTRUCTION_PROPERTY,
    SLOT_PROPERTY,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::local_user_property::{
    PropertyReading,
    read_local_property,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;

/// What:
///  The slot a clone's local slot property names,
///  or nothing.
/// Why:
///  Only a local value is this clone's slot;
///  an inherited value or a malformed one makes the sweep fall back to the dataset name's own leaf.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const slot = theClonesSlot(properties, clone);
/// ```
pub(crate) fn the_clones_slot(
    properties: Option<&NvList>,
    clone: &str,
) -> Option<String> {
    return match read_local_property(properties, clone, SLOT_PROPERTY) {
        PropertyReading::Local {
            value,
        } if !value.is_empty() => Some(String::from(value)),
        _ => None,
    };
}

/// What:
///  Whether the clone's local property says its destruction is owed.
/// Why:
///  An inherited or malformed value authorizes nothing,
///  so only a local value that starts with the owed prefix counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const owed = isDestructionOwed(properties, clone);
/// ```
pub(crate) fn is_destruction_owed(
    properties: Option<&NvList>,
    clone: &str,
) -> bool {
    return match read_local_property(properties, clone, OWED_DESTRUCTION_PROPERTY) {
        PropertyReading::Local {
            value,
        } => value.starts_with(OWED_VALUE_PREFIX),
        _ => false,
    };
}

/// The value prefix the owed property is written with.
pub(crate) const OWED_VALUE_PREFIX: &str = "v1:";

/// What:
///  The one property list that marks a clone's destruction as owed.
/// Why:
///  One writer builds the key and value the sweep reads,
///  so a typo in one call cannot make a clone look not owed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const props = owed_destruction_property(nonce);
/// ```
pub(crate) fn owed_destruction_property(nonce: &str) -> NvList {
    let mut properties: NvList = NvList::new();
    properties.add_str(
        OWED_DESTRUCTION_PROPERTY,
        format!("{OWED_VALUE_PREFIX}{nonce}"),
    );
    return properties;
}

/// What:
///  The one property list that records the slot a clone's worktree name gives.
/// Why:
///  One writer builds the key and value the sweep reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const props = clone_slot_property(slot);
/// ```
pub(crate) fn clone_slot_property(slot: &str) -> NvList {
    let mut properties: NvList = NvList::new();
    properties.add_str(SLOT_PROPERTY, slot);
    return properties;
}
