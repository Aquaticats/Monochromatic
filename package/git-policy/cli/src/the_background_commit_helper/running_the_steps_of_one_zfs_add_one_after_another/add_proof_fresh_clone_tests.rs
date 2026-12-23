//! Controls for the fresh clone proof's own steps without a pool.

/// A sync of a folder that cannot be opened is refused,
/// so the caller keeps the tree.
#[test]
fn a_folder_that_cannot_be_opened_fails_its_sync() {
    let missing = std::path::Path::new("/nonexistent-clone-folder-for-sync");
    let refused = super::sync_the_folder(missing).expect_err("a missing folder cannot be synced");
    assert!(refused.contains("cannot be opened for its sync"), "{refused}");
}
