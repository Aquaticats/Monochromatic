//! Controls for the fresh-copy comparison and its change records:
//!  a draft before the mount record,
//!  a draft during the fill before the restore record,
//!  and a draft after the last record all keep the tree,
//!  while a clone equal to the fresh copy and one whose differences its records explain are accepted.

use super::super::add_proof_origin_changes::{
    compare_a_clone_with_a_fresh_copy,
    compare_and_keep_path,
};
use super::super::add_proof_origin_compare_entries::{
    WalkedTrees,
    compare_walked_trees,
};
use super::super::add_proof_kept_path::kept_path_still_differs;
use super::super::add_proof_origin_folder_entries::folder_and_everything_below;
use super::super::add_proof_origin_records::{
    publish_left_out_changes,
    read_left_out_changes,
};
use super::super::add_proof_clean_removes_record::publish_clean_removes;
use super::super::add_proof_origin_restore_records::read_restore_changes;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    left_out_changes_name,
    restore_changes_name,
};
use super::super::add_proof_origin_tree_walk::{
    entries_of,
    root_entry,
};
use super::super::add_proof_tree_entry::folder_facts;
use crate::converting_the_main_checkout::subvolume_sync_attrs_extended::carried_attributes_at_path;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_own_manifest;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::TrashManifest;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::{
    bytes_as_hexadecimal,
    hexadecimal_as_bytes,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_stat_fields::fields_of;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::ffi::CString;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::{
    MetadataExt as _,
    PermissionsExt as _,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// Copy a small fixture tree without following links.
fn copy_tree(
    from: &Path,
    to: &Path,
) {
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
fn replace_file(
    path: &Path,
    bytes: &[u8],
) {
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

/// A path as the system calls that carry a name in bytes want it.
fn bytes_path(path: &Path) -> CString {
    return CString::new(path.as_os_str().as_bytes()).expect("a path without a NUL byte");
}

/// State the mode of one folder so a control does not rest on the process's file creation mask.
fn give_mode(
    path: &Path,
    mode: u32,
) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("the stated mode");
}

/// Give one path the user attribute the control planted;
/// false where the filesystem keeps no user attribute.
fn give_user_attribute(path: &Path) -> bool {
    let name: CString = CString::new("user.cli-git-control").expect("a name without NUL");
    let value: &[u8] = b"planted";
    // SAFETY: every name is NUL-terminated and outlives the call, and `value` holds its own length of readable bytes.
    let result: libc::c_int = unsafe {
        libc::lsetxattr(
            bytes_path(path).as_ptr(),
            name.as_ptr(),
            value.as_ptr().cast(),
            value.len(),
            0,
        )
    };
    return result == 0;
}

/// A group the account belongs to beside the one its files already carry;
/// nothing where it belongs to no second group.
fn another_group() -> Option<libc::gid_t> {
    // SAFETY: `getgid` takes no arguments and cannot fail.
    let current: libc::gid_t = unsafe { libc::getgid() };
    // SAFETY: a zero size asks how many groups the call lists.
    let count: libc::c_int = unsafe { libc::getgroups(0, std::ptr::null_mut()) };
    let mut groups: Vec<libc::gid_t> = vec![0; usize::try_from(count).unwrap_or(0)];
    // SAFETY: `groups` has room for `count` entries.
    let filled: libc::c_int = unsafe { libc::getgroups(count, groups.as_mut_ptr()) };
    groups.truncate(usize::try_from(filled).unwrap_or(0));
    return groups
        .into_iter()
        .find(|group: &libc::gid_t| return *group != current);
}

/// The fresh-copy facts of one folder with its owner replaced by another number.
fn folder_facts_with_another_owner(path: &Path) -> Vec<u8> {
    let metadata = std::fs::symlink_metadata(path).expect("the folder metadata");
    let attributes = carried_attributes_at_path(path);
    return folder_facts(
        &metadata,
        metadata.uid().wrapping_add(1),
        metadata.gid(),
        &attributes,
    );
}

/// The fresh-copy facts of one folder with its group replaced by another number.
fn folder_facts_with_another_group(path: &Path) -> Vec<u8> {
    let metadata = std::fs::symlink_metadata(path).expect("the folder metadata");
    let attributes = carried_attributes_at_path(path);
    return folder_facts(
        &metadata,
        metadata.uid(),
        metadata.gid().wrapping_add(1),
        &attributes,
    );
}

/// Ask the comparison seam with one path's facts replaced by hand;
/// `.` names the root folder.
fn compared_with_changed_facts(
    fresh_root: &Path,
    clone_root: &Path,
    relative: &[u8],
    facts: Vec<u8>,
) -> Result<(), String> {
    let fresh_entries = entries_of(fresh_root).expect("the fresh copy walks");
    let mut current_entries = entries_of(clone_root).expect("the clone walks");
    let fresh_root_entry = root_entry(fresh_root).expect("the fresh root reads");
    let mut current_root_entry = root_entry(clone_root).expect("the clone root reads");
    if relative == b"." {
        current_root_entry.facts = facts;
    } else {
        let entry = current_entries
            .get_mut(relative)
            .expect("the folder entry exists");
        entry.facts = facts;
    }
    let mut kept = None;
    let trees = WalkedTrees {
        clone_root,
        fresh: &fresh_entries,
        current: &current_entries,
        fresh_root_entry: &fresh_root_entry,
        current_root_entry: &current_root_entry,
        left_out: None,
        restore: None,
        clean_removes: &[],
    };
    return compare_walked_trees(trees, &mut kept);
}

/// The left-out record with `.claude` as the add left it and no trash parent yet.
fn record_the_adds_claude_folder(
    home: &Path,
    clone: &Path,
    nonce: &RequestNonce,
) {
    std::fs::create_dir(clone.join(".claude")).expect("the add's .claude folder");
    give_mode(clone.join(".claude").as_path(), 0o750);
    publish_left_out_changes(home, "topic", nonce, clone, None).expect("left-out record");
}

/// Compare with one nonce.
fn compared(
    fresh: &Path,
    clone: &Path,
    home: &Path,
    nonce: &RequestNonce,
) -> Result<(), String> {
    return compare_a_clone_with_a_fresh_copy(clone, fresh, home, "topic", nonce);
}

/// A draft written before the mount record ends is not adopted.
#[test]
fn a_draft_written_before_the_mount_record_is_kept() {
    let (root, fresh, clone) = pair("origin-draft-before-mount");
    let nonce = RequestNonce::fresh().expect("nonce");
    std::thread::sleep(std::time::Duration::from_millis(10));
    replace_file(clone.join("plain.txt").as_path(), b"draft changed\n");
    let refused = compared(
        fresh.as_path(),
        clone.as_path(),
        root.join("home").as_path(),
        &nonce,
    )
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
    assert!(
        missing_refused.contains("dir/inner.txt"),
        "{missing_refused}"
    );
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
    compared(
        fresh.as_path(),
        clone.as_path(),
        root.join("home").as_path(),
        &nonce,
    )
    .expect("nothing differs");
    remove(root.as_path());
}

/// A draft under the copied administration is kept.
#[test]
fn a_draft_in_the_copied_git_folder_is_kept() {
    let (root, fresh, clone) = pair("origin-git-draft");
    let nonce = RequestNonce::fresh().expect("nonce");
    replace_file(clone.join(".git/COMMIT_EDITMSG").as_path(), b"draft\n");
    let refused = compared(
        fresh.as_path(),
        clone.as_path(),
        root.join("home").as_path(),
        &nonce,
    )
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
    let old_time = std::fs::metadata(path.as_path())
        .expect("metadata")
        .modified()
        .expect("mtime");
    std::thread::sleep(std::time::Duration::from_millis(10));
    std::fs::remove_file(path.as_path()).expect("unlink the clone link");
    std::thread::sleep(std::time::Duration::from_millis(10));
    std::fs::write(path.as_path(), b"PLAIN\n").expect("same length rewrite");
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(path.as_path())
        .expect("open");
    file.set_modified(old_time).expect("old time");
    drop(file);
    assert_eq!(
        std::fs::read(fresh.join("plain.txt")).expect("fresh stays"),
        b"plain\n"
    );
    assert_eq!(
        std::fs::read(path.as_path()).expect("clone changed"),
        b"PLAIN\n"
    );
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
    let refused = compared(
        fresh.as_path(),
        clone.as_path(),
        root.join("home").as_path(),
        &nonce,
    )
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
    std::fs::write(
        home.join("topic.left-out-changes"),
        b"nonce=bad\nformat=v2\ntrash=-\nmanifest=-\n",
    )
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
    let trash_path = clone
        .join(".claude/cli-git-trash")
        .join(trash_name.as_str());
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
        written_indices: Box::default(),
    };
    worktree_trash_own_manifest::write(clone.as_path(), &manifest).expect("manifest");
    publish_left_out_changes(
        home.as_path(),
        "topic",
        &nonce,
        clone.as_path(),
        Some(&manifest),
    )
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
    assert!(
        refused.contains("differs") || refused.contains("differs from"),
        "{refused}"
    );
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

/// What:
///  A manifest somebody changed after the leave-out record was published keeps the tree.
/// Why:
///  The record binds the manifest's bytes by their SHA-256 hash,
///  so a manifest rewritten after the leave-out is refused before its identities are believed.
#[test]
fn a_changed_manifest_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-changed-manifest");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    let trash_name = String::from("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
    let trash_path = clone
        .join(".claude/cli-git-trash")
        .join(trash_name.as_str());
    std::fs::create_dir_all(trash_path.as_path()).expect("trash");
    let fresh_identity = identity_at(
        &open_root(fresh.as_path()).expect("fresh opens"),
        std::ffi::OsStr::new("dir"),
    )
    .expect("fresh dir identity");
    std::fs::rename(clone.join("dir").as_path(), trash_path.join("d0"))
        .expect("move dir into trash");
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
        written_indices: Box::default(),
    };
    worktree_trash_own_manifest::write(clone.as_path(), &manifest).expect("manifest");
    publish_left_out_changes(
        home.as_path(),
        "topic",
        &nonce,
        clone.as_path(),
        Some(&manifest),
    )
    .expect("left-out record");
    let manifest_path = trash_path.join(".manifest");
    let mut changed = std::fs::read(manifest_path.as_path()).expect("manifest bytes");
    changed.push(b';');
    std::fs::write(manifest_path.as_path(), changed.as_slice()).expect("changed manifest");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("a changed manifest keeps the tree");
    assert!(
        refused.contains("changed since the leave-out recorded it"),
        "{refused}"
    );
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
    replace_private_file(
        home.join(restore_changes_name("topic")).as_path(),
        text.as_bytes(),
    )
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

/// A regular file a person put at `.claude` is not the folder the leave-out made.
#[test]
fn a_regular_file_at_claude_is_not_taken_for_the_adds_trash() {
    let (root, fresh, clone) = pair("origin-claude-file");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    publish_left_out_changes(home.as_path(), "topic", &nonce, clone.as_path(), None)
        .expect("left-out record");
    std::fs::write(clone.join(".claude"), b"a person's file\n").expect("the person's file");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("a file at .claude is not the add's folder");
    assert!(refused.contains(".claude"), "{refused}");
    remove(root.as_path());
}

/// A symbolic link a person put at `.claude` is not the folder the leave-out made.
#[test]
fn a_link_at_claude_is_not_taken_for_the_adds_trash() {
    let (root, fresh, clone) = pair("origin-claude-link");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    publish_left_out_changes(home.as_path(), "topic", &nonce, clone.as_path(), None)
        .expect("left-out record");
    std::os::unix::fs::symlink(fresh.join("plain.txt"), clone.join(".claude")).expect("the link");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("a link at .claude is not the add's folder");
    assert!(refused.contains(".claude"), "{refused}");
    remove(root.as_path());
}

/// A named pipe a person put at `.claude` is not the folder the leave-out made.
#[test]
fn a_pipe_at_claude_is_not_taken_for_the_adds_trash() {
    let (root, fresh, clone) = pair("origin-claude-pipe");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    publish_left_out_changes(home.as_path(), "topic", &nonce, clone.as_path(), None)
        .expect("left-out record");
    let path: CString = bytes_path(clone.join(".claude").as_path());
    // SAFETY: `path` is NUL-terminated and outlives the call.
    let made: libc::c_int = unsafe { libc::mkfifo(path.as_ptr(), 0o600) };
    assert_eq!(made, 0, "the control makes a pipe at .claude");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("a pipe at .claude is not the add's folder");
    assert!(refused.contains(".claude"), "{refused}");
    remove(root.as_path());
}

/// A folder at `.claude` the leave-out did not make keeps the tree.
#[test]
fn a_folder_at_claude_the_leave_out_did_not_make_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-claude-person-folder");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    publish_left_out_changes(home.as_path(), "topic", &nonce, clone.as_path(), None)
        .expect("left-out record");
    std::fs::create_dir(clone.join(".claude")).expect("a folder a person made");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("a folder the leave-out did not make is kept");
    assert!(refused.contains(".claude"), "{refused}");
    remove(root.as_path());
}

/// A regular file a person put at the trash parent is not the folder the leave-out made.
#[test]
fn a_regular_file_at_the_trash_parent_is_not_taken_for_the_adds_trash() {
    let (root, fresh, clone) = pair("origin-trash-parent-file");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    record_the_adds_claude_folder(home.as_path(), clone.as_path(), &nonce);
    std::fs::write(clone.join(".claude/cli-git-trash"), b"a person's file\n")
        .expect("the person's file");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("a file at the trash parent is not the add's folder");
    assert!(refused.contains(".claude/cli-git-trash"), "{refused}");
    remove(root.as_path());
}

/// A symbolic link a person put at the trash parent is not the folder the leave-out made.
#[test]
fn a_link_at_the_trash_parent_is_not_taken_for_the_adds_trash() {
    let (root, fresh, clone) = pair("origin-trash-parent-link");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    record_the_adds_claude_folder(home.as_path(), clone.as_path(), &nonce);
    std::os::unix::fs::symlink(fresh.join("plain.txt"), clone.join(".claude/cli-git-trash"))
        .expect("the link");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("a link at the trash parent is not the add's folder");
    assert!(refused.contains(".claude/cli-git-trash"), "{refused}");
    remove(root.as_path());
}

/// A named pipe a person put at the trash parent is not the folder the leave-out made.
#[test]
fn a_pipe_at_the_trash_parent_is_not_taken_for_the_adds_trash() {
    let (root, fresh, clone) = pair("origin-trash-parent-pipe");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    record_the_adds_claude_folder(home.as_path(), clone.as_path(), &nonce);
    let path: CString = bytes_path(clone.join(".claude/cli-git-trash").as_path());
    // SAFETY: `path` is NUL-terminated and outlives the call.
    let made: libc::c_int = unsafe { libc::mkfifo(path.as_ptr(), 0o600) };
    assert_eq!(made, 0, "the control makes a pipe at the trash parent");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("a pipe at the trash parent is not the add's folder");
    assert!(refused.contains(".claude/cli-git-trash"), "{refused}");
    remove(root.as_path());
}

/// A folder at the trash parent the leave-out did not make keeps the tree.
#[test]
fn a_folder_at_the_trash_parent_the_leave_out_did_not_make_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-trash-parent-person-folder");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    record_the_adds_claude_folder(home.as_path(), clone.as_path(), &nonce);
    std::fs::create_dir(clone.join(".claude/cli-git-trash")).expect("a folder a person made");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("a folder the leave-out did not make is kept");
    assert!(refused.contains(".claude/cli-git-trash"), "{refused}");
    remove(root.as_path());
}

