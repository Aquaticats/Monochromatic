//! What:
//!  The host half of the descriptor attach a ZFS worktree clone's mount goes through:
//!  the no-crossing walk from the pinned checkout,
//!  the folder identities the store records,
//!  the field-by-field compare,
//!  the post-attach check,
//!  the rollback plan of a misplaced attach,
//!  and the administrator's parent-adoption decision.
//! Why:
//!  The design attaches a clone to the folder it opened rather than to a path,
//!  compares the recorded identity of that folder rather than its kind,
//!  and refuses,
//!  naming the field,
//!  when anything moved
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Descriptor mount and unmount";
//!  the build order is `doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 4).
//!  This folder is the part of that step that needs no mount authority:
//!  the real `fsmount` with `nosuid,nodev`,
//!  the `move_mount` onto the held target,
//!  the post-check against a real mount and the rollback of a misplaced attach run in the throwaway guest,
//!  because they need a mount namespace this host's tests do not have.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `attach_the_clones_words.rs`
//! - `attach_the_clones_calls.rs`
//! - `attach_the_clone.rs`:
//!   The product attach itself:
//!   the file-system context of a clone's dataset,
//!   its source,
//!   the create.
//! - `attached_mount_identity.rs`:
//!   The mount of one folder as the route records it:
//!   the kernel's mount ID and its parent's,
//!   the mount.
//! - `clone_folder_identity_acl.rs`:
//!   The two ACLs of a folder,
//!   read through its descriptor in the kernel's own extended-attribute.
//! - `clone_folder_identity.rs`:
//!   The identity of one folder as the ZFS worktree route records it:
//!   its device,
//!   inode,
//!   owning user.
//! - `clone_slot_git_pointer.rs`:
//!   The first observation's read of the slot's `.git` pointer:
//!   a bounded,
//!   regular,
//!   no-follow file.
//! - `clone_slot_folder_contents.rs`:
//!   The one check of what a slot folder holds before an attach:
//!   an empty folder or the expected `.git` pointer,
//!   with the entries listed through the held descriptor.
//! - `clone_slot_walk.rs`:
//!   The walk from the pinned checkout to one clone slot,
//!   holding a descriptor for the checkout,
//!   the.
//! - `parent_adoption_facts.rs`:
//!   The shapes an adoption compares against:
//!   the owner,
//!   mode and ACLs a replacement must hold,
//!   and the.
//! - `slot_identity_store_refusals.rs`:
//!   Why the slot identity store could not be read,
//!   written,
//!   or listed,
//!   and the sentence each cause.
//! - `clone_slot_walk_refusals.rs`:
//!   Why the walk from the pinned checkout to a clone slot stopped,
//!   why a held slot is not the one the.
//! - `attach_post_check.rs`:
//!   The check that runs after an attach:
//!   whether the mount the attach made is the one the canonical.
//! - `misplaced_attach_rollback.rs`:
//!   The plan that takes down a mount which landed beside its slot,
//!   and the report a completed or a.
//! - `parent_adoption_decision.rs`:
//!   The decision an administrator's `adopt-worktree-parent` mode makes:
//!   whether a `.claude/worktrees`.
//! - `slot_identity_store_control.rs`:
//!   Whose the store folder and its records must be,
//!   which permission bits say another account could.
//! - `slot_name.rs`:
//!   What makes a name no plain slot name,
//!   the one rule the store,
//!   the walk and the per-slot claim share.
//! - `clone_slot_walk_names.rs`
//! - `the_checkout_dataset_of_a_held_folder_root_copy_version.rs`:
//!   The installed root copy's version and the sentences naming an old one.
//! - `the_checkout_dataset_of_a_held_folder.rs`:
//!   The permanent ZFS dataset identifier for a parent and slot on one checked mount.
//! - `clone_slot_walk_to_the_parent.rs`
//! - `clone_slot_walk_after_the_attach.rs`
//! - `slot_identity_store_records.rs`:
//!   One record file's grammar:
//!   the header line,
//!   the record kinds,
//!   a record's own encoding,
//!   and the.
//! - `slot_identity_store_reading.rs`:
//!   Reading one record file below a held store folder,
//!   listing the folder's slot names,
//!   and removing.
//! - `slot_identity_store.rs`:
//!   The folder that records one identity for the `.claude/worktrees` parent folder and one for each.
//! - `clone_slot_walk_to_the_slot.rs`
//! - `slot_identity_store_publication_staging_file.rs`
//! - `slot_identity_store_publication_one_winner.rs`
//! - `slot_identity_store_publication.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held = holdCloneSlot({ checkout, slot, store });
//! const outcome = postAttachCheck({ held, attachedMountId: 41, canonicalSlot }, lookAgainAtTheSlot({ checkout, slot }));
//! ```

