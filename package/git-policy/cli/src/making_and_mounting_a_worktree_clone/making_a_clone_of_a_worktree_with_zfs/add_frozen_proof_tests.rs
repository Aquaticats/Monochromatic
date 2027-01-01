//! Controls for the frozen proof:
//!  the unchanged tree passes,
//!  a tracked write,
//!  an index write,
//!  and a path that came back are each refused with the path and the field named.

use super::{
    prove_the_clone,
    prove_the_clone_with_workers,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::{
    Capture,
    CaptureInput,
    CapturedDigest,
    capture_the_source,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::path::PathBuf;

/// A committed repository with one plain file and one tracked-then-deleted file.
fn a_repository(name: &str) -> PathBuf {
    let root: PathBuf = fixture(name);
    git(
        root.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(root.join("plain.txt"), b"plain\n").expect("the file");
    std::fs::write(root.join("gone.txt"), b"gone\n").expect("the tracked file");
    git(root.as_path(), &["add", "."]);
    git(
        root.as_path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "one",
        ],
    );
    std::fs::remove_file(root.join("gone.txt")).expect("the tracked file is deleted");
    return root;
}

/// The capture of one fixture.
fn capture_of(root: &std::path::Path) -> Capture {
    let index: Vec<u8> = std::fs::read(root.join(".git").join("index")).expect("the index");
    let metadata: std::fs::Metadata =
        std::fs::metadata(root.join(".git").join("index")).expect("the metadata");
    let nonce: RequestNonce = RequestNonce::fresh().expect("a nonce");
    let input: CaptureInput<'_> = CaptureInput {
        source_root: root,
        repository: &root.join(".git"),
        index_bytes: index.as_slice(),
        index_mtime: (
            std::os::unix::fs::MetadataExt::mtime(&metadata),
            std::os::unix::fs::MetadataExt::mtime_nsec(&metadata) as u32,
        ),
        hash_length: 20,
        nonce: &nonce,
        head: String::from("1111111111111111111111111111111111111111"),
        source_head: String::from("1111111111111111111111111111111111111111"),
        checkout_guid: DatasetGuid::parse("7").expect("the guid"),
    };
    return capture_the_source(&input).expect("the capture is taken");
}

#[test]
fn the_unchanged_tree_passes() {
    let root: PathBuf = a_repository("proof-unchanged");
    let capture: Capture = capture_of(root.as_path());
    prove_the_clone(&capture, root.as_path())
        .expect("the fixture is the stand-in the capture read");
    remove(root.as_path());
}

#[test]
fn a_tracked_write_between_the_capture_and_the_clone_is_refused() {
    let root: PathBuf = a_repository("proof-written");
    let capture: Capture = capture_of(root.as_path());
    std::fs::write(root.join("plain.txt"), b"written later\n").expect("the control's write");
    let refusal: String =
        prove_the_clone(&capture, root.as_path()).expect_err("a write is refused");
    assert!(
        refusal.contains("plain.txt differs in its size"),
        "{refusal}"
    );
    assert!(refusal.contains("Ways forward:"), "{refusal}");
    remove(root.as_path());
}

#[test]
fn a_folder_the_clone_lost_is_refused_as_a_difference() {
    let root: PathBuf = a_repository("proof-lost-folder");
    std::fs::create_dir(root.join("folder")).expect("the folder");
    std::fs::write(root.join("folder").join("inner.txt"), b"inner\n").expect("the inner file");
    git(root.as_path(), &["add", "folder"]);
    let capture: Capture = capture_of(root.as_path());
    std::fs::remove_dir_all(root.join("folder")).expect("the folder goes");
    let refusal: String =
        prove_the_clone(&capture, root.as_path()).expect_err("a lost folder is refused");
    assert!(
        refusal.contains("folder/inner.txt differs in its kind"),
        "{refusal}"
    );
    remove(root.as_path());
}

#[test]
fn an_index_written_between_the_capture_and_the_clone_is_refused() {
    let root: PathBuf = a_repository("proof-indexed");
    let capture: Capture = capture_of(root.as_path());
    git(root.as_path(), &["add", "-A"]);
    let refusal: String =
        prove_the_clone(&capture, root.as_path()).expect_err("an index write is refused first");
    assert!(
        refusal.contains("copied index differs in its length"),
        "{refusal}"
    );
    remove(root.as_path());
}

#[test]
fn a_copied_index_longer_than_the_capture_is_refused_as_a_difference() {
    let root: PathBuf = a_repository("proof-index-longer");
    let capture: Capture = capture_of(root.as_path());
    std::fs::write(
        root.join("another-plain-file-with-a-long-name.txt"),
        b"a longer index entry than the capture recorded\n",
    )
    .expect("the new tracked file");
    git(
        root.as_path(),
        &["add", "--", "another-plain-file-with-a-long-name.txt"],
    );
    let refusal: String =
        prove_the_clone(&capture, root.as_path()).expect_err("a longer index is refused");
    assert!(
        refusal.contains("copied index differs in its length"),
        "a legitimate index change names the differing index: {refusal}"
    );
    assert!(
        !refusal.contains("TooLarge"),
        "a changed index is not refused as an unreadable file: {refusal}"
    );
    assert!(
        refusal.contains("the clone holds"),
        "the refusal names the clone's own length: {refusal}"
    );
    remove(root.as_path());
}

#[test]
fn a_digested_path_whose_bytes_differ_is_refused_and_the_unchanged_one_passes() {
    let root: PathBuf = a_repository("proof-digested");
    let mut capture: Capture = capture_of(root.as_path());
    // The control gives the capture a digest its file cannot have, so the guard
    // is what the assertion meets rather than a write that D2 would catch first.
    capture.digests = vec![
        crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::CapturedDigest {
            path: b"plain.txt".to_vec(),
            digest: [0; 32],
        },
    ];
    let refusal: String =
        prove_the_clone(&capture, root.as_path()).expect_err("the bytes are not the capture's");
    assert!(
        refusal.contains("plain.txt differs in its content"),
        "{refusal}"
    );
    assert!(refusal.contains("SHA-256"), "{refusal}");
    assert!(refusal.contains("Ways forward:"), "{refusal}");
    let mut unchanged: Capture = capture_of(root.as_path());
    let bytes: Vec<u8> = std::fs::read(root.join("plain.txt")).expect("the file");
    unchanged.digests = vec![
        crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::CapturedDigest {
            path: b"plain.txt".to_vec(),
            digest: crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(bytes.as_slice()),
        },
    ];
    prove_the_clone(&unchanged, root.as_path())
        .expect("a digest the file's own bytes answer passes");
    remove(root.as_path());
}

#[test]
fn a_digested_link_is_compared_through_its_target_bytes() {
    let root: PathBuf = fixture("proof-digested-link");
    git(
        root.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::os::unix::fs::symlink("plain.txt", root.join("link")).expect("the link");
    std::fs::write(root.join("plain.txt"), b"plain\n").expect("the file");
    git(root.as_path(), &["add", "."]);
    git(
        root.as_path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "one",
        ],
    );
    let mut capture: Capture = capture_of(root.as_path());
    let real: [u8; 32] = crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(b"plain.txt");
    capture.digests = vec![
        crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::CapturedDigest {
            path: b"link".to_vec(),
            digest: real,
        },
    ];
    prove_the_clone(&capture, root.as_path()).expect("a link's digest is its target's bytes");
    capture.digests = vec![
        crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::CapturedDigest {
            path: b"link".to_vec(),
            digest: crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(b"other.txt"),
        },
    ];
    let refusal: String =
        prove_the_clone(&capture, root.as_path()).expect_err("another target is refused");
    assert!(refusal.contains("link differs in its content"), "{refusal}");
    remove(root.as_path());
}

#[test]
fn a_path_the_capture_recorded_absent_and_the_clone_holds_is_refused() {
    let root: PathBuf = a_repository("proof-came-back");
    let capture: Capture = capture_of(root.as_path());
    std::fs::write(root.join("gone.txt"), b"back\n").expect("the control brings the path back");
    let refusal: String =
        prove_the_clone(&capture, root.as_path()).expect_err("a returned path is refused");
    assert!(
        refusal.contains("gone.txt differs in its kind"),
        "{refusal}"
    );
    remove(root.as_path());
}

#[test]
fn several_digests_are_each_compared_with_their_own_path() {
    let root: PathBuf = fixture("proof-several-digests");
    git(
        root.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(root.join("plain.txt"), b"plain\n").expect("the first file");
    std::fs::write(root.join("second.txt"), b"second\n").expect("the second file");
    git(root.as_path(), &["add", "."]);
    git(
        root.as_path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "one",
        ],
    );
    let mut capture: Capture = capture_of(root.as_path());
    let plain_digest: [u8; 32] = crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(b"plain\n");
    let second_digest: [u8; 32] = crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(b"second\n");
    // The digests stand in the reverse order of the entries,
    // so a lookup by entry position rather than by path compares a file with another path's digest.
    capture.digests = vec![
        CapturedDigest {
            path: b"second.txt".to_vec(),
            digest: second_digest,
        },
        CapturedDigest {
            path: b"plain.txt".to_vec(),
            digest: plain_digest,
        },
    ];
    prove_the_clone(&capture, root.as_path()).expect("each file matches its own digest");
    capture.digests = vec![
        CapturedDigest {
            path: b"second.txt".to_vec(),
            digest: [0; 32],
        },
        CapturedDigest {
            path: b"plain.txt".to_vec(),
            digest: plain_digest,
        },
    ];
    let refusal: String =
        prove_the_clone(&capture, root.as_path()).expect_err("second.txt's digest differs");
    assert!(
        refusal.contains("second.txt differs in its content"),
        "{refusal}"
    );
    assert!(
        !refusal.contains("plain.txt differs"),
        "plain.txt matches its own digest: {refusal}"
    );
    remove(root.as_path());
}

#[test]
fn the_proof_refuses_the_same_path_on_one_worker_and_on_several() {
    let root: PathBuf = a_repository("proof-same-refusal");
    let capture: Capture = capture_of(root.as_path());
    std::fs::write(root.join("plain.txt"), b"written later\n").expect("the control's write");
    let one: String = prove_the_clone_with_workers(&capture, root.as_path(), 1)
        .expect_err("the write is refused");
    let many: String = prove_the_clone_with_workers(&capture, root.as_path(), 4)
        .expect_err("the write is refused");
    assert_eq!(
        one, many,
        "the refusal is the same on one worker and on several"
    );
    remove(root.as_path());
}
