//! Controls for the settle's tree digest:
//! a write into a tree changes it,
//! a file added and then removed restores it,
//! and the kept-tree refusal names the slot,
//! the clone,
//! the snapshot and both ways out.

use super::{
    digest_of_the_tree,
    the_tree_is_kept_line,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// The directories in a queued sibling list have not yet been opened.
/// If a new folder takes an old one's name,
/// refuse to describe its contents.
#[test]
fn a_queued_directory_cannot_be_replaced_at_the_same_name() {
    use std::os::unix::fs::MetadataExt as _;
    let root = fixture("proof-changed-directory");
    let relative = std::path::Path::new("child");
    let child = root.join(relative);
    std::fs::create_dir_all(&child).expect("the original folder");
    let seen = std::fs::metadata(&child).expect("the original identity");
    let expected = (seen.dev(), seen.ino());
    let held = std::fs::File::open(&child).expect("the original opens");
    super::check_queued_directory(&held, expected, &root, relative).expect("same folder");
    std::fs::rename(&child, root.join("moved")).expect("keep the original live");
    std::fs::create_dir(&child).expect("a new folder at its name");
    let other = std::fs::File::open(&child).expect("the replacement opens");
    let refusal = super::check_queued_directory(&other, expected, &root, relative)
        .expect_err("a replacement must stop the scan");
    assert!(refusal.contains(&child.display().to_string()), "{refusal}");
    remove(&root);
}

/// A stored proof from the eager walk lists sorted names in the parent first,
/// then opens the last sibling first.
/// Independent paths expose missing separators and stale suffixes in the reused buffer.
#[test]
fn the_digest_keeps_the_order_and_paths_of_existing_rollback_records() {
    use sha2::Digest as _;
    let root = fixture("proof-entry-order");
    for child in ["longer", "z"] {
        let folder = root.join(child);
        std::fs::create_dir_all(&folder).expect("a sibling");
        std::fs::write(folder.join("note"), child).expect("the sibling's file");
    }
    let mut expected = sha2::Sha256::new();
    for entry in ["longer", "z", "z/note", "longer/note"] {
        let path = std::path::Path::new(entry);
        let parent = root.join(path.parent().expect("the parent"));
        let folder = std::fs::File::open(parent).expect("the parent opens");
        let name = path.file_name().expect("a name").to_os_string();
        let metadata = std::fs::symlink_metadata(root.join(path)).expect("the entry");
        let mut encoded = Vec::new();
        super::add_entry(
            &mut encoded,
            path,
            &folder,
            &name,
            &metadata,
            super::super::add_proof_tree_entry::FolderFacts::RollbackRecord,
        )
        .expect("the entry reads");
        expected.update(&encoded);
    }
    assert_eq!(
        digest_of_the_tree(&root).expect("the queued walk"),
        super::hexadecimal(super::sha256_digest(expected))
    );
    remove(&root);
}

/// A checkout can have more sibling folders than the process can hold open.
/// Lower the limit only in this control's child and compare the entire proof
/// with the one the same fixture produced before the limit changed.
#[test]
fn a_wide_tree_needs_descriptors_for_its_depth_and_not_its_width() {
    use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::{
        child_directory,
        leave_free,
        open_descriptors,
        restore_limit,
        set_soft_limit,
        started_this_test_in_a_child,
    };
    let Some(root) = child_directory() else {
        started_this_test_in_a_child(
            module_path!(),
            "a_wide_tree_needs_descriptors_for_its_depth_and_not_its_width",
            Some(fixture("proof-wide").as_path()),
        );
        return;
    };
    // Root, child, grandchild, directory listing and a spare handle for reading an entry.
    const ROOM: usize = 5;
    for sibling in 0..=ROOM {
        let folder = root.join(sibling.to_string()).join("nested");
        std::fs::create_dir_all(&folder).expect("a sibling with a nested directory");
        std::fs::write(folder.join("note"), b"kept").expect("a file in the nested directory");
    }
    let expected = digest_of_the_tree(&root).expect("the entire checkout with ample room");
    let limit = u64::try_from(open_descriptors() + ROOM).expect("a descriptor limit");
    let before = set_soft_limit(limit);
    let filled = leave_free(ROOM);
    let limited = digest_of_the_tree(&root);
    drop(filled);
    restore_limit(before);
    assert_eq!(
        limited.expect("the same proof under a small limit"),
        expected
    );
    remove(&root);
}

#[test]
fn a_write_changes_the_tree_digest_and_adding_then_removing_a_file_restores_it() {
    let root: PathBuf = fixture("proof-tree-digest");
    std::fs::create_dir_all(root.join("nested")).expect("the nested folder");
    std::fs::write(root.join("plain.txt"), b"plain\n").expect("the tracked file");
    let baseline: String = digest_of_the_tree(root.as_path()).expect("the tree digests");
    std::fs::write(root.join("extra.txt"), b"written by a person\n").expect("the added file");
    let added: String = digest_of_the_tree(root.as_path()).expect("the changed tree digests");
    assert_ne!(added, baseline, "a file added changes the tree's digest");
    std::fs::remove_file(root.join("extra.txt")).expect("the added file goes");
    let restored: String = digest_of_the_tree(root.as_path()).expect("the restored tree digests");
    assert_eq!(
        restored, baseline,
        "a file added and removed leaves the add's own tree"
    );
    std::thread::sleep(std::time::Duration::from_millis(5));
    std::fs::write(root.join("nested").join("plain.txt"), b"changed\n").expect("a written file");
    let written: String = digest_of_the_tree(root.as_path()).expect("the changed tree digests");
    assert_ne!(written, baseline, "a write changes the tree's digest");
    remove(root.as_path());
}

#[test]
fn a_copied_index_refresh_is_not_a_worktree_change_but_git_files_and_worktree_edits_are() {
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
    use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_bytes::HEADER;
    use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1;

    let root: PathBuf = fixture("proof-tree-index-refresh");
    std::fs::create_dir_all(&root).expect("the cloned folder");
    git(&root, &["init", "--quiet", "--object-format=sha1"]);
    std::fs::write(root.join("plain.txt"), b"plain\n").expect("the worktree file");
    git(&root, &["add", "--", "plain.txt"]);
    let path = root.join(".git/index");
    let bytes = std::fs::read(&path).expect("the index Git wrote");
    // Prepare the index with a staged mode change before taking the baseline.
    // Only the index changes during the comparison, even if Git wrote other files.
    git(&root, &["update-index", "--chmod=+x", "--", "plain.txt"]);
    let staged = std::fs::read(&path).expect("the index with an executable entry");
    assert_ne!(staged, bytes);
    std::fs::write(&path, &bytes).expect("restore the original entry");
    let baseline: String = digest_of_the_tree(root.as_path()).expect("the tree digests");
    // Preserve the staged object and change only the first entry's cached ctime.
    let trailer = bytes.len() - sha1(&[]).len();
    let mut refreshed = bytes[..trailer].to_vec();
    refreshed[HEADER] ^= 1;
    refreshed.extend_from_slice(&sha1(&refreshed));
    std::fs::write(&path, &refreshed).expect("the refreshed index");
    let after_index: String = digest_of_the_tree(root.as_path()).expect("the tree digests");
    assert_eq!(
        after_index, baseline,
        "Git's statistic refresh of the copied index is not a worktree change"
    );
    // Git can stage an executable-bit change without creating objects or editing any file.
    std::fs::write(&path, staged).expect("change only the staged mode");
    assert_ne!(
        digest_of_the_tree(&root).expect("the staged change"),
        baseline,
        "the only record of a staged mode change must survive"
    );
    std::fs::write(&path, b"not a valid index").expect("an unexpected replacement");
    assert_ne!(
        digest_of_the_tree(&root).expect("the unreadable index format"),
        baseline,
        "an unknown file cannot stand in for the index"
    );
    std::fs::write(&path, bytes).expect("put the original index back");
    let topic_ref: PathBuf = root.join(".git").join("refs").join("heads").join("topic");
    std::fs::write(
        topic_ref.as_path(),
        b"0123456789012345678901234567890123456789\n",
    )
    .expect("a ref in the copied administration");
    let after_ref: String = digest_of_the_tree(root.as_path()).expect("the tree digests");
    assert_ne!(
        after_ref, baseline,
        "a ref written in the copied administration still changes the tree digest"
    );
    std::fs::remove_file(topic_ref.as_path()).expect("the ref goes");
    assert_eq!(
        digest_of_the_tree(root.as_path()).expect("the restored tree digests"),
        baseline,
        "removing the ref restores the digest"
    );
    std::fs::write(
        root.join("plain.txt"),
        b"a person's changed worktree file\n",
    )
    .expect("the person's edit");
    let after_worktree: String = digest_of_the_tree(root.as_path()).expect("the tree digests");
    assert_ne!(
        after_worktree, baseline,
        "a person's edit in the worktree still changes the tree digest"
    );
    remove(root.as_path());
}

#[test]
fn the_kept_tree_refusal_names_the_slot_the_clone_the_snapshot_and_both_ways_out() {
    let slot: &str = "topic";
    let line: String = the_tree_is_kept_line(
        slot,
        PathBuf::from("/checkout/.claude/worktrees/topic").as_path(),
        "tank/clones/topic",
        "tank/checkout@git-worktree-clone-origin-0123456789abcdef0123456789abcdef",
        "the tree digest differs",
    );
    assert!(line.contains("/checkout/.claude/worktrees/topic"), "{line}");
    assert!(line.contains("tank/clones/topic"), "{line}");
    assert!(line.contains("tank/checkout@"), "{line}");
    assert!(line.contains("are kept"), "{line}");
    assert!(line.contains("cannot prove"), "{line}");
    assert!(line.contains("interrupted"), "{line}");
    assert!(!line.contains("holds a tree the refused add did not put there"));
    assert!(
        line.contains(&format!("run the add again at `{slot}`")),
        "{line}"
    );
    assert!(line.contains("modification time and change time"), "{line}");
    assert!(
        line.contains(&format!("git worktree remove --force -- {slot}")),
        "{line}"
    );
}

/// A legacy record stores the entire tree together.
/// A mount record also stores a separate proof for descendants of the copied top-level Git directory.
/// Encode the previous format directly so the new encoder cannot mask a change on both sides.
#[test]
fn legacy_and_split_proofs_preserve_the_existing_field_order() {
    use sha2::Digest as _;
    use std::os::unix::ffi::OsStrExt as _;
    use std::os::unix::fs::MetadataExt as _;

    let root = fixture("proof-field-order");
    let admin = root.join(".git");
    std::fs::create_dir(&admin).expect("copied administration folder");
    std::fs::write(admin.join("HEAD"), b"ref: refs/heads/sample\n").expect("copied branch name");
    std::os::unix::fs::symlink("../missing", admin.join("symbolic"))
        .expect("dangling relative target");
    let file = root.join("run");
    std::fs::write(&file, b"sample").expect("working bytes");
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).expect("executable");

    let mut whole = sha2::Sha256::new();
    let mut working = sha2::Sha256::new();
    let mut copied = sha2::Sha256::new();
    // Sorted siblings come before children. Only the descendants belong in the copied part.
    for (path, tag, in_copy) in [
        (
            ".git",
            super::super::add_proof_tree_entry::DIRECTORY_TAG,
            false,
        ),
        (
            "run",
            super::super::add_proof_tree_entry::REGULAR_TAG,
            false,
        ),
        (
            ".git/HEAD",
            super::super::add_proof_tree_entry::REGULAR_TAG,
            true,
        ),
        (
            ".git/symbolic",
            super::super::add_proof_tree_entry::LINK_TAG,
            true,
        ),
    ] {
        let entry = root.join(path);
        let metadata = std::fs::symlink_metadata(&entry).expect("recorded entry");
        let mut prior = Vec::new();
        prior.extend_from_slice(&(path.len() as u64).to_le_bytes());
        prior.extend_from_slice(path.as_bytes());
        prior.push(tag);
        if !metadata.is_dir() {
            prior.extend_from_slice(&metadata.len().to_le_bytes());
            prior.extend_from_slice(&metadata.mtime().to_le_bytes());
            prior.extend_from_slice(&metadata.mtime_nsec().to_le_bytes());
            prior.extend_from_slice(&metadata.ctime().to_le_bytes());
            prior.extend_from_slice(&metadata.ctime_nsec().to_le_bytes());
            prior.push(u8::from(metadata.mode() & 0o100 != 0));
        }
        if metadata.is_symlink() {
            let target = std::fs::read_link(entry).expect("link bytes");
            let bytes = target.as_os_str().as_bytes();
            prior.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
            prior.extend_from_slice(bytes);
        }
        whole.update(&prior);
        if in_copy {
            copied.update(&prior);
        } else {
            working.update(&prior);
        }
    }
    let old = super::hexadecimal(super::sha256_digest(whole));
    let files = super::hexadecimal(super::sha256_digest(working));
    let git = super::hexadecimal(super::sha256_digest(copied));
    let split = format!("{}{}:{files}", super::SPLIT_TREE, git);
    assert_eq!(
        super::digest_for_rollback(&root, &old).expect("legacy"),
        old
    );
    assert_eq!(
        super::digest_for_rollback(&root, &split).expect("split"),
        split
    );
    remove(&root);
}

