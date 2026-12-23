//! Controls for the fresh-copy comparison and its change records:
//!  a draft before the mount record,
//!  a draft during the fill before the restore record,
//!  and a draft after the last record all keep the tree,
//!  while a clone equal to the fresh copy and one whose differences its records explain are accepted.

use super::super::add_proof_origin_changes::{
    compare_a_clone_with_a_fresh_copy,
    compare_and_keep_path,
};
use super::super::add_proof_kept_path::kept_path_still_differs;
use super::super::add_proof_origin_records::{
    publish_left_out_changes,
    read_left_out_changes,
};
use super::super::add_proof_origin_restore_records::{
    read_restore_changes,
    restore_changes_name,
};
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_own_manifest;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::TrashManifest;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_stat_fields::fields_of;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// Copy a small fixture tree without following links.
fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the copy folder");
    for listed in std::fs::read_dir(from).expect("the source lists") {
        let entry = listed.expect("one entry");
        let target = to.join(entry.file_name());
        let kind = entry.file_type().expect("the entry kind");
        if kind.is_dir() {
            copy_tree(entry.path().as_path(), target.as_path());
        } else if kind.is_symlink() {
            std::os::unix::fs::symlink(std::fs::read_link(entry.path()).expect("link"), target)
                .expect("copied link");
        } else {
            std::fs::hard_link(entry.path(), target.as_path()).expect("linked file");
        }
    }
}

/// Replace a path with new bytes without writing through a hard link.
fn replace_file(path: &Path, bytes: &[u8]) {
    let _ = std::fs::remove_file(path);
    std::fs::write(path, bytes).expect("replacement file");
}

/// A fresh tree and an identical clone.
fn pair(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root = fixture(name);
    let fresh = root.join("fresh");
    let clone = root.join("clone");
    let home = root.join("home");
    std::fs::create_dir_all(fresh.join(".git")).expect("git folder");
    std::fs::create_dir_all(fresh.join("dir")).expect("dir");
    std::fs::create_dir_all(home.as_path()).expect("home");
    std::fs::write(fresh.join("plain.txt"), b"plain\n").expect("file");
    std::fs::write(fresh.join("dir/inner.txt"), b"inner\n").expect("inner");
    std::fs::write(fresh.join(".git/HEAD"), b"ref: refs/heads/main\n").expect("head");
    copy_tree(fresh.as_path(), clone.as_path());
    return (root, fresh, clone);
}

/// Compare with one nonce.
fn compared(fresh: &Path, clone: &Path, home: &Path, nonce: &RequestNonce) -> Result<(), String> {
    return compare_a_clone_with_a_fresh_copy(clone, fresh, home, "topic", nonce);
}

/// A draft written before the mount record ends is not adopted.
#[test]
fn a_draft_written_before_the_mount_record_is_kept() {
    let (root, fresh, clone) = pair("origin-draft-before-mount");
    let nonce = RequestNonce::fresh().expect("nonce");
    std::thread::sleep(std::time::Duration::from_millis(10));
    replace_file(clone.join("plain.txt").as_path(), b"draft changed\n");
    let refused = compared(fresh.as_path(), clone.as_path(), root.join("home").as_path(), &nonce)
        .expect_err("the draft differs from the fresh copy");
    assert!(refused.contains("plain.txt"), "{refused}");
    remove(root.as_path());
}

/// A draft written during the fill before the restore record is not adopted.
#[test]
fn a_draft_written_before_the_restore_record_is_kept() {
    let (root, fresh, clone) = pair("origin-draft-before-restore-record");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    publish_left_out_changes(home.as_path(), "topic", &nonce, clone.as_path(), None)
        .expect("left-out record");
    std::fs::write(clone.join("new-note.txt"), b"kept\n").expect("draft");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("the added path is unexplained");
    assert!(refused.contains("new-note.txt"), "{refused}");
    remove(root.as_path());
}

/// A draft written after the last record still keeps the tree.
#[test]
fn a_draft_written_after_the_last_record_is_kept() {
    let (root, fresh, clone) = pair("origin-draft-after-last-record");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    publish_left_out_changes(home.as_path(), "topic", &nonce, clone.as_path(), None)
        .expect("left-out record");
    replace_file(clone.join("dir/inner.txt").as_path(), b"changed\n");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("the late draft is unexplained");
    assert!(refused.contains("dir/inner.txt"), "{refused}");
    remove(root.as_path());
}

