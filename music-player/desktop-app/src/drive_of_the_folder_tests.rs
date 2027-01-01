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
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("after the epoch")
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).expect("the scratch folder");
    return std::fs::canonicalize(root).expect("the scratch folder resolves");
}

/// One drive mounted at `point` with one identity.
struct OneDrive {
    point: PathBuf,
    identity: (String, bool),
}

impl Drives for OneDrive {
    fn identity_of(
        &self,
        _folder: &Path,
    ) -> Option<(String, bool)> {
        return Some(self.identity.clone());
    }

    fn what_is_mounted(&self) -> Vec<u8> {
        return Vec::new();
    }

    fn mounts(&self) -> Vec<monochromatic_mounted_volumes::a_mounted_volume::MountedVolume> {
        return vec![
            super::mounted_at(Path::new("/")),
            super::mounted_at(&self.point),
        ];
    }

    fn mounted_with(
        &self,
        _identity: &str,
    ) -> Vec<PathBuf> {
        return vec![self.point.clone()];
    }
}

#[test]
fn a_mark_is_written_once_and_read_again() {
    let cache = scratch("mark").join(CACHE_FOLDER_NAME);
    let mark = ensure_mark(&cache).expect("a folder that can be written gets a mark");
    assert_eq!(mark.len(), super::MARK_LENGTH);
    assert_eq!(
        ensure_mark(&cache),
        Some(mark.clone()),
        "the mark of a library stays"
    );
    assert_eq!(read_mark(&cache), Some(mark.clone()));
    assert!(carries(cache.parent().expect("the music folder"), &mark));
    assert!(
        carries(
            &cache.parent().expect("the music folder").join("album"),
            &mark
        ),
        "a folder below the library"
    );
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
    assert_eq!(
        written,
        format!("{mark}\n"),
        "a replaced mark is written like a new one"
    );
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
    remember_beside_the_opening(
        crate::drive_of_the_folder::number_this_opening(),
        app.clone(),
        music.clone(),
        mark.clone(),
        drives,
    )
    .join()
    .expect("learnt");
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
    assert_eq!(
        remembered_for(&app, &root),
        None,
        "a record says nothing about another folder"
    );
    let in_the_hidden_folder: Vec<String> = std::fs::read_dir(music.join(CACHE_FOLDER_NAME))
        .expect("listed")
        .map(|entry| {
            return entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned();
        })
        .collect();
    assert_eq!(
        in_the_hidden_folder,
        vec![MARK_FILE_NAME.to_string()],
        "no identity goes into the music folder"
    );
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

/// Drives whose identity is told only when the test lets it,
/// as a drive that wakes slowly does.
struct SlowIdentity {
    /// Each message lets one question be answered.
    answer: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
}

impl Drives for SlowIdentity {
    fn identity_of(
        &self,
        _folder: &Path,
    ) -> Option<(String, bool)> {
        self.answer
            .lock()
            .expect("not poisoned")
            .recv()
            .expect("the test lets it answer");
        return Some(("volume-uuid_2222-bbbb".to_string(), true));
    }

    fn what_is_mounted(&self) -> Vec<u8> {
        return Vec::new();
    }

    fn mounts(&self) -> Vec<monochromatic_mounted_volumes::a_mounted_volume::MountedVolume> {
        return Vec::new();
    }

    fn mounted_with(
        &self,
        _identity: &str,
    ) -> Vec<PathBuf> {
        return Vec::new();
    }
}

/// The drive is found under another path while its identity is still being asked for.
#[test]
fn an_identity_that_comes_after_the_folder_was_followed_leaves_the_new_path() {
    crate::session::disposable_session_path();
    let app = crate::identity::config_dir().expect("the test profile");
    let root = scratch("followed-late");
    let before = root.join("before");
    let now = root.join("now");
    let (let_it_answer, answer) = std::sync::mpsc::channel::<()>();
    let learning = remember_beside_the_opening(
        crate::drive_of_the_folder::number_this_opening(),
        app.clone(),
        before.clone(),
        Some("0123456789abcdef0123456789abcdef".to_string()),
        SlowIdentity {
            answer: std::sync::Mutex::new(answer),
        },
    );
    let mut controller = crate::controller::Controller::new(
        Box::new(|_update| {}),
        None,
        crate::peakcache::CacheHandle::open_degraded(),
    );
    let _track = controller.follow_the_folder(&before, &now, None);
    assert!(
        remembered_for(&app, &now).is_some(),
        "the record moved with the folder"
    );
    let_it_answer.send(()).expect("the question is out");
    learning.join().expect("learnt");
    assert!(
        remembered_for(&app, &now).is_some(),
        "the late answer left the record alone"
    );
    assert_eq!(remembered_for(&app, &before), None);
}

/// A drive mounted over a parent folder hides the drives mounted below it.
#[cfg(unix)]
#[test]
fn a_folder_lies_on_the_drive_mounted_over_its_parent_not_on_the_hidden_one() {
    let root = scratch("over");
    std::fs::create_dir_all(root.join("x/music/album")).expect("the folders are made");
    let real = root.canonicalize().expect("the folder");
    let at = real.display();
    // A stand-in in the format of `/proc/self/mountinfo`.
    let table = format!(
        "36 1 8:1 / / rw - ext4 /dev/sda1 rw\n37 36 8:2 / {at}/x/music rw - vfat /dev/sdb1 rw\n38 36 8:3 / {at}/x rw - xfs /dev/sdc1 rw"
    );
    let mounts = monochromatic_mounted_volumes::linux_mount_table::volumes_in_the_mount_table(
        table.as_bytes(),
    )
    .expect("the table");
    assert_eq!(
        super::below_mount(&mounts, &real.join("x/music/album")),
        Some(PathBuf::from("music/album"))
    );
}
