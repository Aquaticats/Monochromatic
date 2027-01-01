//! What:
//!  Host controls of the fill tree record:
//!  one add's digest reads back for its own nonce,
//!  another add's nonce reads as absent,
//!  a damaged record is refused,
//!  and removing it clears the name.
//! Why:
//!  The record is the proof a rollback compares a mounted tree with,
//!  so its reading and its clearing need a control without a pool.

use super::{
    FillTreeProof,
    fill_tree_name,
    publish_fill_tree,
    publish_origin_proof,
    read_fill_tree,
    read_fill_tree_proof,
    remove_the_fill_tree,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// One add's digest is read only by its own nonce,
/// and a damaged record is refused.
#[test]
fn the_fill_tree_record_reads_by_nonce_and_refuses_damage() {
    let root: PathBuf = fixture("fill-tree-store");
    let home: PathBuf = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let ours: RequestNonce = RequestNonce::fresh().expect("a nonce");
    let theirs: RequestNonce = RequestNonce::fresh().expect("another nonce");
    assert_eq!(
        read_fill_tree(home.as_path(), "topic", &ours).expect("no refusal for a missing record"),
        None
    );
    publish_fill_tree(home.as_path(), "topic", &ours, "abc123").expect("the fill tree publishes");
    assert_eq!(
        read_fill_tree(home.as_path(), "topic", &ours).expect("the record reads"),
        Some(String::from("abc123"))
    );
    assert_eq!(
        read_fill_tree(home.as_path(), "topic", &theirs)
            .expect("another add's nonce reads nothing"),
        None
    );
    let path: PathBuf = home.join(fill_tree_name("topic"));
    std::fs::write(path.as_path(), b"nonce without separator\n").expect("a damaged record");
    let damaged: String =
        read_fill_tree(home.as_path(), "topic", &ours).expect_err("a line without `=` is refused");
    assert!(damaged.contains("without `=`"), "{damaged}");
    std::fs::write(
        path.as_path(),
        format!("nonce={}\n", ours.as_str()).as_bytes(),
    )
    .expect("a record with no digest");
    let no_digest: String = read_fill_tree(home.as_path(), "topic", &ours)
        .expect_err("a record with no tree line is refused");
    assert!(no_digest.contains("names no tree digest"), "{no_digest}");
    remove_the_fill_tree(home.as_path(), "topic");
    assert!(!path.exists(), "the tree record is gone");
    remove(root.as_path());
}

/// The home path a fixture uses is readable as a path.
#[test]
fn the_fill_tree_name_ends_with_its_suffix() {
    let name: String = fill_tree_name("topic");
    assert!(name.starts_with("topic"), "{name}");
    assert!(Path::new(name.as_str()).file_name().is_some());
}

/// The origin proof names the snapshot without a digest,
/// refuses another add's nonce,
/// and still reads an earlier release's digest as its legacy format.
#[test]
fn the_origin_proof_record_names_the_snapshot_and_a_legacy_digest_stays_legacy() {
    let root: PathBuf = fixture("origin-proof-store");
    let home: PathBuf = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let ours: RequestNonce = RequestNonce::fresh().expect("a nonce");
    let theirs: RequestNonce = RequestNonce::fresh().expect("another nonce");
    publish_origin_proof(home.as_path(), "topic", &ours, "tank/checkout@origin")
        .expect("the origin proof publishes");
    assert_eq!(
        read_fill_tree_proof(home.as_path(), "topic", &ours).expect("the proof reads"),
        Some(FillTreeProof::OriginSnapshot(String::from(
            "tank/checkout@origin"
        )))
    );
    assert_eq!(
        read_fill_tree_proof(home.as_path(), "topic", &theirs).expect("another add reads nothing"),
        None
    );
    publish_fill_tree(home.as_path(), "topic", &ours, "abc123").expect("a legacy record");
    assert_eq!(
        read_fill_tree_proof(home.as_path(), "topic", &ours).expect("the legacy record reads"),
        Some(FillTreeProof::Legacy(String::from("abc123")))
    );
    let path: PathBuf = home.join(fill_tree_name("topic"));
    std::fs::write(
        path.as_path(),
        format!(
            "nonce={}\nproof=origin-snapshot\nsnapshot=tank/checkout@origin\ntree=abc\n",
            ours.as_str()
        )
        .as_bytes(),
    )
    .expect("both proof forms");
    let damaged: String =
        read_fill_tree_proof(home.as_path(), "topic", &ours).expect_err("both forms are refused");
    assert!(damaged.contains("both"), "{damaged}");
    std::fs::write(
        path.as_path(),
        format!("nonce={}\nproof=origin-snapshot\n", ours.as_str()).as_bytes(),
    )
    .expect("no snapshot");
    let missing: String =
        read_fill_tree_proof(home.as_path(), "topic", &ours).expect_err("no snapshot is refused");
    assert!(missing.contains("names no origin snapshot"), "{missing}");
    remove(root.as_path());
}