/// A record of the add's `.claude` folder that names another owner keeps the tree,
/// showing the recorded folder facts bind the owner even where this process may not change one.
#[test]
fn a_changed_recorded_owner_of_the_adds_folder_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-claude-recorded-owner");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    record_the_adds_claude_folder(home.as_path(), clone.as_path(), &nonce);
    let record_path: PathBuf = home.join(left_out_changes_name("topic"));
    let text: String = std::fs::read_to_string(record_path.as_path()).expect("record text");
    let mut replaced: String = String::new();
    let mut found: bool = false;
    for line in text.lines() {
        let Some(value) = line.strip_prefix("claude=") else {
            replaced.push_str(line);
            replaced.push('\n');
            continue;
        };
        let mut facts: Vec<u8> = hexadecimal_as_bytes(value).expect("recorded facts read");
        // The facts begin with the kind byte and the four-byte mode, then the four-byte owner.
        let owner: u32 = u32::from_le_bytes([facts[5], facts[6], facts[7], facts[8]]);
        facts[5..9].copy_from_slice(&owner.wrapping_add(1).to_le_bytes());
        replaced.push_str(format!("claude={}\n", bytes_as_hexadecimal(facts.as_slice())).as_str());
        found = true;
    }
    assert!(found, "the record names the .claude folder facts");
    replace_private_file(record_path.as_path(), replaced.as_bytes()).expect("the tampered record");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("a different recorded owner keeps the tree");
    assert!(refused.contains(".claude"), "{refused}");
    remove(root.as_path());
}