/// A draft and a missing path each name the one path that kept the tree.
#[test]
fn a_refusal_names_the_path_and_facts_that_kept_the_tree() {
    let (root, fresh, clone) = pair("origin-kept-path");
    let nonce = RequestNonce::fresh().expect("nonce");
    replace_file(clone.join("plain.txt").as_path(), b"draft changed\n");
    let mut kept = None;
    let refused = compare_and_keep_path(
        clone.as_path(),
        fresh.as_path(),
        root.join("home").as_path(),
        "topic",
        &nonce,
        &mut kept,
    )
    .expect_err("the draft differs");
    assert!(refused.contains("plain.txt"), "{refused}");
    let fact = kept.expect("the draft names the kept path");
    assert_eq!(fact.path, b"plain.txt");
    assert!(fact.facts.is_some());
    assert!(kept_path_still_differs(clone.as_path(), &fact).expect("the path reads"));
    let _ = std::fs::remove_file(clone.join("dir/inner.txt"));
    let mut missing_kept = None;
    let missing_refused = compare_and_keep_path(
        clone.as_path(),
        fresh.as_path(),
        root.join("home").as_path(),
        "topic",
        &nonce,
        &mut missing_kept,
    )
    .expect_err("the missing path differs");
    assert!(missing_refused.contains("dir/inner.txt"), "{missing_refused}");
    let missing_fact = missing_kept.expect("the missing path names the kept path");
    assert_eq!(missing_fact.path, b"dir/inner.txt");
    assert_eq!(missing_fact.facts, None);
    assert!(kept_path_still_differs(clone.as_path(), &missing_fact).expect("the path reads"));
    remove(root.as_path());
}

/// An unchanged clone is accepted.
#[test]
fn a_clone_equal_to_the_fresh_copy_is_accepted() {
    let (root, fresh, clone) = pair("origin-unchanged");
    let nonce = RequestNonce::fresh().expect("nonce");
    compared(fresh.as_path(), clone.as_path(), root.join("home").as_path(), &nonce)
        .expect("nothing differs");
    remove(root.as_path());
}

/// A draft under the copied administration is kept.
#[test]
fn a_draft_in_the_copied_git_folder_is_kept() {
    let (root, fresh, clone) = pair("origin-git-draft");
    let nonce = RequestNonce::fresh().expect("nonce");
    replace_file(clone.join(".git/COMMIT_EDITMSG").as_path(), b"draft\n");
    let refused = compared(fresh.as_path(), clone.as_path(), root.join("home").as_path(), &nonce)
        .expect_err("the copied administration differs");
    assert!(refused.contains(".git/COMMIT_EDITMSG"), "{refused}");
    remove(root.as_path());
}

/// A same-size rewrite whose modification time is put back is kept.
#[test]
fn a_same_size_rewrite_with_the_old_time_is_kept() {
    let (root, fresh, clone) = pair("origin-same-size-rewrite");
    let nonce = RequestNonce::fresh().expect("nonce");
    let path = clone.join("plain.txt");
    let old_time = std::fs::metadata(path.as_path()).expect("metadata").modified().expect("mtime");
    std::thread::sleep(std::time::Duration::from_millis(10));
    std::fs::remove_file(path.as_path()).expect("unlink the clone link");
    std::thread::sleep(std::time::Duration::from_millis(10));
    std::fs::write(path.as_path(), b"PLAIN\n").expect("same length rewrite");
    let file = std::fs::OpenOptions::new().write(true).open(path.as_path()).expect("open");
    file.set_modified(old_time).expect("old time");
    drop(file);
    assert_eq!(std::fs::read(fresh.join("plain.txt")).expect("fresh stays"), b"plain\n");
    assert_eq!(std::fs::read(path.as_path()).expect("clone changed"), b"PLAIN\n");
    use std::os::unix::fs::MetadataExt as _;
    let fresh_meta = std::fs::metadata(fresh.join("plain.txt")).expect("fresh meta");
    let clone_meta = std::fs::metadata(path.as_path()).expect("clone meta");
    assert_ne!(
        (fresh_meta.ctime(), fresh_meta.ctime_nsec()),
        (clone_meta.ctime(), clone_meta.ctime_nsec()),
        "fresh {} clone {} paths {} {}",
        fresh_meta.ctime(),
        clone_meta.ctime(),
        fresh.display(),
        path.display()
    );
    let refused = compared(fresh.as_path(), clone.as_path(), root.join("home").as_path(), &nonce)
        .expect_err("the change time still differs");
    assert!(refused.contains("plain.txt"), "{refused}");
    remove(root.as_path());
}

