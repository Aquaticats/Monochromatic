//! What:
//!  Run the fresh add's record check across a removal and a changed parent.
//! Why:
//!  A real repeat add created a clone that the handler could never attach.
//!  Holding the old directory under a second name rules out inode reuse here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordParent(); expect(blockage()).toBeUndefined(); recordSlot(); removeSlot(); expect(blockage()).toBeDefined();
//! ```

use super::why_a_new_folder_cannot_be_recorded;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::clone_slot_walk_to_the_parent::hold_the_worktrees_parent;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::slot_identity_store::SlotIdentityStore;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::slot_identity_store_records::{PARENT_RECORD_NAME, STORE_HEADER, StoredIdentity};
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::clone_folder_identity::CloneFolderIdentity;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::Path;

/// Write the same single-record format the handler reads from a held folder.
fn write(
    folder: &Path,
    name: &str,
    record: StoredIdentity,
) {
    let contents: String = format!("{STORE_HEADER}\n{}\n", record.encode());
    std::fs::write(folder.join(name), contents).expect("write the exact recorded identity");
}

/// The same name after a successful removal needs the fallback before the add claims a new identity.
#[test]
fn a_previous_slots_identity_keeps_a_fresh_add_off_the_clone_route() {
    let root = fixture("add-after-the-old-slot-was-removed");
    let parent = root.join(".claude/worktrees");
    std::fs::create_dir_all(&parent).expect("prepare the checkout");
    let folder = root.join("identities");
    let name = "event-live";
    let reason =
        || why_a_new_folder_cannot_be_recorded(&root, name, SlotIdentityStore::open(&folder));
    assert!(
        reason().is_some(),
        "a missing store cannot serve a new mount"
    );
    std::fs::create_dir(&folder).expect("make the store");
    assert!(reason().is_some(), "no parent is recorded yet");
    let current = hold_the_worktrees_parent(&root).expect("open the parent");
    write(
        &folder,
        PARENT_RECORD_NAME,
        StoredIdentity::Parent(current.identity),
    );
    assert_eq!(reason(), None, "a new slot is the handler's to record");
    let slot = parent.join(name);
    std::fs::create_dir(&slot).expect("the original slot");
    let opened = std::fs::File::open(&slot).expect("open this slot");
    let identity = CloneFolderIdentity::capture(&opened).expect("the old folder identity");
    write(
        &folder,
        name,
        StoredIdentity::Slot {
            name: String::from(name),
            identity,
        },
    );
    std::fs::remove_dir(&slot).expect("remove the old folder as removal does");
    let before = std::fs::read(folder.join(name)).expect("read the slot's bytes");
    let message = reason().expect("a new add must decline this recorded name");
    assert!(
        message.contains(name) && message.contains("new worktree name"),
        "{message}"
    );
    assert_eq!(
        before,
        std::fs::read(folder.join(name)).expect("read the record again")
    );
    assert!(!slot.exists(), "the check creates no replacement folder");
    std::fs::write(folder.join(name), "a damaged record").expect("damage the disposable copy");
    assert!(
        reason().is_some(),
        "an unreadable record is no permission to attach"
    );
    std::fs::rename(&parent, root.join("old-parent")).expect("move the parent away");
    assert!(reason().is_some(), "the parent cannot be walked");
    std::fs::create_dir(&parent).expect("a replacement under the same name");
    let moved = reason().expect("the replacement parent cannot be used");
    assert!(
        moved.contains("inode") && moved.contains("doctor"),
        "{moved}"
    );
}
