//! Controls for the pointer's exchange:
//!  the pointer bytes go to the trash's next entry,
//!  the manifest records the copied administration,
//!  one call swaps them,
//!  a resume finds the swap already done,
//!  and a `.git` the manifest does not name refuses.

use super::exchange_the_git_entry;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_exchange_preparation::prepare_the_exchange;
use std::path::PathBuf;

/// A clone root holding the copied administration and the pointer bytes.
fn a_clone_root(name: &str) -> (PathBuf, Vec<u8>) {
    let root: PathBuf = fixture(name);
    std::fs::create_dir(root.join(".git")).expect("the copied administration");
    std::fs::write(root.join(".git").join("HEAD"), b"ref: refs/heads/topic\n")
        .expect("a file inside the copy");
    let pointer: Vec<u8> = format!(
        "gitdir: {}\n",
        root.join(".git").join("worktrees").join("topic").display()
    )
    .into_bytes();
    return (root, pointer);
}

#[test]
fn the_exchange_puts_the_pointer_in_the_slot_and_the_copy_in_the_trash() {
    let (root, pointer) = a_clone_root("exchange-one");
    let prepared = prepare_the_exchange(root.as_path(), pointer.as_slice(), None)
        .expect("the exchange is prepared");
    assert!(!prepared.already_swapped);
    let trash_entry: PathBuf = root
        .join(".claude")
        .join("cli-git-trash")
        .join(prepared.manifest.name.as_str())
        .join(prepared.entry.as_str());
    assert_eq!(
        std::fs::read(trash_entry.as_path()).expect("the pointer file"),
        pointer
    );
    assert!(
        prepared.manifest.entries.is_empty(),
        "the set-aside entries are none and the copied administration is recorded apart from them"
    );
    assert!(
        prepared.manifest.copied_git.is_some(),
        "the copied administration is recorded"
    );
    assert!(
        prepared.manifest.kept,
        "a clone's trash is kept until its worktree is removed"
    );
    exchange_the_git_entry(root.as_path(), &prepared).expect("the exchange");
    assert_eq!(
        std::fs::read(root.join(".git")).expect("the slot's pointer"),
        pointer,
        "the slot holds the saved pointer"
    );
    assert!(
        trash_entry.is_dir(),
        "the copied administration is in the trash"
    );
    assert!(trash_entry.join("HEAD").is_file(), "the copy is whole");
    remove(root.as_path());
}

#[test]
fn a_resume_finds_the_swap_done_and_does_not_swap_again() {
    let (root, pointer) = a_clone_root("exchange-resume");
    let prepared =
        prepare_the_exchange(root.as_path(), pointer.as_slice(), None).expect("the preparation");
    exchange_the_git_entry(root.as_path(), &prepared).expect("the exchange");
    let carried =
        crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_fill_leave_outs::the_trash_of_a_filled_clone(
            root.as_path(),
        )
        .expect("the trash reads")
        .expect("one trash stands");
    let again = prepare_the_exchange(root.as_path(), pointer.as_slice(), Some(carried))
        .expect("the resume's preparation");
    assert!(
        again.already_swapped,
        "the resume reads the pointer and the manifest"
    );
    exchange_the_git_entry(root.as_path(), &again).expect("a second exchange does nothing");
    assert_eq!(
        std::fs::read(root.join(".git")).expect("the pointer"),
        pointer
    );
    remove(root.as_path());
}

#[test]
fn a_pointer_the_manifest_does_not_name_refuses() {
    let (root, pointer) = a_clone_root("exchange-unnamed");
    // The slot already holds a pointer file, and no trash names it.
    std::fs::remove_dir_all(root.join(".git")).expect("the copy goes");
    std::fs::write(root.join(".git"), pointer.as_slice()).expect("a pointer no manifest names");
    let refusal: String = prepare_the_exchange(root.as_path(), pointer.as_slice(), None)
        .expect_err("nothing proves whose pointer it is");
    assert!(refusal.contains("does not name"), "{refusal}");
    assert_eq!(
        std::fs::read(root.join(".git")).expect("the pointer"),
        pointer,
        "nothing was changed"
    );
    remove(root.as_path());
}

#[test]
fn a_slot_that_is_not_the_pointer_the_add_saved_refuses() {
    let (root, pointer) = a_clone_root("exchange-foreign");
    let prepared =
        prepare_the_exchange(root.as_path(), pointer.as_slice(), None).expect("the preparation");
    exchange_the_git_entry(root.as_path(), &prepared).expect("the exchange");
    let other: Vec<u8> = b"gitdir: /another/registration\n".to_vec();
    std::fs::write(root.join(".git"), other.as_slice()).expect("another pointer");
    let carried =
        crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_fill_leave_outs::the_trash_of_a_filled_clone(
            root.as_path(),
        )
        .expect("the trash reads")
        .expect("one trash stands");
    let refusal: String = prepare_the_exchange(root.as_path(), pointer.as_slice(), Some(carried))
        .expect_err("another pointer is refused");
    assert!(
        refusal.contains("not the pointer this add saved"),
        "{refusal}"
    );
    remove(root.as_path());
}