/// A missing or damaged left-out record explains nothing.
#[test]
fn a_damaged_or_missing_record_explains_nothing() {
    let (root, fresh, clone) = pair("origin-damaged-record");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    let store = crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::fill_tree_name("topic");
    let _ = store;
    std::fs::write(home.join("topic.left-out-changes"), b"nonce=bad\nformat=v2\ntrash=-\nmanifest=-\n")
        .expect("another add's record");
    std::fs::write(clone.join("extra.txt"), b"x\n").expect("extra");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("another add's record explains nothing");
    assert!(refused.contains("extra.txt"), "{refused}");
    std::fs::write(home.join("topic.left-out-changes"), b"broken\n").expect("damaged");
    let refused_again = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("a damaged record explains nothing");
    assert!(refused_again.contains("line without"), "{refused}");
    remove(root.as_path());
}

/// The left-out record round-trips and a moved directory is accepted by identity.
#[test]
fn a_moved_directory_matching_the_manifest_is_accepted_and_its_edits_keep_the_tree() {
    let (root, fresh, clone) = pair("origin-left-out");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    let trash_name = String::from("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
    let trash_path = clone.join(".claude/cli-git-trash").join(trash_name.as_str());
    std::fs::create_dir_all(trash_path.as_path()).expect("trash");
    let moved_path = clone.join("dir");
    let fresh_identity = identity_at(
        &open_root(fresh.as_path()).expect("fresh opens"),
        std::ffi::OsStr::new("dir"),
    )
    .expect("fresh dir identity");
    std::fs::rename(moved_path.as_path(), trash_path.join("d0")).expect("move dir into trash");
    let trash_dir_identity = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
        &std::fs::File::open(trash_path.as_path()).expect("trash opens"),
    )
    .expect("trash identity");
    let manifest = TrashManifest {
        name: trash_name.clone(),
        trash: trash_dir_identity,
        entries: vec![fresh_identity],
        kept: true,
        copied_git: None,
        inherited: 0,
    };
    worktree_trash_own_manifest::write(clone.as_path(), &manifest).expect("manifest");
    publish_left_out_changes(home.as_path(), "topic", &nonce, clone.as_path(), Some(&manifest))
        .expect("left-out record");
    let read_back = read_left_out_changes(home.as_path(), "topic", &nonce)
        .expect("record reads")
        .expect("record stands");
    assert_eq!(read_back.trash_name.as_deref(), Some(trash_name.as_str()));
    compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect("the move is explained");
    replace_file(trash_path.join("d0/inner.txt").as_path(), b"edited\n");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("an edit inside the trash is kept");
    assert!(refused.contains("differs") || refused.contains("differs from"), "{refused}");
    std::fs::remove_file(trash_path.join("d0/inner.txt")).expect("remove edited inner");
    std::fs::hard_link(fresh.join("dir/inner.txt"), trash_path.join("d0/inner.txt"))
        .expect("restore the fresh inner file");
    compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect("the restored trash matches");
    std::fs::write(trash_path.join("d0/new.txt"), b"person\n").expect("extra in trash");
    let refused_again = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("an added file in the trash is kept");
    assert!(refused_again.contains("not in the fresh copy"), "{refused}");
    remove(root.as_path());
}

/// A restore record names a written path and its recorded stat data.
#[test]
fn a_restore_record_accepts_only_the_recorded_path_and_stat() {
    let (root, fresh, clone) = pair("origin-restore-record");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    let path = clone.join("plain.txt");
    replace_file(path.as_path(), b"restored\n");
    let metadata = std::fs::metadata(path.as_path()).expect("metadata");
    let stored = fields_of(&metadata);
    let text = format!(
        "nonce={}\nformat=v2\npresent={} {} {} {} {} {} {} {} {}\n",
        nonce.as_str(),
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::bytes_as_hexadecimal(b"plain.txt"),
        stored.ctime_seconds,
        stored.ctime_nanos,
        stored.mtime_seconds,
        stored.mtime_nanos,
        stored.ino,
        stored.uid,
        stored.gid,
        stored.size
    );
    replace_private_file(home.join(restore_changes_name("topic")).as_path(), text.as_bytes())
        .expect("record");
    let _ = read_restore_changes(home.as_path(), "topic", &nonce)
        .expect("record reads")
        .expect("record stands");
    compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect("the recorded write is explained");
    replace_file(path.as_path(), b"changed!\n");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("the rewrite changed the recorded stat");
    assert!(refused.contains("changed since the restore"), "{refused}");
    remove(root.as_path());
}