/// A record of the add's `.claude` folder that names another group keeps the tree,
/// showing the recorded folder facts bind the group even where this process belongs to no second group.
#[test]
fn a_changed_recorded_group_of_the_adds_folder_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-claude-recorded-group");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    record_the_adds_claude_folder(home.as_path(), clone.as_path(), &nonce);
    let record_path: PathBuf = home.join(left_out_changes_name("topic"));
    let text: String = std::fs::read_to_string(record_path.as_path()).expect("record text");
    let mut replaced: String = String::new();
    let mut found: bool = false;
    for line in text.lines() {
        let Some(value) = line.strip_prefix("claude=") else {
            replaced.push_str(line);
            replaced.push('\n');
            continue;
        };
        let mut facts: Vec<u8> = hexadecimal_as_bytes(value).expect("recorded facts read");
        // The facts begin with the kind byte,
        // the four-byte mode and the four-byte owner,
        // then the four-byte group.
        let group: u32 = u32::from_le_bytes([facts[9], facts[10], facts[11], facts[12]]);
        facts[9..13].copy_from_slice(&group.wrapping_add(1).to_le_bytes());
        replaced.push_str(format!("claude={}\n", bytes_as_hexadecimal(facts.as_slice())).as_str());
        found = true;
    }
    assert!(found, "the record names the .claude folder facts");
    replace_private_file(record_path.as_path(), replaced.as_bytes()).expect("the tampered record");
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("a different recorded group keeps the tree");
    assert!(refused.contains(".claude"), "{refused}");
    remove(root.as_path());
}

