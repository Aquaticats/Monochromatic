//! Tests for `disk_view.rs`:
//! the real folder listing and the warnings it logs for entries it cannot read.

/// Imports the parent module's items,
/// including the `Disk` trait and the entry collector.
use super::*;

/// Imports the temporary folder the real-disk tests build and clean up.
use crate::refresh_test_support::TempTree;

// What:     `a_listing_entry_that_cannot_be_read_is_logged_and_skipped` feeds one iterator error to the collector.
// Why:      the refresh used to flatten the listing and drop this error with no log line.
#[test]
fn a_listing_entry_that_cannot_be_read_is_logged_and_skipped() {
    let listing: Vec<std::io::Result<std::fs::DirEntry>> = vec![Err(std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        "the listing refused an entry on purpose",
    ))];
    let folder = Path::new("/invented/library");
    let mut read: Entries = Entries::default();
    let records = crate::logging::log_capture::capture_records(None, || {
        read = collect_entries(listing.into_iter(), folder, folder, &RealDisk::new(folder));
    });
    assert!(
        read.found.is_empty(),
        "the failed entry produced no track or folder: {read:?}"
    );
    assert_eq!(
        read.unanswered,
        vec![folder.to_path_buf()],
        "a listing that broke off is not whole"
    );
    assert!(
        records.contains("cannot read an entry of a changed folder"),
        "the skipped entry is logged; got {records:?}"
    );
    assert!(
        records.contains("the listing refused an entry on purpose"),
        "the warning carries the error; got {records:?}"
    );
}

// What:     `an_entry_whose_type_cannot_be_read_is_logged_and_looked_up_directly` feeds a type error for a real track.
// Why:      a transient type error must keep the track in the refresh and still leave a log line.
#[test]
fn an_entry_whose_type_cannot_be_read_is_logged_and_looked_up_directly() {
    let tree = TempTree::new("disk-view-type");
    let path = tree.write("song.flac", "not audio, only a name");
    let mut kind = EntryKind::Other;
    let records = crate::logging::log_capture::capture_records(None, || {
        kind = entry_kind_for(
            &RealDisk::new(&tree.root),
            &path,
            &tree.root,
            Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "the type read was refused on purpose",
            )),
        );
    });
    assert_eq!(
        kind,
        EntryKind::Track,
        "the direct lookup still classifies the existing track"
    );
    assert!(
        records.contains("cannot read the type of an entry in a changed folder"),
        "the failed type read is logged; got {records:?}"
    );
    assert!(
        records.contains("the type read was refused on purpose"),
        "the warning carries the error; got {records:?}"
    );
}

// What:     `entries_lists_tracks_and_folders_and_skips_other_files` reads a real folder through `RealDisk`.
// Why:      the collector keeps only the two kinds the planner compares.
#[test]
fn entries_lists_tracks_and_folders_and_skips_other_files() {
    let tree = TempTree::new("disk-view-entries");
    tree.write("album/one.flac", "track");
    tree.write("two.wav", "track");
    tree.write("notes.txt", "not audio");
    let found: Vec<(PathBuf, EntryKind)> = RealDisk::new(&tree.root).entries(&tree.root).found;
    assert_eq!(found.len(), 2, "only the folder and the track: {found:?}");
    assert!(found.contains(&(tree.path("album"), EntryKind::Folder)));
    assert!(found.contains(&(tree.path("two.wav"), EntryKind::Track)));
}
