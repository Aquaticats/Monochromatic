//! Which kept levels are read back,
//! and which files are deleted

/// Import the module under test.
use super::*;
/// Import a folder of the test's own that is removed afterwards.
use crate::refresh_test_support::TempTree;
/// Import the wait for the saving thread.
use std::time::Duration;

/// How long the saving thread may take.
const PATIENCE: Duration = Duration::from_secs(20);

/// The identity the levels of these tests are made with.
fn identity() -> CacheIdentity {
    return crate::peakcache::cache_identity();
}

/// One song's level.
fn level() -> (ObservedFile, Decision) {
    let file = ObservedFile { path: b"a.flac".to_vec(), size: 3, time_nanos: 4 };
    let decision = Decision {
        gain: 0.25,
        kind: truepeak_core::DecisionKind::FullScanExact,
        measured_peak: 0.8,
        duration_secs: 1.0,
    };
    return (file, decision);
}

/// The same level as it is kept:
/// under the hash of its path.
fn hashed() -> (ObservedFile, Decision) {
    let (mut file, decision) = level();
    file.path = crate::session::hash_of_a_track(&file.path).into_bytes();
    return (file, decision);
}

/// Wait until the saving thread has done what it was handed.
fn saved() {
    assert!(Session::finish_saves(PATIENCE), "the saving thread is done");
}

#[test]
fn a_kept_level_is_read_back_and_its_file_deleted_once_the_folder_has_it() {
    let tree = TempTree::new("kept-levels");
    let owed = OwedLevels::new(&tree.path("app"), &tree.path("music"));
    assert!(owed.close_present().is_none(), "nothing was sent yet");
    owed.keep(&[level()], identity());
    owed.keep(&[level()], identity());
    saved();
    let folder: PathBuf = kept_folder(&tree.path("app"), &tree.path("music"));
    let (kept, levels) = read_kept(&folder, identity());
    assert_eq!(levels, vec![hashed()], "one level of one file");
    assert_eq!(kept.len(), 1);
    let first: PathBuf = owed.close_present().expect("the file that holds both");
    owed.keep(&[level()], identity());
    saved();
    forget(vec![Kept::sent(first.clone())]);
    saved();
    assert!(!first.exists(), "the file the folder has is gone");
    assert_eq!(read_kept(&folder, identity()).1, vec![hashed()], "what was sent afterwards stays");
}

#[test]
fn a_file_another_copy_wrote_to_since_it_was_read_is_not_deleted() {
    let tree = TempTree::new("kept-levels-two");
    let owed = OwedLevels::new(&tree.path("app"), &tree.path("music"));
    let folder: PathBuf = kept_folder(&tree.path("app"), &tree.path("music"));
    owed.keep(&[level()], identity());
    saved();
    let (kept, _levels) = read_kept(&folder, identity());
    owed.keep(&[level()], identity());
    saved();
    forget(kept);
    saved();
    assert_eq!(read_kept(&folder, identity()).0.len(), 1, "a file that grew stays");
    forget(read_kept(&folder, identity()).0);
    saved();
    assert!(read_kept(&folder, identity()).0.is_empty(), "as long as when read, so it goes");
}

#[test]
fn a_level_of_another_version_of_the_measuring_code_is_left_out() {
    let tree = TempTree::new("kept-levels-old");
    let owed = OwedLevels::new(&tree.path("app"), &tree.path("music"));
    let mut older: CacheIdentity = identity();
    older.policy_id = older.policy_id.wrapping_add(1);
    owed.keep(&[level()], older);
    saved();
    let folder: PathBuf = kept_folder(&tree.path("app"), &tree.path("music"));
    assert!(read_kept(&folder, identity()).1.is_empty());
}

#[test]
fn the_files_of_earlier_starts_are_gathered_into_one() {
    let tree = TempTree::new("kept-levels-gathered");
    let folder: PathBuf = kept_folder(&tree.path("app"), &tree.path("music"));
    for _start in 0..2 {
        let owed = OwedLevels::new(&tree.path("app"), &tree.path("music"));
        owed.keep(&[level()], identity());
    }
    saved();
    assert_eq!(read_kept(&folder, identity()).0.len(), 2);
    assert_eq!(gather_kept(&folder, identity()).1, vec![hashed()]);
    saved();
    let (kept, levels) = read_kept(&folder, identity());
    assert_eq!((kept.len(), levels), (1, vec![hashed()]));
}