/// A changed mode of a folder keeps the tree and names the folder.
#[test]
fn a_mode_change_of_a_folder_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-folder-mode");
    let nonce = RequestNonce::fresh().expect("nonce");
    give_mode(fresh.join("dir").as_path(), 0o755);
    give_mode(clone.join("dir").as_path(), 0o755);
    give_mode(clone.join("dir").as_path(), 0o700);
    let refused = compared(
        fresh.as_path(),
        clone.as_path(),
        root.join("home").as_path(),
        &nonce,
    )
    .expect_err("the folder's mode differs");
    assert!(refused.contains("dir"), "{refused}");
    remove(root.as_path());
}

/// A changed owner of a folder keeps the tree and names the folder.
#[test]
fn an_owner_change_of_a_folder_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-folder-owner");
    let folder: PathBuf = clone.join("dir");
    let facts: Vec<u8> = folder_facts_with_another_owner(folder.as_path());
    let refused = compared_with_changed_facts(fresh.as_path(), clone.as_path(), b"dir", facts)
        .expect_err("the folder's owner differs");
    assert!(refused.contains("dir"), "{refused}");
    remove(root.as_path());
}

/// A changed group of a folder keeps the tree and names the folder.
#[test]
fn a_group_change_of_a_folder_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-folder-group");
    let nonce = RequestNonce::fresh().expect("nonce");
    let folder: PathBuf = clone.join("dir");
    let outcome = match another_group() {
        Some(other) => {
            let original: libc::gid_t = std::fs::symlink_metadata(folder.as_path())
                .expect("the folder metadata")
                .gid();
            let path: CString = bytes_path(folder.as_path());
            // SAFETY: `path` is NUL-terminated and outlives the call; `uid_t::MAX` leaves the owner unchanged.
            let changed: libc::c_int =
                unsafe { libc::chown(path.as_ptr(), libc::uid_t::MAX, other) };
            if changed == 0 {
                let outcome = compared(
                    fresh.as_path(),
                    clone.as_path(),
                    root.join("home").as_path(),
                    &nonce,
                );
                // SAFETY: `path` is NUL-terminated and outlives the call; `uid_t::MAX` leaves the owner unchanged.
                let restored: libc::c_int =
                    unsafe { libc::chown(path.as_ptr(), libc::uid_t::MAX, original) };
                assert_eq!(restored, 0, "the control gives the folder its group back");
                outcome
            } else {
                let facts: Vec<u8> = folder_facts_with_another_group(folder.as_path());
                compared_with_changed_facts(fresh.as_path(), clone.as_path(), b"dir", facts)
            }
        }
        None => {
            let facts: Vec<u8> = folder_facts_with_another_group(folder.as_path());
            compared_with_changed_facts(fresh.as_path(), clone.as_path(), b"dir", facts)
        }
    };
    let refused = outcome.expect_err("the folder's group differs");
    assert!(refused.contains("dir"), "{refused}");
    remove(root.as_path());
}

