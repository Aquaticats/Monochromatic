//! Tests that a quit cuts a folder walk short without taking songs off the list.

/// Import the parent test module's helpers and imports.
use super::*;

/// Keeps the places that gave no answer.
#[derive(Default)]
struct NotingTheUnanswered {
    /// Those places,
    /// in the order they were told.
    unanswered: Vec<PathBuf>,
    /// Whether a quit is asked for as soon as the first folder was read.
    quits_after_a_folder: bool,
}

/// Only the unanswered places are of interest here.
impl BatchListener for NotingTheUnanswered {
    /// The batches say nothing this test asks for.
    fn on_batch(
        &mut self,
        _batch: &[PathBuf],
    ) {
    }

    /// Notes one place.
    fn on_unanswered(
        &mut self,
        path: &Path,
    ) {
        self.unanswered.push(path.to_path_buf());
    }

    /// Asks for the quit when the test wants one in the middle of the walk.
    fn on_folder_complete(
        &mut self,
        _folder: &Path,
        _entries: &[FolderEntry],
    ) {
        if self.quits_after_a_folder {
            crate::sweep_gate::SweepGate::shared().close();
        }
    }
}

/// A walk that a quit cuts short finds few songs or none.
/// Compared with the list as it was,
/// it takes none off.
#[test]
fn a_walk_cut_short_by_a_quit_takes_no_song_off_the_list() {
    let root = crate::test_scratch::scratch_root()
        .join(format!("mp-walk-at-a-quit-{}", std::process::id()));
    std::fs::create_dir_all(root.join("album")).expect("the folders are made");
    for song in ["one.flac", "album/two.flac"] {
        std::fs::copy("fixture/tone.flac", root.join(song)).expect("the song is copied");
    }
    let listed: Vec<PathBuf> = scan_streaming(&root, usize::MAX, &mut ignore_batch);
    assert_eq!(listed.len(), 2, "both songs are listed before the quit");
    crate::sweep_gate::SweepGate::shared().close();
    let mut noting = NotingTheUnanswered::default();
    let found: Vec<PathBuf> = scan_streaming(&root, usize::MAX, &mut noting);
    assert!(found.is_empty(), "no folder is read after the quit");
    let relisted = crate::folder_question::relist(
        std::sync::Arc::new(listed),
        &root,
        found,
        &noting.unanswered,
    );
    assert!(
        relisted.removed.is_empty(),
        "taken off: {:?}",
        relisted.removed
    );
    assert!(relisted.list.is_none(), "the list stays as it was");
    std::fs::remove_dir_all(&root).expect("the folder is taken away");
}

/// The quit comes when the opened folder was read and its two albums were not.
/// What was found counts,
/// both albums are told as unanswered,
/// and their songs stay on the list.
#[test]
fn a_quit_in_the_middle_of_a_walk_keeps_the_songs_of_the_folders_not_read() {
    let root = crate::test_scratch::scratch_root()
        .join(format!("mp-quit-amid-a-walk-{}", std::process::id()));
    let albums: [PathBuf; 2] = [root.join("album a"), root.join("album b")];
    for album in &albums {
        std::fs::create_dir_all(album).expect("the album is made");
        std::fs::copy("fixture/tone.flac", album.join("song.flac")).expect("the song is copied");
    }
    std::fs::copy("fixture/tone.flac", root.join("loose.flac")).expect("the song is copied");
    let listed: Vec<PathBuf> = scan_streaming(&root, usize::MAX, &mut ignore_batch);
    assert_eq!(
        listed.len(),
        albums.len() + 1,
        "every song is listed before the quit"
    );
    let mut noting = NotingTheUnanswered {
        quits_after_a_folder: true,
        ..NotingTheUnanswered::default()
    };
    let found: Vec<PathBuf> = scan_streaming(&root, usize::MAX, &mut noting);
    assert_eq!(
        found,
        [root.join("loose.flac")],
        "only the opened folder was read"
    );
    assert_eq!(noting.unanswered, albums, "both albums gave no answer");
    let relisted = crate::folder_question::relist(
        std::sync::Arc::new(listed),
        &root,
        found,
        &noting.unanswered,
    );
    assert!(
        relisted.removed.is_empty(),
        "taken off: {:?}",
        relisted.removed
    );
    assert!(relisted.list.is_none(), "the list stays as it was");
    std::fs::remove_dir_all(&root).expect("the folder is taken away");
}