/// The ACLs of one folder,
/// read as the kernel's own bytes.
mod clone_folder_identity_acl;

/// The folder fields and optional checkout dataset GUID,
/// their compare and their store token.
pub mod clone_folder_identity;

/// The installed root copy's version and the sentences naming an old one.
#[path = "the_checkout_dataset_of_a_held_folder_root_copy_version.rs"]
pub(crate) mod installed_root_copy_version;

/// Read the checkout dataset through a held mount before comparing saved folder identities.
pub(crate) mod the_checkout_dataset_of_a_held_folder;

/// Why the slot identity store could not be read,
/// added to or rewritten.
pub mod slot_identity_store_refusals;

/// Whose the store folder and its records must be,
/// and the permission bits that say another account could write them.
mod slot_identity_store_control;

/// What makes a name no plain slot name,
/// shared by the store,
/// the walk and the per-slot claim.
mod slot_name;

/// One record file's grammar:
/// its header,
/// its kinds and its own encoding.
mod slot_identity_store_records;

/// One record read,
/// the folder's listing,
/// and the staging names a killed writer left.
mod slot_identity_store_reading;

/// The store folder of recorded folder identities,
/// held open by one descriptor.
pub mod slot_identity_store;

/// The hook a control sets to catch any listing of the store folder.
#[cfg(test)]
pub(crate) use slot_identity_store_reading::WHEN_THE_STORE_IS_LISTED;

/// The file a publication fills before its record has a name.
pub mod slot_identity_store_publication_staging_file;

/// The five hooks a control sets on a publication,
/// which only a test build compiles.
#[cfg(test)]
mod slot_identity_store_publication_hooks;

/// The one call that gives a staging file its record's name.
pub mod slot_identity_store_publication_one_winner;

/// The three writes the store takes:
/// a slot's first record,
/// the parent's first record,
/// and the adoption's replacement.
pub mod slot_identity_store_publication;

/// The attach's flags and the mount facts one folder's descriptor reports.
pub mod attached_mount_identity;

/// The words and numbers one attach speaks in.
pub mod attach_the_clones_words;

/// The four kernel calls one attach is made of.
pub mod attach_the_clones_calls;

/// The attach's steps,
/// the mount it made and the descriptor-bound unmount.
pub mod attach_the_clone;

/// Why the walk or an identity compare refused.
pub mod clone_slot_walk_refusals;

/// The shapes one walk to a clone slot takes and hands back.
pub mod clone_slot_walk;

/// The names a walk's sentences use and the refusal each step answers.
pub mod clone_slot_walk_names;

/// The walk that holds the checkout and its worktrees folder.
pub mod clone_slot_walk_to_the_parent;

/// The walk that holds one slot and compares both identities.
pub mod clone_slot_walk_to_the_slot;

/// The reads at the slot after an attach.
pub mod clone_slot_walk_after_the_attach;

/// The slot's Git pointer,
/// read as one bounded regular file and resolved nowhere.
pub mod clone_slot_git_pointer;

/// What a slot folder may hold before an attach:
/// an empty folder or the expected `.git` pointer.
pub mod clone_slot_folder_contents;

/// The check that the attach landed on the slot it holds.
pub mod attach_post_check;

/// The plan that takes a misplaced mount down,
/// and its report.
pub mod misplaced_attach_rollback;

/// The shapes an adoption compares against.
pub mod parent_adoption_facts;

/// The administrator's decision to record a recreated parent folder.
pub mod parent_adoption_decision;

/// Step 4's guest arms:
/// the real mount at a held slot,
/// the enforced flags,
/// item 2's refusals and its rename trial,
/// and the decoy control,
/// all run in the throwaway guest the recipe makes.
#[cfg(all(test, target_os = "linux"))]
#[path = "attach_arm_tests.rs"]
mod attach_arm_tests;