/// A changed extended attribute of a folder keeps the tree and names the folder.
#[test]
fn an_extended_attribute_of_a_folder_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-folder-attribute");
    let nonce = RequestNonce::fresh().expect("nonce");
    let folder: PathBuf = clone.join("dir");
    if !give_user_attribute(folder.as_path()) {
        eprintln!(
            "XATTR CONTROL NOT RUN: an_extended_attribute_of_a_folder_keeps_the_tree (the filesystem took no user attribute)"
        );
        remove(root.as_path());
        return;
    }
    let refused = compared(
        fresh.as_path(),
        clone.as_path(),
        root.join("home").as_path(),
        &nonce,
    )
    .expect_err("the folder's extended attribute differs");
    assert!(refused.contains("dir"), "{refused}");
    remove(root.as_path());
}

/// A changed mode of the root folder keeps the tree and names the root.
#[test]
fn a_mode_change_of_the_root_folder_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-root-mode");
    let nonce = RequestNonce::fresh().expect("nonce");
    give_mode(fresh.as_path(), 0o755);
    give_mode(clone.as_path(), 0o755);
    give_mode(clone.as_path(), 0o700);
    let refused = compared(
        fresh.as_path(),
        clone.as_path(),
        root.join("home").as_path(),
        &nonce,
    )
    .expect_err("the root folder's mode differs");
    assert!(refused.contains(&clone.display().to_string()), "{refused}");
    remove(root.as_path());
}