#[test]
fn a_resume_before_the_swap_reuses_the_pointer_entry() {
    let (root, pointer) = a_clone_root("exchange-resume-before-swap");
    let prepared =
        prepare_the_exchange(root.as_path(), pointer.as_slice(), None).expect("the preparation");
    let again = prepare_the_exchange(
        root.as_path(),
        pointer.as_slice(),
        Some(prepared.manifest.clone()),
    )
    .expect("the second preparation");
    assert!(!again.already_swapped, "the swap has not run yet");
    assert_eq!(
        again.entry, prepared.entry,
        "the same trash entry is reused"
    );
    assert_eq!(
        again.pointer_file, prepared.pointer_file,
        "the pointer file is the one the first preparation wrote"
    );
    exchange_the_git_entry(root.as_path(), &again).expect("the exchange");
    assert_eq!(
        std::fs::read(root.join(".git")).expect("the slot's pointer"),
        pointer
    );
    remove(root.as_path());
}

#[test]
fn a_resume_after_the_service_took_the_copy_away_still_finishes() {
    let (root, pointer) = a_clone_root("exchange-service-took-copy");
    let prepared =
        prepare_the_exchange(root.as_path(), pointer.as_slice(), None).expect("the preparation");
    exchange_the_git_entry(root.as_path(), &prepared).expect("the exchange");
    let trash_entry: PathBuf = root
        .join(".claude")
        .join("cli-git-trash")
        .join(prepared.manifest.name.as_str())
        .join(prepared.entry.as_str());
    std::fs::remove_dir_all(trash_entry.as_path()).expect("the service took the copy away");
    let carried =
        crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_fill_leave_outs::the_trash_of_a_filled_clone(
            root.as_path(),
        )
        .expect("the trash reads")
        .expect("one trash stands");
    let again = prepare_the_exchange(root.as_path(), pointer.as_slice(), Some(carried))
        .expect("the pointer proves the exchange happened");
    assert!(again.already_swapped, "the resume does not exchange again");
    assert_eq!(
        std::fs::read(root.join(".git")).expect("the pointer"),
        pointer
    );
    exchange_the_git_entry(root.as_path(), &again).expect("a second exchange does nothing");
    remove(root.as_path());
}

#[test]
fn an_old_manifest_before_the_swap_is_migrated_and_finished() {
    use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_at;
    use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::TrashManifest;
    let (root, pointer) = a_clone_root("exchange-old-manifest");
    let name: String = "c".repeat(40);
    let trash: PathBuf = root
        .join(".claude")
        .join("cli-git-trash")
        .join(name.as_str());
    std::fs::create_dir_all(trash.as_path()).expect("the trash");
    std::fs::write(trash.join("d0"), pointer.as_slice())
        .expect("the pointer file in the old position");
    let root_file: std::fs::File =
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(root.as_path())
            .expect("the clone root");
    let copied = identity_at(&root_file, std::ffi::OsStr::new(".git"))
        .expect("the copied administration identity");
    let parent: std::fs::File =
        std::fs::File::open(root.join(".claude").join("cli-git-trash")).expect("the trash parent");
    let trash_file: std::fs::File = std::fs::File::open(trash.as_path()).expect("the trash");
    let old: TrashManifest = TrashManifest {
        name: name.clone(),
        trash: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(&trash_file)
            .expect("the trash identity"),
        entries: vec![copied],
        kept: false,
        copied_git: None,
        inherited: 0,
        written_indices: Box::default(),
    };
    let prepared = prepare_the_exchange(root.as_path(), pointer.as_slice(), Some(old))
        .expect("the old manifest is migrated");
    assert_eq!(prepared.entry, "d0", "the old entry name stays");
    assert_eq!(
        prepared.manifest.entries,
        Vec::new(),
        "the copied administration is not an ordinary entry any more"
    );
    assert_eq!(prepared.manifest.copied_git, Some(copied));
    exchange_the_git_entry(root.as_path(), &prepared).expect("the exchange");
    assert_eq!(
        std::fs::read(root.join(".git")).expect("the slot's pointer"),
        pointer
    );
    assert!(
        trash.join("d0").join("HEAD").is_file(),
        "the copied administration moved to d0"
    );
    drop(parent);
    remove(root.as_path());
}