/// A refused or missing name must leave the next lookup anchored to the original folder.
/// A dangling symlink is itself evidence and must not be followed.
#[test]
fn one_failed_lookup_leaves_the_held_directory_ready_for_its_siblings() {
    use std::ffi::OsStr;
    use std::io::ErrorKind;
    let root = fixture("metadata-siblings");
    let held = std::fs::File::open(&root).expect("hold the parent");
    std::os::unix::fs::symlink("../outside", root.join("link")).expect("link");
    let mut siblings = super::SiblingMetadata::new(&held);
    for name in ["..", "/absolute", "part/file"] {
        let refusal = siblings
            .read(OsStr::new(name))
            .expect_err("one component only");
        assert_eq!(refusal.kind(), ErrorKind::InvalidInput);
    }
    let missing = siblings
        .read(OsStr::new("missing"))
        .expect_err("the file is absent");
    assert_eq!(missing.kind(), ErrorKind::NotFound);
    let link = siblings.read(OsStr::new("link")).expect("the last file");
    assert!(link.is_symlink());
    remove(&root);
}

/// A legacy digest record of the same add stands and continues on the old path.
#[test]
fn a_legacy_mount_record_stands_when_the_new_mount_record_runs() {
    use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::{
        FillTreeProof,
        publish_fill_tree,
        read_fill_tree_proof,
    };
    let root: PathBuf = fixture("legacy-mount-record-stands");
    let home = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let nonce = crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce::fresh().expect("nonce");
    publish_fill_tree(home.as_path(), "topic", &nonce, "abc123").expect("a legacy record");
    super::record_the_origin_mount(home.as_path(), "topic", &nonce, "tank/checkout@origin")
        .expect("the legacy record of the same add stands");
    let proof = read_fill_tree_proof(home.as_path(), "topic", &nonce)
        .expect("proof reads")
        .expect("proof stands");
    assert_eq!(proof, FillTreeProof::Legacy(String::from("abc123")));
    remove(root.as_path());
}

/// Recording the mounted clone names the origin snapshot and walks nothing.
#[test]
fn the_origin_mount_record_names_the_snapshot_and_refuses_another() {
    use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::{
        FillTreeProof,
        read_fill_tree_proof,
    };
    let root: PathBuf = fixture("origin-mount-record");
    let home = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let nonce = crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce::fresh().expect("nonce");
    super::record_the_origin_mount(home.as_path(), "topic", &nonce, "tank/checkout@origin")
        .expect("the mount proof is written");
    super::record_the_origin_mount(home.as_path(), "topic", &nonce, "tank/checkout@origin")
        .expect("the same mount proof is accepted again");
    let proof = read_fill_tree_proof(home.as_path(), "topic", &nonce)
        .expect("proof reads")
        .expect("proof stands");
    assert_eq!(
        proof,
        FillTreeProof::OriginSnapshot(String::from("tank/checkout@origin"))
    );
    let refused =
        super::record_the_origin_mount(home.as_path(), "topic", &nonce, "tank/checkout@other")
            .expect_err("another snapshot cannot replace the mount proof");
    assert!(refused.contains("another mount proof"), "{refused}");
    remove(root.as_path());
}
