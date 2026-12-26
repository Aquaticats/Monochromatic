//! Tests of what the player makes of a drive's answer:
//! the walk's one-folder read on real folders,
//! and the planner against the in-memory drive for the failures a real folder cannot make.
//! The tests of the answers themselves are in `package/drive-answer/core-rust`.

/// Imports the lock on a real folder,
/// under the name the other tests ask for it by.
pub(crate) use crate::folder_rights_and_links_for_tests::Locked;
/// Imports the link that leads nowhere or in a circle.
use crate::folder_rights_and_links_for_tests::link_to;
/// Imports the in-memory drive and the temporary folder.
use crate::refresh_test_support::{
    MemoryDisk,
    TempTree,
};
/// Imports the named paths the planner is asked about.
use monochromatic_debounced_folder_watch::DirtyPaths;
/// Imports the failure the walk is handed.
use std::io::Error;
/// Imports the path the planner is asked about.
use std::path::{
    Path,
    PathBuf,
};

/// Whether this account reads a folder whose rights are all taken away,
/// as root does.
/// Such a run proves nothing about a denial,
/// so the tests that need one end at once and say so.
pub(crate) fn rights_cannot_be_taken_away() -> bool {
    let tree = TempTree::new("rights-probe");
    let _locked = Locked::new(&tree.root);
    let reads: bool = std::fs::read_dir(&tree.root).is_ok();
    if reads {
        tracing::warn!(
            "this account reads any folder, as root does: the test of a denial does nothing"
        );
        eprintln!("skipped: this account reads any folder, as root does");
    }
    return reads;
}

/// The number Unix gives an input or output error (EIO).
#[cfg(unix)]
const SILENT_NUMBER: i32 = libc::EIO;
/// The number Windows gives the same failure,
/// `ERROR_IO_DEVICE`.
#[cfg(windows)]
const SILENT_NUMBER: i32 = 1117;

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
    assert_eq!(
        refused.unanswered,
        vec![tree.path("locked")],
        "nothing is known below it"
    );
    assert_eq!(
        refused.denied,
        vec![tree.path("locked")],
        "and the system refused"
    );
    // A link that leads nowhere is not there; a link that leads in a circle gives no answer.
    link_to(&tree.path("nothing"), &tree.path("nowhere.flac"));
    link_to(&tree.path("circle.flac"), &tree.path("circle.flac"));
    let read = crate::folder_listing::read_folder_listing(&tree.root, &tree.root);
    assert_eq!(
        read.folder.expect("listed").paths,
        vec![tree.path("a.flac")]
    );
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
    assert_eq!(
        RealDisk::new(&tree.root).kind(&tree.path(".Trashes/b.flac")),
        EntryKind::Other
    );
    let read = crate::folder_listing::read_folder_listing(&tree.root, &tree.root);
    assert!(read.unanswered.is_empty() && read.denied.is_empty());
}

#[test]
fn an_opened_folder_with_nothing_in_it_or_gone_gives_no_answer() {
    let tree = TempTree::new("answer-bare");
    let bare = crate::folder_listing::read_folder_listing(&tree.root, &tree.root);
    assert_eq!(
        bare.unanswered,
        vec![tree.root.clone()],
        "a mount point left behind"
    );
    let gone = tree.path("gone");
    assert_eq!(
        crate::folder_listing::read_folder_listing(&gone, &gone).unanswered,
        vec![gone.clone()]
    );
    std::fs::create_dir_all(tree.path(crate::music_folder_cache::CACHE_FOLDER_NAME))
        .expect("hidden");
    let emptied = crate::folder_listing::read_folder_listing(&tree.root, &tree.root);
    assert!(
        emptied.unanswered.is_empty(),
        "the hidden folder says the drive is there"
    );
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
    return plan
        .removed
        .into_iter()
        .flat_map(|run| return tracks[run].to_vec())
        .collect();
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
        assert_eq!(
            taken_off(&disk, &tracks, &[("a", structural)]),
            Vec::<PathBuf>::new()
        );
    }
}

#[test]
fn a_root_that_vanishes_between_two_questions_takes_nothing_off() {
    let (mut disk, tracks) = pretend();
    disk.gone_after = Some(1);
    assert_eq!(
        taken_off(
            &disk,
            &tracks,
            &[("a/1.flac", false), ("a/2.flac", false), ("b", true)]
        ),
        Vec::<PathBuf>::new()
    );
}

// The order of a walk is the player's, handed to the kept paths' merge: without it a rescan reads as a new list.
#[test]
fn a_rescan_that_could_not_ask_about_a_folder_keeps_the_list_in_its_own_order() {
    let root = Path::new("/pretend");
    let mut listed = vec![
        root.join("a/1.flac"),
        root.join("b/2.flac"),
        root.join("c.flac"),
    ];
    crate::walk_order::sort_in_walk_order(root, &mut listed);
    let found = vec![root.join("b/2.flac"), root.join("c.flac")];
    let relisted =
        crate::folder_question::relist(std::sync::Arc::new(listed), root, found, &[root.join("a")]);
    assert!(relisted.list.is_none(), "the same list in the same order");
}

// No real folder breaks off on demand, so the entries are handed over by hand: the real ones, then a failure.
#[test]
fn a_walks_listing_that_breaks_off_is_not_a_whole_folder() {
    let tree = TempTree::new("answer-broke-off");
    tree.write("a.flac", "x");
    let entries = std::fs::read_dir(&tree.root)
        .expect("listed")
        .chain(std::iter::once(Err(Error::from_raw_os_error(
            SILENT_NUMBER,
        ))));
    let read = crate::folder_listing::read_entries(entries, &tree.root, &tree.root);
    assert_eq!(
        read.folder.expect("what was read").paths,
        vec![tree.path("a.flac")]
    );
    assert_eq!(read.unanswered, vec![tree.root.clone()]);
}
