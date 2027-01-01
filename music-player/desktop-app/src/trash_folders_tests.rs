//! Tests that nothing in a drive's trash folder is a track:
//! the walk,
//! the look at changed folders and the watcher.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // trashFolders.unit.test.ts
//! ```

/// Import the set that collects the paths the watcher named.
/// What:
///     `BTreeSet` is the standard library's sorted set,
/// the sibling of the unordered `HashSet`.
/// Why:
///     A failing assertion prints the paths in the same order every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Set is built in, so there is nothing to import.
/// ```
use std::collections::BTreeSet;
/// Import the owned path type.
/// What:
///     `PathBuf` owns a path;
/// its sibling `Path` only borrows one.
/// Why:
///     The expected lists keep their paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings, so there is nothing to import.
/// ```
use std::path::PathBuf;
/// Import the channel that carries changes from the watcher's thread to the test.
/// What:
///     `std::sync::mpsc` is the standard library's channel:
/// one end sends,
/// the other receives.
/// Why:
///     The watcher calls back on its own thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MessageChannel } from 'node:worker_threads';
/// ```
use std::sync::mpsc;
/// Import the length of time used as a deadline.
/// What:
///     `Duration` is the standard library's span of time.
/// Why:
///     No wait of a test may last forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds, so there is nothing to import.
/// ```
use std::time::Duration;

/// Import the questions the refresh asks the disk.
/// What:
///     `Disk` is the trait (interface) with `kind`,
/// `entries` and `walk`;
/// a trait must be imported to call its methods.
/// Why:
///     The look at changed folders is one of the three places under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Disk } from './diskView';
/// ```
use crate::disk_view::Disk;
/// Import what kind of thing a path is.
/// What:
///     `EntryKind` names a path a folder,
/// a track or other.
/// Why:
///     A path in the trash must answer "other".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EntryKind } from './diskView';
/// ```
use crate::disk_view::EntryKind;
/// Import the disk that answers from real files.
/// What:
///     `RealDisk` implements `Disk` on the file system.
/// Why:
///     The tests make real folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RealDisk } from './diskView';
/// ```
use crate::disk_view::RealDisk;
/// Import a throwaway folder tree.
/// What:
///     `TempTree` is this crate's test helper that makes a folder of its own.
/// Why:
///     No test may touch the person's files or the real trash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TempTree } from './refreshTestSupport';
/// ```
use crate::refresh_test_support::TempTree;
/// Import one change the watcher reports.
/// What:
///     `Change` is this crate's tagged union:
/// named paths,
/// or "everything".
/// Why:
///     The watcher test reads the named paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Change } from './changeSet';
/// ```
use monochromatic_debounced_folder_watch::Change;
/// Import the file watcher.
/// What:
///     `FolderWatcher` watches one folder and calls back with each change.
/// Why:
///     A change inside the trash must call back with nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderWatcher } from 'monochromatic-debounced-folder-watch';
/// ```
use monochromatic_debounced_folder_watch::FolderWatcher;

/// Trash folders of every system,
/// at the top of the folder and deeper.
const IN_A_TRASH: [&str; 6] = [
    ".Trash/1000/files/one.flac",
    ".Trash-1000/files/two.flac",
    ".Trashes/501/three.flac",
    "$RECYCLE.BIN/S-1-5-21/four.flac",
    "$Recycle.Bin/S-1-5-21/five.flac",
    "drive/.Trash-0/files/six.flac",
];

/// Names that only look like a trash folder,
/// and another hidden folder.
const NOT_A_TRASH: [&str; 6] = [
    ".Trash-/a.flac",
    ".Trash-old/b.flac",
    ".hidden/c.flac",
    "Trash/d.flac",
    "RECYCLE.BIN/e.flac",
    "drive/.Trash-1000.flac",
];

/// The walk lists no song of a trash folder and every other song,
/// hidden folders included.
#[test]
fn the_walk_takes_no_song_out_of_a_trash_folder() {
    let tree = TempTree::new("trash-walk");
    // `for name in IN_A_TRASH.iter().chain(..)` loops over both lists, one after the other.
    for name in IN_A_TRASH.iter().chain(NOT_A_TRASH.iter()) {
        // `tree.write` makes the folders and a file holding the given text.
        tree.write(name, "a name only");
    }
    // `let mut` is a changeable variable. `BTreeSet` holds what the walk listed, in sorted order.
    // `&tree.root` lends the path, `usize::MAX` asks for no batches, and `&mut` lends the listener to be called.
    let listed: BTreeSet<PathBuf> = crate::scan_stream::scan_streaming(
        &tree.root,
        usize::MAX,
        &mut crate::scan_stream::ignore_batch,
    )
    .into_iter()
    .collect();
    // `.map(|name| ..)` is an arrow function over each name; `.collect()` gathers the results into the set.
    let expected: BTreeSet<PathBuf> = NOT_A_TRASH
        .iter()
        .map(|name| return tree.path(name))
        .collect();
    assert_eq!(listed, expected);
}

