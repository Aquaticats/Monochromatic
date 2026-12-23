//! Controls for removing a recovery slot folder after a served unmount:
//!  a folder holding only the pointer this program wrote goes by its held identity,
//!  while another folder identity,
//!  another pointer or a person's extra entry keeps it.

use super::{
    recovery_slot_folder_identity,
    remove_the_recovery_slot,
    the_recovery_pointer,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// The recovery slot folder one test builds under its worktrees parent.
fn recovery_slot(
    root: &Path,
) -> (PathBuf, PathBuf, String) {
    let parent: PathBuf = root.join("worktrees");
    let slot: PathBuf = parent.join("cli-git-recovery-one");
    std::fs::create_dir_all(parent.as_path()).expect("worktrees parent");
    std::fs::create_dir_all(slot.as_path()).expect("recovery slot");
    let pointer: String = the_recovery_pointer(Path::new("/checkout"), "cli-git-recovery-one");
    std::fs::write(slot.join(".git"), pointer.as_bytes()).expect("pointer");
    return (parent, slot, pointer);
}

/// A folder holding only this program's pointer is removed by its held identity.
#[test]
fn a_recovery_slot_holding_only_the_pointer_is_removed() {
    let root: PathBuf = fixture("recovery-slot-removed");
    let (parent, slot, pointer) = recovery_slot(root.as_path());
    let folder: ObjectId =
        recovery_slot_folder_identity(slot.as_path()).expect("the folder identity reads");
    remove_the_recovery_slot(
        parent.as_path(),
        "cli-git-recovery-one",
        &folder,
        pointer.as_str(),
    )
    .expect("the slot is removed");
    assert!(!slot.exists(), "the recovery slot folder is gone");
    remove(root.as_path());
}

/// A folder whose identity is another object is kept with its pointer.
#[test]
fn a_recovery_slot_of_another_identity_is_kept() {
    let root: PathBuf = fixture("recovery-slot-other-identity");
    let (parent, slot, pointer) = recovery_slot(root.as_path());
    let folder: ObjectId =
        recovery_slot_folder_identity(slot.as_path()).expect("the folder identity reads");
    let other: ObjectId = ObjectId {
        inode: folder.inode.saturating_add(1),
        ..folder
    };
    remove_the_recovery_slot(
        parent.as_path(),
        "cli-git-recovery-one",
        &other,
        pointer.as_str(),
    )
    .expect("another identity keeps the folder");
    assert!(slot.join(".git").is_file(), "the folder and pointer stay");
    remove(root.as_path());
}

/// A folder whose pointer names another registration is kept.
#[test]
fn a_recovery_slot_with_another_pointer_is_kept() {
    let root: PathBuf = fixture("recovery-slot-other-pointer");
    let (parent, slot, _pointer) = recovery_slot(root.as_path());
    let folder: ObjectId =
        recovery_slot_folder_identity(slot.as_path()).expect("the folder identity reads");
    let other: String = the_recovery_pointer(Path::new("/other"), "cli-git-recovery-one");
    remove_the_recovery_slot(
        parent.as_path(),
        "cli-git-recovery-one",
        &folder,
        other.as_str(),
    )
    .expect("another pointer keeps the folder");
    assert!(slot.join(".git").is_file(), "the folder and pointer stay");
    remove(root.as_path());
}

/// A folder holding one more entry is kept whole.
#[test]
fn a_recovery_slot_with_another_entry_is_kept() {
    let root: PathBuf = fixture("recovery-slot-extra-entry");
    let (parent, slot, pointer) = recovery_slot(root.as_path());
    std::fs::write(slot.join("person.txt"), b"kept\n").expect("person's entry");
    let folder: ObjectId =
        recovery_slot_folder_identity(slot.as_path()).expect("the folder identity reads");
    remove_the_recovery_slot(
        parent.as_path(),
        "cli-git-recovery-one",
        &folder,
        pointer.as_str(),
    )
    .expect("another entry keeps the folder");
    assert!(slot.join(".git").is_file(), "the pointer stays");
    assert_eq!(
        std::fs::read(slot.join("person.txt")).expect("the person's entry stays"),
        b"kept\n"
    );
    remove(root.as_path());
}