/// A changed owner of the root folder keeps the tree and names the root.
#[test]
fn an_owner_change_of_the_root_folder_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-root-owner");
    let facts: Vec<u8> = folder_facts_with_another_owner(clone.as_path());
    let refused = compared_with_changed_facts(fresh.as_path(), clone.as_path(), b".", facts)
        .expect_err("the root folder's owner differs");
    assert!(refused.contains(&clone.display().to_string()), "{refused}");
    remove(root.as_path());
}

/// A changed group of the root folder keeps the tree and names the root.
#[test]
fn a_group_change_of_the_root_folder_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-root-group");
    let nonce = RequestNonce::fresh().expect("nonce");
    let outcome = match another_group() {
        Some(other) => {
            let original: libc::gid_t = std::fs::metadata(clone.as_path())
                .expect("the root metadata")
                .gid();
            let path: CString = bytes_path(clone.as_path());
            // SAFETY: `path` is NUL-terminated and outlives the call; `uid_t::MAX` leaves the owner unchanged.
            let changed: libc::c_int =
                unsafe { libc::chown(path.as_ptr(), libc::uid_t::MAX, other) };
            if changed == 0 {
                let outcome = compared(
                    fresh.as_path(),
                    clone.as_path(),
                    root.join("home").as_path(),
                    &nonce,
                );
                // SAFETY: `path` is NUL-terminated and outlives the call; `uid_t::MAX` leaves the owner unchanged.
                let restored: libc::c_int =
                    unsafe { libc::chown(path.as_ptr(), libc::uid_t::MAX, original) };
                assert_eq!(
                    restored, 0,
                    "the control gives the root folder its group back"
                );
                outcome
            } else {
                let facts: Vec<u8> = folder_facts_with_another_group(clone.as_path());
                compared_with_changed_facts(fresh.as_path(), clone.as_path(), b".", facts)
            }
        }
        None => {
            let facts: Vec<u8> = folder_facts_with_another_group(clone.as_path());
            compared_with_changed_facts(fresh.as_path(), clone.as_path(), b".", facts)
        }
    };
    let refused = outcome.expect_err("the root folder's group differs");
    assert!(refused.contains(&clone.display().to_string()), "{refused}");
    remove(root.as_path());
}