/// The post-attach check.
pub use attach_post_check::{
    AttachOutcome,
    AttachPostCheck,
    MisplacedAttach,
    MisplacedReason,
    post_attach_check,
};
/// The attach's steps and the descriptor-bound unmount.
pub use attach_the_clone::{
    attach_the_clone,
    unmount_through_descriptor,
};
/// The words one attach speaks in,
/// and the mount it made.
pub use attach_the_clones_words::{
    AttachCall,
    AttachRefusal,
    AttachedMount,
    Placement,
};
/// The mount facts and the enforced flags.
pub use attached_mount_identity::{
    ATTACH_MOUNT_FLAGS,
    MountIdentity,
    MountIdentityRefusal,
    mount_facts_of,
    mount_identity_of,
};
/// The identity fields and their compare.
pub use clone_folder_identity::{
    CloneFolderField,
    CloneFolderIdentity,
};
/// The bound one ACL read accepts.
pub use clone_folder_identity_acl::MAXIMUM_ACL_BYTES;
/// What a slot folder may hold before an attach.
pub(crate) use clone_slot_folder_contents::{
    SlotFolderRefusal,
    check_the_slot_folder,
    listed_slot_entries_text,
};
/// The slot's Git pointer and the registration it must name.
pub use clone_slot_git_pointer::{
    GitPointerRefusal,
    read_the_slot_git_pointer,
    the_registration_of,
};
/// The shapes one walk takes and hands back.
pub use clone_slot_walk::{
    FreshSlotLookup,
    HeldCloneSlot,
    HeldWorktreesParent,
    HoldCloneSlotRequest,
    LookAgainAtSlotRequest,
    SlotRecord,
};
/// The reads at the slot after an attach.
pub use clone_slot_walk_after_the_attach::{
    look_again_at_the_slot,
    mount_id_at_the_held_target,
};
/// The names a walk's sentences use.
pub use clone_slot_walk_names::WORKTREES_PARENT_NAMES;
/// Why a walk or an identity compare refused.
pub use clone_slot_walk_refusals::{
    CloneSlotRefusal,
    WalkRefusal,
    WalkRefusalReason,
};
/// The walk that holds the checkout and its worktrees folder.
pub use clone_slot_walk_to_the_parent::hold_the_worktrees_parent;
/// The walk that holds one slot.
pub use clone_slot_walk_to_the_slot::{
    hold_clone_slot,
    hold_clone_slot_under_root_control,
    observe_the_clone_slot,
    observe_the_clone_slot_under_root_control,
};
pub(crate) use installed_root_copy_version::{
    old_root_copy_doctor_sentence,
    old_root_copy_line,
};
/// The rollback plan and its report.
pub use misplaced_attach_rollback::{
    RollbackOutcome,
    RollbackPlan,
    RollbackRefusal,
    plan_rollback,
    plan_rollback_of,
};
/// The adoption decision.
pub use parent_adoption_decision::{
    Adoption,
    AdoptionFacts,
    AdoptionRefusal,
    decide_adoption,
};
/// The shapes an adoption compares against.
pub use parent_adoption_facts::{
    BindingState,
    ParentPolicy,
    SlotState,
};
/// The store folder's path,
/// its open and its lookups and listing.
pub use slot_identity_store::{
    SLOT_IDENTITY_STORE_PATH,
    SlotIdentityStore,
};
/// Whose the store folder and its records must be,
/// and the modes they are made with.
pub use slot_identity_store_control::{
    RECORD_MODE,
    STORE_FOLDER_MODE,
    STORE_OWNER,
    store_control_refusal,
};
/// The store's three writes.
pub use slot_identity_store_publication::{
    publish_parent_identity_under_root_control,
    publish_slot_identity_under_root_control,
    replace_parent_identity_under_root_control,
};
/// The per-file bound,
/// derived from the kernel's own limits.
pub use slot_identity_store_reading::RECORD_MAXIMUM_BYTES;
/// The store's header line,
/// its record type and the key its parent record carries.
pub use slot_identity_store_records::{
    PARENT_KEY,
    PARENT_RECORD_NAME,
    SLOT_NAME_MAXIMUM_BYTES,
    STORE_HEADER,
    StoredIdentity,
    is_known_staging_name,
};
/// Why the store refused.
pub use slot_identity_store_refusals::StoreRefusal;
pub(crate) use slot_name::slot_name_refusal;
