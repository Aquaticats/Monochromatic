//! Tests of the decision what a failure means:
//! the decision itself,
//! the walk's one-folder read on real folders,
//! and the planner against the in-memory drive for the failures a real folder cannot make.

/// Imports the decision under test.
use super::*;
/// Imports the named paths the planner is asked about.
use crate::change_set::DirtyPaths;
/// Imports the in-memory drive and the temporary folder.
use crate::refresh_test_support::{
    MemoryDisk,
    TempTree,
};
/// Imports the permission bits of a real folder.
use std::os::unix::fs::PermissionsExt;

/// What:
///     A folder nobody may read,
///     readable again when this value goes out of scope (`Drop`).
/// Why:
///     The temporary folder cannot be removed while a folder in it is locked.
pub(crate) struct Locked(PathBuf);

/// Locks a folder.
impl Locked {
    /// Takes every permission from `folder`.
    pub(crate) fn new(folder: &Path) -> Locked {
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o000)).expect("locked");
        return Locked(folder.to_path_buf());
    }

    /// Lets `folder` be listed,
    /// and nothing in it be asked about.
    pub(crate) fn without_search(folder: &Path) -> Locked {
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o600)).expect("locked");
        return Locked(folder.to_path_buf());
    }
}

/// Unlocks on the way out,
/// also when a test fails.
impl Drop for Locked {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o700));
    }
}

/// Whether this account reads a folder whose rights are all taken away,
/// as root does.
/// Such a run proves nothing about a denial,
/// so the tests that need one end at once and say so.
pub(crate) fn rights_cannot_be_taken_away() -> bool {
    let tree = TempTree::new("rights-probe");
    let _locked = Locked::new(&tree.root);
    let reads: bool = std::fs::read_dir(&tree.root).is_ok();
    if reads {
        tracing::warn!("this account reads any folder, as root does: the test of a denial does nothing");
        eprintln!("skipped: this account reads any folder, as root does");
    }
    return reads;
}

// The failures that say nothing: an input or output error, a lost connection, a time that ran out, a stale handle.
#[test]
fn a_drive_that_fails_gives_no_answer() {
    let tree = TempTree::new("answer-errors");
    tree.write("a.flac", "x");
    // 5 is EIO, 107 ENOTCONN, 110 ETIMEDOUT and 116 ESTALE, the numbers Linux gives these failures.
    for number in [5, 107, 110, 116] {
        let error = Error::from_raw_os_error(number);
        assert!(!failure_means_nothing_there(&error, &tree.path("sub"), &tree.root), "{error}");
    }
}

#[test]
fn not_found_is_an_answer_only_below_an_opened_folder_that_answers() {
    let tree = TempTree::new("answer-kinds");
    tree.write("a.flac", "x");
    let below = tree.path("sub");
    for kind in [ErrorKind::NotFound, ErrorKind::NotADirectory] {
        let error = Error::from(kind);
        assert_eq!(what_a_failure_says(&error, &below, &tree.root), Failure::Gone, "{kind:?}");
        assert_eq!(what_a_failure_says(&error, &tree.root, &tree.root), Failure::Silent, "opened folder: {kind:?}");
        // The root vanished between the question below it and this one.
        let gone = tree.path("never-made");
        assert_eq!(what_a_failure_says(&error, &gone.join("sub"), &gone), Failure::Silent, "gone root: {kind:?}");
    }
}

#[test]
fn a_refusal_by_rights_or_by_privacy_protection_is_a_denial_wherever_it_happens() {
    let tree = TempTree::new("answer-denial");
    tree.write("a.flac", "x");
    // 1 is EPERM, what macOS privacy protection gives, and 13 is EACCES, what ordinary rights give.
    for number in [1, 13] {
        let error = Error::from_raw_os_error(number);
        for path in [tree.path("sub"), tree.root.clone()] {
            assert_eq!(what_a_failure_says(&error, &path, &tree.root), Failure::Denied, "{error} at {path:?}");
        }
    }
}

#[test]
fn a_denied_folder_is_named_as_denied_and_a_silent_entry_as_silent() {
    if rights_cannot_be_taken_away() {
        return;
    }
    let tree = TempTree::new("answer-listing");
    tree.write("a.flac", "x");
    tree.write("locked/b.flac", "x");
    let _locked = Locked::new(&tree.path("locked"));
    let refused = crate::folder_listing::read_folder_listing(&tree.path("locked"), &tree.root);
    assert!(refused.folder.is_none(), "it was not listed");
    assert_eq!(refused.unanswered, vec![tree.path("locked")], "nothing is known below it");
    assert_eq!(refused.denied, vec![tree.path("locked")], "and the system refused");
    // A link that leads nowhere is not there; a link that leads in a circle gives no answer.
    std::os::unix::fs::symlink(tree.path("nothing"), tree.path("nowhere.flac")).expect("link");
    std::os::unix::fs::symlink(tree.path("circle.flac"), tree.path("circle.flac")).expect("loop");
    let read = crate::folder_listing::read_folder_listing(&tree.root, &tree.root);
    assert_eq!(read.folder.expect("listed").paths, vec![tree.path("a.flac")]);
    assert_eq!(read.unanswered, vec![tree.path("circle.flac")]);
    assert!(read.denied.is_empty(), "a circle is no denial");
}

// A trash folder holds no tracks, so a refusal in it is not remembered.
#[test]
fn a_denied_trash_folder_is_nothing_and_not_a_denial() {
    use crate::disk_view::{
        Disk,
        EntryKind,
        RealDisk,
    };
    if rights_cannot_be_taken_away() {
        return;
    }
    let tree = TempTree::new("answer-trash");
    tree.write("a.flac", "x");
    tree.write(".Trashes/b.flac", "x");
    let _locked = Locked::new(&tree.path(".Trashes"));
    assert_eq!(RealDisk::new(&tree.root).kind(&tree.path(".Trashes/b.flac")), EntryKind::Other);
    let read = crate::folder_listing::read_folder_listing(&tree.root, &tree.root);
    assert!(read.unanswered.is_empty() && read.denied.is_empty());
}