/// A changed extended attribute of the root folder keeps the tree and names the root.
#[test]
fn an_extended_attribute_of_the_root_folder_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-root-attribute");
    let nonce = RequestNonce::fresh().expect("nonce");
    if !give_user_attribute(clone.as_path()) {
        eprintln!(
            "XATTR CONTROL NOT RUN: an_extended_attribute_of_the_root_folder_keeps_the_tree (the filesystem took no user attribute)"
        );
        remove(root.as_path());
        return;
    }
    let refused = compared(
        fresh.as_path(),
        clone.as_path(),
        root.join("home").as_path(),
        &nonce,
    )
    .expect_err("the root folder's extended attribute differs");
    assert!(refused.contains(&clone.display().to_string()), "{refused}");
    remove(root.as_path());
}

/// A changed mode of the add's `.claude` folder keeps the tree.
#[test]
fn a_mode_change_of_the_adds_claude_folder_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-claude-mode");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    record_the_adds_claude_folder(home.as_path(), clone.as_path(), &nonce);
    give_mode(clone.join(".claude").as_path(), 0o700);
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("the add's .claude folder changed mode");
    assert!(refused.contains(".claude"), "{refused}");
    remove(root.as_path());
}

/// A changed mode of the add's trash parent keeps the tree.
#[test]
fn a_mode_change_of_the_adds_trash_parent_keeps_the_tree() {
    let (root, fresh, clone) = pair("origin-trash-parent-mode");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    record_the_adds_claude_folder(home.as_path(), clone.as_path(), &nonce);
    std::fs::create_dir(clone.join(".claude/cli-git-trash")).expect("the add's trash parent");
    give_mode(clone.join(".claude/cli-git-trash").as_path(), 0o750);
    // Republish so the record names the mode the add left on both folders.
    publish_left_out_changes(home.as_path(), "topic", &nonce, clone.as_path(), None)
        .expect("left-out record");
    give_mode(clone.join(".claude/cli-git-trash").as_path(), 0o700);
    let refused = compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect_err("the add's trash parent changed mode");
    assert!(refused.contains(".claude/cli-git-trash"), "{refused}");
    remove(root.as_path());
}

/// The add's empty trash folders as the record names them leave the tree unchanged.
#[test]
fn the_adds_empty_trash_folders_with_the_record_kept_are_accepted() {
    let (root, fresh, clone) = pair("origin-add-trash-folders");
    let nonce = RequestNonce::fresh().expect("nonce");
    let home = root.join("home");
    std::fs::create_dir_all(clone.join(".claude/cli-git-trash")).expect("the add's trash folders");
    give_mode(clone.join(".claude").as_path(), 0o755);
    give_mode(clone.join(".claude/cli-git-trash").as_path(), 0o755);
    publish_left_out_changes(home.as_path(), "topic", &nonce, clone.as_path(), None)
        .expect("left-out record");
    compared(fresh.as_path(), clone.as_path(), home.as_path(), &nonce)
        .expect("the add's recorded folders are explained");
    remove(root.as_path());
}

/// A folder time alone,
/// moved by writing and removing an entry or set back by hand,
/// leaves the tree unchanged.
#[test]
fn a_folder_time_change_alone_is_accepted() {
    let (root, fresh, clone) = pair("origin-folder-times");
    let nonce = RequestNonce::fresh().expect("nonce");
    std::fs::write(clone.join("dir/temporary"), b"temporary\n").expect("a temporary file");
    std::fs::remove_file(clone.join("dir/temporary")).expect("the temporary file goes");
    let earlier: SystemTime = SystemTime::now() - Duration::from_secs(60);
    std::fs::File::open(clone.join("dir"))
        .expect("the folder opens")
        .set_modified(earlier)
        .expect("the folder's time moves");
    std::fs::File::open(clone.as_path())
        .expect("the root folder opens")
        .set_modified(earlier)
        .expect("the root folder's time moves");
    compared(
        fresh.as_path(),
        clone.as_path(),
        root.join("home").as_path(),
        &nonce,
    )
    .expect("folder times alone are not a difference");
    remove(root.as_path());
}

