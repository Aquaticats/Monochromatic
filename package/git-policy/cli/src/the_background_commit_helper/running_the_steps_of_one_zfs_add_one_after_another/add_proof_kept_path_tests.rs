//! Controls for the one path that kept a tree:
//!  the record reads back for its own add,
//!  the shortcut keeps while the path still differs with the same facts,
//!  and it never claims a keep once the path changed or another add's record stands.

use super::{
    KeptPathFact,
    kept_path_name,
    kept_path_still_differs,
    kept_tree_shortcut,
    publish_kept_path,
    read_kept_path,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::KEPT_PATH_SUFFIX;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_origin_tree_walk::entry_of_path;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::PathBuf;

/// The facts of one path in a fixture tree,
/// or nothing when the path is absent.
fn facts_of(
    root: &std::path::Path,
    path: &[u8],
) -> Option<Vec<u8>> {
    return entry_of_path(root, path)
        .expect("the path reads")
        .map(|entry| return entry.facts);
}

/// The root folder is a path a kept record can name,
/// and its changed facts stop the shortcut from keeping after the folder changes again.
#[test]
fn a_kept_root_folder_path_reads_its_own_facts() {
    let root: PathBuf = fixture("kept-path-root");
    let home: PathBuf = root.join("home");
    let tree: PathBuf = root.join("tree");
    std::fs::create_dir_all(home.as_path()).expect("home");
    std::fs::create_dir_all(tree.as_path()).expect("tree");
    let nonce: RequestNonce = RequestNonce::fresh().expect("a nonce");
    let kept: KeptPathFact = KeptPathFact {
        path: b".".to_vec(),
        facts: facts_of(tree.as_path(), b"."),
    };
    assert!(kept_path_still_differs(tree.as_path(), &kept).expect("the root reads"));
    publish_kept_path(home.as_path(), "topic", &nonce, &kept).expect("the record is written");
    assert!(kept_tree_shortcut(tree.as_path(), home.as_path(), "topic", &nonce).is_some());
    std::fs::set_permissions(
        tree.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("the root mode changes");
    assert!(
        !kept_path_still_differs(tree.as_path(), &kept).expect("the root reads"),
        "changed root facts are not the same difference"
    );
    remove(root.as_path());
}

/// A record round-trips for its own nonce and refuses another add or damage.
#[test]
fn a_kept_path_record_reads_only_for_its_own_add() {
    let root: PathBuf = fixture("kept-path-record");
    let home: PathBuf = root.join("home");
    let tree: PathBuf = root.join("tree");
    std::fs::create_dir_all(home.as_path()).expect("home");
    std::fs::create_dir_all(tree.as_path()).expect("tree");
    std::fs::write(tree.join("plain.txt"), b"plain\n").expect("file");
    let ours: RequestNonce = RequestNonce::fresh().expect("a nonce");
    let theirs: RequestNonce = RequestNonce::fresh().expect("another nonce");
    assert!(kept_path_name("topic").ends_with(KEPT_PATH_SUFFIX));
    assert!(read_kept_path(home.as_path(), "topic", &ours).is_none());
    let kept: KeptPathFact = KeptPathFact {
        path: b"plain.txt".to_vec(),
        facts: facts_of(tree.as_path(), b"plain.txt"),
    };
    publish_kept_path(home.as_path(), "topic", &ours, &kept).expect("the record is written");
    assert_eq!(read_kept_path(home.as_path(), "topic", &ours), Some(kept));
    assert!(read_kept_path(home.as_path(), "topic", &theirs).is_none());
    let record: PathBuf = home.join(kept_path_name("topic"));
    std::fs::write(record.as_path(), b"damaged\n").expect("damaged record");
    assert!(read_kept_path(home.as_path(), "topic", &ours).is_none());
    remove(root.as_path());
}

/// The shortcut keeps while the recorded path holds the same facts,
/// and yields no keep once the path changes or disappears,
/// so the full proof decides instead.
#[test]
fn the_shortcut_keeps_only_while_the_path_differs_the_same_way() {
    let root: PathBuf = fixture("kept-path-shortcut");
    let home: PathBuf = root.join("home");
    let tree: PathBuf = root.join("tree");
    std::fs::create_dir_all(home.as_path()).expect("home");
    std::fs::create_dir_all(tree.as_path()).expect("tree");
    std::fs::write(tree.join("plain.txt"), b"draft\n").expect("draft");
    let nonce: RequestNonce = RequestNonce::fresh().expect("a nonce");
    let kept: KeptPathFact = KeptPathFact {
        path: b"plain.txt".to_vec(),
        facts: facts_of(tree.as_path(), b"plain.txt"),
    };
    assert!(kept_path_still_differs(tree.as_path(), &kept).expect("the path reads"));
    publish_kept_path(home.as_path(), "topic", &nonce, &kept).expect("the record is written");
    let fast = kept_tree_shortcut(tree.as_path(), home.as_path(), "topic", &nonce)
        .expect("the path still keeps the tree");
    assert!(fast.contains("plain.txt"), "{fast}");
    std::fs::write(tree.join("plain.txt"), b"changed content\n").expect("changed");
    assert!(
        !kept_path_still_differs(tree.as_path(), &kept).expect("the path reads"),
        "changed facts are not the same difference"
    );
    assert!(
        kept_tree_shortcut(tree.as_path(), home.as_path(), "topic", &nonce).is_none(),
        "the shortcut never keeps after the path changed"
    );
    let _ = std::fs::remove_file(tree.join("plain.txt"));
    assert!(
        kept_tree_shortcut(tree.as_path(), home.as_path(), "topic", &nonce).is_none(),
        "the shortcut never keeps after the path disappeared"
    );
    remove(root.as_path());
}

/// An absent path on the record keeps while it is still absent,
/// and stops keeping once something appears there.
#[test]
fn an_absent_path_keeps_only_while_it_stays_absent() {
    let root: PathBuf = fixture("kept-path-absent");
    let home: PathBuf = root.join("home");
    let tree: PathBuf = root.join("tree");
    std::fs::create_dir_all(home.as_path()).expect("home");
    std::fs::create_dir_all(tree.as_path()).expect("tree");
    let nonce: RequestNonce = RequestNonce::fresh().expect("a nonce");
    let kept: KeptPathFact = KeptPathFact {
        path: b"missing.txt".to_vec(),
        facts: None,
    };
    publish_kept_path(home.as_path(), "topic", &nonce, &kept).expect("the record is written");
    assert!(kept_tree_shortcut(tree.as_path(), home.as_path(), "topic", &nonce).is_some());
    std::fs::write(tree.join("missing.txt"), b"appeared\n").expect("appeared");
    assert!(kept_tree_shortcut(tree.as_path(), home.as_path(), "topic", &nonce).is_none());
    remove(root.as_path());
}
