//! The mark in the hidden folder and the record in the player's own folder.

use super::{
    Drives,
    MARK_FILE_NAME,
    Remembered,
    carries,
    ensure_mark,
    read_mark,
    remember_beside_the_opening,
    remembered_for,
};
use crate::music_folder_cache::CACHE_FOLDER_NAME;
use std::path::{
    Path,
    PathBuf,
};

/// A fresh folder of one test.
fn scratch(name: &str) -> PathBuf {
    let root = crate::test_scratch::scratch_root().join(format!(
        "drive-record-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("after the epoch").as_nanos()
    ));
    std::fs::create_dir_all(&root).expect("the scratch folder");
    return std::fs::canonicalize(root).expect("the scratch folder resolves")
}

/// One drive mounted at `point` with one identity.
struct OneDrive {
    point: PathBuf,
    identity: (String, bool),
}

impl Drives for OneDrive {
    fn identity_of(&self, _folder: &Path) -> Option<(String, bool)> {
        return Some(self.identity.clone())
    }

    fn what_is_mounted(&self) -> Vec<u8> {
        return Vec::new()
    }

    fn mounts(&self) -> Vec<PathBuf> {
        return vec![PathBuf::from("/"), self.point.clone()]
    }

    fn mounted_with(&self, _identity: &str) -> Vec<PathBuf> {
        return vec![self.point.clone()]
    }
}

#[test]
fn a_mark_is_written_once_and_read_again() {
    let cache = scratch("mark").join(CACHE_FOLDER_NAME);
    let mark = ensure_mark(&cache).expect("a folder that can be written gets a mark");
    assert_eq!(mark.len(), super::MARK_LENGTH);
    assert_eq!(ensure_mark(&cache), Some(mark.clone()), "the mark of a library stays");
    assert_eq!(read_mark(&cache), Some(mark.clone()));
    assert!(carries(cache.parent().expect("the music folder"), &mark));
    assert!(carries(&cache.parent().expect("the music folder").join("album"), &mark), "a folder below the library");
}

#[test]
fn two_libraries_get_two_marks() {
    let one = ensure_mark(&scratch("one").join(CACHE_FOLDER_NAME));
    let two = ensure_mark(&scratch("two").join(CACHE_FOLDER_NAME));
    assert_ne!(one, two);
}

#[test]
fn a_torn_mark_counts_as_none_and_is_replaced() {
    let cache = scratch("torn").join(CACHE_FOLDER_NAME);
    std::fs::create_dir_all(&cache).expect("the hidden folder");
    std::fs::write(cache.join(MARK_FILE_NAME), "0123").expect("a torn mark");
    assert_eq!(read_mark(&cache), None);
    let mark = ensure_mark(&cache).expect("a mark");
    let written = std::fs::read_to_string(cache.join(MARK_FILE_NAME)).expect("the replaced mark");
    assert_eq!(written, format!("{mark}\n"), "a replaced mark is written like a new one");
    assert_eq!(read_mark(&cache), Some(mark));
}

#[test]
fn a_music_folder_that_is_gone_is_not_made_for_a_mark() {
    let gone = scratch("gone").join("Music");
    assert_eq!(ensure_mark(&gone.join(CACHE_FOLDER_NAME)), None);
    assert!(!gone.exists());
}

#[test]
fn the_open_remembers_the_drive_in_the_players_folder_only() {
    let root = scratch("record");
    let app = root.join("app");
    let point = root.join("drive");
    let music = point.join("Music");
    // Windows lists a drive's mount point as `C:\`, never in the long form the scratch folder is spelled in.
    let listed_point = super::without_the_long_form(point.clone());
    std::fs::create_dir_all(&music).expect("the music folder");
    let mark = ensure_mark(&music.join(CACHE_FOLDER_NAME));
    let drives = OneDrive {
        point: listed_point,
        identity: ("volume-uuid_1111-aaaa".to_string(), true),
    };
    remember_beside_the_opening(app.clone(), music.clone(), mark.clone(), drives).join().expect("learnt");
    assert_eq!(
        remembered_for(&app, &music),
        Some(Remembered {
            folder: music.clone(),
            identity: Some("volume-uuid_1111-aaaa".to_string()),
            identity_lasts: true,
            below_mount: Some(PathBuf::from("Music")),
            mark,
        })
    );
    assert_eq!(remembered_for(&app, &root), None, "a record says nothing about another folder");
    let in_the_hidden_folder: Vec<String> = std::fs::read_dir(music.join(CACHE_FOLDER_NAME))
        .expect("listed")
        .map(|entry| return entry.expect("an entry").file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(in_the_hidden_folder, vec![MARK_FILE_NAME.to_string()], "no identity goes into the music folder");
}

/// The real drives of this computer answer for the scratch folder.
#[test]
fn this_computer_says_which_drive_holds_a_folder() {
    let root = scratch("this-computer");
    let mounts = super::ThisComputer.mounts();
    assert!(!mounts.is_empty());
    assert!(!super::ThisComputer.what_is_mounted().is_empty());
    assert!(super::below_mount(&mounts, &root).is_some());
}