/// A folder's own entry and what lies below it are found,
/// and neighbours whose names begin with the folder's name are not,
/// on whichever side of `/` they sort.
#[test]
fn the_entries_below_a_folder_leave_out_neighbours_with_the_same_beginning() {
    let root = fixture("origin-below-a-folder");
    for folder in ["part/inner", "part-two", "part0"] {
        std::fs::create_dir_all(root.join(folder)).expect("a folder");
        std::fs::write(root.join(folder).join("file"), b"file\n").expect("a file");
    }
    std::fs::write(root.join("part!"), b"file\n").expect("a file beside the folder");
    let entries = entries_of(root.as_path()).expect("the tree is walked");
    let mut below: Vec<&[u8]> = Vec::new();
    for (path, _) in folder_and_everything_below(&entries, b"part") {
        below.push(path.as_slice());
    }
    assert_eq!(
        below,
        [
            b"part".as_slice(),
            b"part/inner".as_slice(),
            b"part/inner/file".as_slice()
        ]
    );
    remove(root.as_path());
}

/// What the fill's clean removed,
/// an empty folder among it,
/// is no difference once it is written down;
/// without the record,
/// or with a path of it standing changed,
/// the tree is kept.
#[test]
fn what_the_clean_removed_is_no_difference_once_it_is_written_down() {
    let (root, fresh, clone) = pair("origin-clean-removes");
    std::fs::create_dir(fresh.join(".aws")).expect("the empty folder");
    std::fs::create_dir(fresh.join("untracked")).expect("an untracked folder");
    std::fs::write(fresh.join("untracked/file"), b"untracked\n").expect("its file");
    // Sorts between `untracked` and what stands below it, and was not removed.
    std::fs::write(fresh.join("untracked-too"), b"stays\n").expect("a neighbour");
    std::fs::hard_link(fresh.join("untracked-too"), clone.join("untracked-too"))
        .expect("the neighbour in the clone");
    let home: PathBuf = root.join("home");
    let nonce: RequestNonce = RequestNonce::fresh().expect("a nonce");
    let undescribed: String = compare_a_clone_with_a_fresh_copy(
        clone.as_path(),
        fresh.as_path(),
        home.as_path(),
        "topic",
        &nonce,
    )
    .expect_err("nothing says the wrapper removed them");
    assert!(undescribed.contains(".aws"), "{undescribed}");
    publish_clean_removes(
        home.as_path(),
        "topic",
        &nonce,
        &[b".aws".to_vec(), b"untracked".to_vec()],
    )
    .expect("the record writes");
    // A resumed fill finds nothing left to clean and keeps the earlier list.
    publish_clean_removes(home.as_path(), "topic", &nonce, &[]).expect("the record writes again");
    compare_a_clone_with_a_fresh_copy(
        clone.as_path(),
        fresh.as_path(),
        home.as_path(),
        "topic",
        &nonce,
    )
    .expect("what the clean removed is no difference");
    std::fs::write(clone.join(".aws"), b"a person's\n").expect("a file at a removed path");
    let changed: String = compare_a_clone_with_a_fresh_copy(
        clone.as_path(),
        fresh.as_path(),
        home.as_path(),
        "topic",
        &nonce,
    )
    .expect_err("a path that stands again is compared");
    assert!(changed.contains(".aws"), "{changed}");
    std::fs::remove_file(clone.join(".aws")).expect("the person's file goes");
    std::fs::remove_file(clone.join("untracked-too")).expect("a person removes the neighbour");
    let missed: String = compare_a_clone_with_a_fresh_copy(
        clone.as_path(),
        fresh.as_path(),
        home.as_path(),
        "topic",
        &nonce,
    )
    .expect_err("a path the clean did not name");
    assert!(missed.contains("untracked-too"), "{missed}");
    remove(root.as_path());
}