/// A music folder that lies inside a trash folder,
/// opened on purpose,
/// lists its songs.
#[test]
fn a_folder_opened_inside_a_trash_folder_lists_its_songs() {
    let tree = TempTree::new("trash-opened");
    let song = tree.write(".Trash-1000/files/Album/one.flac", "a name only");
    let opened = tree.path(".Trash-1000/files");
    let listed = crate::scan_stream::scan_streaming(
        &opened,
        usize::MAX,
        &mut crate::scan_stream::ignore_batch,
    );
    // `vec![song.clone()]` is a list holding a copy of the path.
    assert_eq!(listed, vec![song.clone()]);
    let disk = RealDisk::new(&opened);
    assert_eq!(disk.kind(&song), EntryKind::Track);
    assert_eq!(
        disk.entries(&opened).found,
        vec![(tree.path(".Trash-1000/files/Album"), EntryKind::Folder)]
    );
}

/// The look at changed folders takes no trash folder,
/// and nothing below one,
/// for part of the list.
#[test]
fn the_look_at_a_changed_folder_takes_nothing_out_of_a_trash_folder() {
    let tree = TempTree::new("trash-look");
    let kept = tree.write("kept.flac", "a name only");
    let trashed = tree.write(".Trash-1000/files/gone.flac", "a name only");
    let disk = RealDisk::new(&tree.root);
    let read = disk.entries(&tree.root);
    assert_eq!(read.found, vec![(kept, EntryKind::Track)]);
    // A drive holding only its trash is not an empty mount point.
    assert!(read.held_something);
    assert_eq!(disk.kind(&tree.path(".Trash-1000")), EntryKind::Other);
    assert_eq!(disk.kind(&trashed), EntryKind::Other);
}

/// How long a test waits for one change before it fails.
const PATIENCE: Duration = monochromatic_waiting_in_tests::A_HANG;

/// Read changes until one names `awaited`,
/// and answer every path named until then.
fn named_until(
    changes: &mpsc::Receiver<Change>,
    awaited: &PathBuf,
) -> BTreeSet<PathBuf> {
    let mut named: BTreeSet<PathBuf> = BTreeSet::new();
    while !named.contains(awaited) {
        // `recv_timeout` waits for the next change; `.expect` ends the test when none arrives in time.
        let change = changes
            .recv_timeout(PATIENCE)
            .expect("the watcher names the awaited path");
        // `let Change::Paths(dirty) = change else { .. }` takes the paths out, and fails on "everything".
        let Change::Paths(dirty) = change else {
            panic!("expected named paths, got everything");
        };
        for (path, _structural) in dirty.sorted() {
            named.insert(path);
        }
    }
    return named;
}

/// A change inside the trash wakes nothing,
/// and a song put back from it is named again,
/// as Undo needs.
#[test]
fn the_watcher_is_silent_about_a_trash_folder_and_names_a_song_put_back() {
    let tree = TempTree::new("trash-watch");
    let song = tree.write("song.flac", "a name only");
    tree.write(".Trash-1000/files/old.flac", "a name only");
    let in_trash = tree.path(".Trash-1000/files/song.flac");
    // `mpsc::channel` makes the sending and receiving ends.
    let (sender, changes) = mpsc::channel::<Change>();
    // `move |change|` is an arrow function that takes ownership of the sending end.
    let mut watcher = FolderWatcher::new(
        crate::folders_the_watcher_ignores::IGNORED_BY_THE_WATCHER,
        move |change| {
            let _sent = sender.send(change);
        },
    )
    .expect("the watcher starts");
    watcher.watch(&tree.root);
    assert!(
        watcher.wait_until_handled(1, PATIENCE),
        "the watch is registered"
    );
    assert_eq!(
        changes.recv_timeout(PATIENCE),
        Ok(Change::Everything),
        "the catch-up of a new watch"
    );

    tree.write(".Trash-1000/files/newer.flac", "a name only");
    std::fs::rename(&song, &in_trash).expect("the song is moved into the made-up trash");
    let marker = tree.write("marker.flac", "a name only");
    let mut named = named_until(&changes, &marker);
    // The rename's two halves and the marker may arrive in one burst or several.
    named.remove(&marker);
    assert_eq!(
        named,
        BTreeSet::from([song.clone()]),
        "only the song's old place is named"
    );

    std::fs::rename(&in_trash, &song).expect("the song is put back");
    assert!(
        named_until(&changes, &song)
            .iter()
            .all(|path| return !path.starts_with(tree.path(".Trash-1000")))
    );
    assert_eq!(RealDisk::new(&tree.root).kind(&song), EntryKind::Track);
}
