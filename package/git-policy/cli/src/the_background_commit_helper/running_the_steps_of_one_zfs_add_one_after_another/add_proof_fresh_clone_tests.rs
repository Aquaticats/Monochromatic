//! Controls for the fresh clone proof's own steps without a pool.

/// A sync of a folder that cannot be opened is refused,
/// so the caller keeps the tree.
#[test]
fn a_folder_that_cannot_be_opened_fails_its_sync() {
    let missing = std::path::Path::new("/nonexistent-clone-folder-for-sync");
    let refused = super::sync_the_folder(missing).expect_err("a missing folder cannot be synced");
    assert!(refused.contains("cannot be opened for its sync"), "{refused}");
}

/// A missing mount record of this add uses the binding's origin snapshot and always compares.
/// A damaged record refuses,
/// and another snapshot refuses when checked against the binding.
#[test]
fn a_missing_mount_record_compares_with_the_bindings_origin_snapshot() {
    use super::{
        fill_proof_for_settle,
        proof_names_the_adds_origin,
    };
    use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::{
        FillTreeProof,
        fill_tree_name,
        publish_origin_proof,
    };
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
    use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
        fixture,
        remove,
    };
    let root = fixture("fill-proof-missing-record");
    let home = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("record home");
    let slot = root.join("topic");
    let registration = home.join("worktrees/topic");
    std::fs::create_dir_all(slot.as_path()).expect("slot");
    std::fs::create_dir_all(registration.as_path()).expect("registration");
    let record = record_naming(
        Phase::Mounted,
        slot.as_path(),
        registration.as_path(),
        Some(b"gitdir: fixture\n".to_vec()),
    );
    let missing = fill_proof_for_settle(home.as_path(), "topic", &record)
        .expect("a missing record falls back to the binding");
    assert_eq!(
        missing.proof,
        FillTreeProof::OriginSnapshot(record.origin_snapshot.clone())
    );
    assert!(missing.compare_always, "a missing record must compare against the origin snapshot");
    proof_names_the_adds_origin(&missing.proof, &record).expect("the binding names the origin");
    let path = home.join(fill_tree_name("topic"));
    std::fs::write(path.as_path(), b"not a record line\n").expect("damaged record");
    let damaged = fill_proof_for_settle(home.as_path(), "topic", &record)
        .expect_err("a damaged record keeps the tree");
    assert!(damaged.contains("without `=`"), "{damaged}");
    publish_origin_proof(home.as_path(), "topic", &record.nonce, "tank/checkout@other")
        .expect("another snapshot proof");
    let another = fill_proof_for_settle(home.as_path(), "topic", &record)
        .expect("a readable record is selected");
    assert_eq!(another.proof, FillTreeProof::OriginSnapshot(String::from("tank/checkout@other")));
    assert!(!another.compare_always);
    let refused = proof_names_the_adds_origin(&another.proof, &record)
        .expect_err("another snapshot keeps the tree");
    assert!(refused.contains("another origin snapshot"), "{refused}");
    publish_origin_proof(
        home.as_path(),
        "topic",
        &record.nonce,
        record.origin_snapshot.as_str(),
    )
    .expect("the binding's snapshot proof");
    let matching = fill_proof_for_settle(home.as_path(), "topic", &record)
        .expect("a matching record is selected");
    assert_eq!(
        matching.proof,
        FillTreeProof::OriginSnapshot(record.origin_snapshot.clone())
    );
    assert!(!matching.compare_always);
    proof_names_the_adds_origin(&matching.proof, &record).expect("the matching snapshot stands");
    remove(root.as_path());
}

/// A failed cleanup beside a comparison difference puts both sentences in the answer,
/// and a failed cleanup beside an accepted comparison names the cleanup.
#[test]
fn a_cleanup_failure_is_named_beside_the_comparison_difference() {
    let differs: String = String::from("the tree differs from the fresh copy: plain.txt differs");
    let cleanup: String = String::from("the dataset is busy");
    let both = super::the_comparison_and_its_cleanup(
        Err(differs.clone()),
        Err(cleanup.clone()),
    )
    .expect_err("a difference keeps the tree");
    assert!(both.contains(differs.as_str()), "{both}");
    assert!(both.contains(cleanup.as_str()), "{both}");
    assert!(both.contains("could not be removed after the comparison"), "{both}");
    let only_difference = super::the_comparison_and_its_cleanup(Err(differs.clone()), Ok(()))
        .expect_err("a difference keeps the tree");
    assert_eq!(only_difference, differs);
    let only_cleanup = super::the_comparison_and_its_cleanup(Ok(()), Err(cleanup.clone()))
        .expect_err("a cleanup failure keeps the tree");
    assert!(only_cleanup.contains(cleanup.as_str()), "{only_cleanup}");
    assert!(only_cleanup.contains("could not be removed after the comparison"), "{only_cleanup}");
    super::the_comparison_and_its_cleanup(Ok(()), Ok(())).expect("both accepted");
}