#[test]
fn an_opened_folder_with_nothing_in_it_or_gone_gives_no_answer() {
    let tree = TempTree::new("answer-bare");
    let bare = crate::folder_listing::read_folder_listing(&tree.root, &tree.root);
    assert_eq!(bare.unanswered, vec![tree.root.clone()], "a mount point left behind");
    let gone = tree.path("gone");
    assert_eq!(crate::folder_listing::read_folder_listing(&gone, &gone).unanswered, vec![gone.clone()]);
    std::fs::create_dir_all(tree.path(crate::music_folder_cache::CACHE_FOLDER_NAME)).expect("hidden");
    let emptied = crate::folder_listing::read_folder_listing(&tree.root, &tree.root);
    assert!(emptied.unanswered.is_empty(), "the hidden folder says the drive is there");
}

/// An in-memory library of two folders.
fn pretend() -> (MemoryDisk, Vec<PathBuf>) {
    let root = PathBuf::from("/pretend");
    let tracks: Vec<PathBuf> = ["a/1.flac", "a/2.flac", "a/3.flac", "a/4.flac", "b/5.flac"]
        .iter()
        .map(|relative| return root.join(relative))
        .collect();
    let disk = MemoryDisk {
        files: tracks.iter().cloned().collect(),
        asked: std::cell::RefCell::new(std::collections::HashMap::new()),
        root,
        silent: std::collections::BTreeSet::new(),
        broken: std::collections::BTreeSet::new(),
        gone_after: None,
    };
    return (disk, tracks);
}

/// The paths the planner takes off when these are named;
/// `structural` says an entry appeared or went.
fn taken_off(
    disk: &MemoryDisk,
    tracks: &[PathBuf],
    named: &[(&str, bool)],
) -> Vec<PathBuf> {
    let mut dirty = DirtyPaths::default();
    for (relative, structural) in named {
        dirty.insert(disk.root.join(relative), *structural);
    }
    let plan = crate::change_plan::plan_changes(tracks, &disk.root, &dirty, disk);
    return plan.removed.into_iter().flat_map(|run| return tracks[run].to_vec()).collect();
}

#[test]
fn a_silent_folder_keeps_its_tracks_while_a_deleted_one_elsewhere_leaves() {
    let (mut disk, tracks) = pretend();
    disk.files.remove(&disk.root.join("b/5.flac"));
    disk.silent.insert(disk.root.join("a"));
    // An event on the silent folder, one on a file in it, and one on the folder that answers.
    for named in [("a", false), ("a", true), ("a/1.flac", true), ("", false)] {
        let gone = taken_off(&disk, &tracks, &[named, ("b/5.flac", true)]);
        assert_eq!(gone, vec![disk.root.join("b/5.flac")], "{named:?}");
    }
}

#[test]
fn a_listing_that_breaks_off_takes_nothing_off() {
    let (mut disk, tracks) = pretend();
    disk.broken.insert(disk.root.join("a"));
    for structural in [false, true] {
        assert_eq!(taken_off(&disk, &tracks, &[("a", structural)]), Vec::<PathBuf>::new());
    }
}

#[test]
fn a_root_that_vanishes_between_two_questions_takes_nothing_off() {
    let (mut disk, tracks) = pretend();
    disk.gone_after = Some(1);
    assert_eq!(taken_off(&disk, &tracks, &[("a/1.flac", false), ("a/2.flac", false), ("b", true)]), Vec::<PathBuf>::new());
}

#[test]
fn a_silent_place_covers_itself_and_what_lies_below_and_nothing_beside_it() {
    let unanswered = [PathBuf::from("/pretend/a"), PathBuf::from("/pretend/b/1.flac")];
    let silent = SilentPlaces::among(&unanswered);
    for covered in ["/pretend/a", "/pretend/a/x/1.flac", "/pretend/b/1.flac"] {
        assert!(silent.cover(Path::new(covered)), "{covered}");
    }
    for known in ["/pretend", "/pretend/ab/1.flac", "/pretend/b/2.flac", "/pretend/b"] {
        assert!(!silent.cover(Path::new(known)), "{known}");
    }
    assert!(!SilentPlaces::among(&[]).cover(Path::new("/pretend/a")));
}

#[test]
fn a_walk_keeps_what_it_could_not_ask_about_in_walk_order() {
    let root = Path::new("/pretend");
    let listed = vec![root.join("a/1.flac"), root.join("b/2.flac"), root.join("c.flac")];
    let mut found = vec![root.join("c.flac")];
    keep_what_gave_no_answer(root, &listed, &mut found, &[root.join("a")]);
    let mut expected = vec![root.join("c.flac"), root.join("a/1.flac")];
    crate::walk_order::sort_in_walk_order(root, &mut expected);
    assert_eq!(found, expected);
}

// No real folder breaks off on demand, so the entries are handed over by hand: the real ones, then a failure.
#[test]
fn a_walks_listing_that_breaks_off_is_not_a_whole_folder() {
    let tree = TempTree::new("answer-broke-off");
    tree.write("a.flac", "x");
    let entries = std::fs::read_dir(&tree.root)
        .expect("listed")
        .chain(std::iter::once(Err(Error::from_raw_os_error(5))));
    let read = crate::folder_listing::read_entries(entries, &tree.root, &tree.root);
    assert_eq!(read.folder.expect("what was read").paths, vec![tree.path("a.flac")]);
    assert_eq!(read.unanswered, vec![tree.root.clone()]);
}
