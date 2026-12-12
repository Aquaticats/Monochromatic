//! What:
//!  The walk from the pinned checkout down to its `.claude/worktrees` folder,
//!  holding a descriptor for the checkout and for that folder through the
//!  no-crossing chain,
//!  and the administrator's own walk of that folder,
//!  which reads its identity and compares nothing.
//! Why:
//!  Opening one plain component at a time keeps every step on the object the
//!  walk looked at,
//!  so the folder a later call acts on is the folder this walk proved,
//!  and the adoption's walk must read rather than compare,
//!  because a walk that compared the parent against the store would refuse the
//!  very replacement it is asked to judge
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Descriptor mount and unmount",
//!  "The administrator's adoption").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { root, parent, canonical } = walkToTheParent(checkout);
//! const adopted = holdTheWorktreesParent(checkout);   // the identity the walk read
//! ```

use super::clone_folder_identity::CloneFolderIdentity;
use super::the_checkout_dataset_of_a_held_folder::capture_parent;
use super::clone_slot_walk::HeldWorktreesParent;
use super::clone_slot_walk_names::{
    WORKTREES_PARENT_NAMES,
    canonical_checkout,
    canonical_or_given,
    checkout_root_refusal,
    worktrees_parent_names,
};
use super::clone_slot_walk_refusals::{
    CloneSlotRefusal,
    WalkRefusal,
    WalkRefusalReason,
    chain_walk_refusal,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_walk_chain::open_chain_beneath;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The tag every line about one slot walk is tagged with.
/// Why:
///  The subject is one,
/// so every file it was split into carries the same word,
///  and a person's search of the log keeps finding all of it.
pub(crate) const TAG: &str = "cloneSlotWalk";

/// The checkout's root handle and the chain down to `.claude/worktrees`.
pub(super) fn walk_to_the_parent(
    checkout: &Path
) -> Result<(std::fs::File, std::fs::File, PathBuf), CloneSlotRefusal> {
    let canonical: PathBuf = canonical_checkout(checkout)?;
    let root: std::fs::File = open_root(canonical.as_path())
        .map_err(|error| return checkout_root_refusal(canonical.as_path(), error))?;
    let names: Vec<OsString> = worktrees_parent_names();
    let mut chain: Vec<std::fs::File> =
        open_chain_beneath(&root, names.as_slice()).map_err(|refusal| {
            return CloneSlotRefusal::Walk(chain_walk_refusal(WORKTREES_PARENT_NAMES, &refusal));
        })?;
    let parent: std::fs::File = match chain.pop() {
        Some(held) => held,
        None => {
            return Err(CloneSlotRefusal::Walk(WalkRefusal {
                component: String::from("the worktrees folder"),
                reason: WalkRefusalReason::Missing,
                detail: String::new(),
            }));
        }
    };
    return Ok((root, parent, canonical));
}

/// What:
///  The `.claude/worktrees` folder,
///  held by descriptor through the no-crossing walk,
///  with the identity the walk read for it and its canonical path.
/// Why:
///   The administrator's adoption walks the parent folder and compares it with the recorded identity
///  and with a fresh lookup of the same folder,
///  and it does so while that folder is the one that changed:
///  a walk that compared the parent against the store would refuse the very replacement it is asked to judge,
///  so this walk reads the identity and compares nothing
///  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
///  "Descriptor mount and unmount",
///  "The administrator's adoption").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parent = holdTheWorktreesParent(checkout); // the held folder and the identity the walk read
/// ```
///
/// # Errors
/// The walk's refusal at the checkout or at any canonical component.
pub fn hold_the_worktrees_parent(checkout: &Path) -> Result<HeldWorktreesParent, WalkRefusal> {
    let (checkout_handle, parent, canonical): (std::fs::File, std::fs::File, PathBuf) =
        walk_to_the_parent(checkout).map_err(|refusal| {
            return match refusal {
                CloneSlotRefusal::Walk(walk) => walk,
                other => WalkRefusal {
                    component: canonical_or_given(checkout),
                    reason: WalkRefusalReason::Checkout,
                    detail: other.message(),
                },
            };
        })?;
    let identity: CloneFolderIdentity = capture_parent(&checkout_handle, &parent, &canonical)
        .map_err(|error| {
            return WalkRefusal {
                component: WORKTREES_PARENT_NAMES.join("/"),
                reason: WalkRefusalReason::UnreadableFields,
                detail: error.to_string(),
            };
        })?;
    let canonical_folder: PathBuf = canonical
        .join(WORKTREES_PARENT_NAMES[0])
        .join(WORKTREES_PARENT_NAMES[1]);
    debug(
        TAG,
        "held the worktrees folder by descriptor and read its identity",
    );
    return Ok(HeldWorktreesParent {
        folder: parent,
        identity,
        canonical: canonical_folder,
    });
}
