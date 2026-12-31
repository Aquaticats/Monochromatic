//! The move through the trash portal and the way back,
//! with a portal the test plays on a private session bus and a trash folder of its own.
//! No test reaches the person's bus or trash.

use super::*;

/// The second way itself,
/// asked directly where the whole move cannot reach a case.
use crate::flatpak_home_trash;
/// The modes of folders that take no changes.
use std::os::unix::fs::PermissionsExt;

/// Why putting back failed,
/// declared in `lib.rs`.
use crate::PutBackFailure;

/// The private bus,
/// a `dbus-daemon` of the test's own.
use monochromatic_desktop_notification::linux::recording_server::PrivateBus;
/// The system's own number of a file,
/// to see that nothing was copied over another.
use std::os::unix::fs::MetadataExt;
/// Numbers that tell the folders of one test process apart.
use std::sync::atomic::{
    AtomicU32,
    Ordering,
};
/// The moment a file is dated to.
use std::time::SystemTime;

/// How the played portal answers.
#[derive(Clone, Copy, PartialEq)]
enum Portal {
    /// Moves the file as `xdg-desktop-portal` does into the home trash.
    Moves,
    /// Answers 0 and moves nothing.
    Refuses,
    /// Says nothing for longer than the caller of the test waits.
    Hangs,
    /// Moves the file at once and answers only after the caller has stopped waiting.
    MovesAndAnswersLate,
    /// Moves the file away and writes nothing into the trash the sandbox reads,
    /// as for another drive.
    MovesElsewhere,
}

/// The played portal.
struct Played {
    /// How it answers.
    how: Portal,
    /// The trash it fills.
    trash: PathBuf,
}

/// The served interface,
/// in a module of its own so the allowance covers the macro's code and nothing else.
mod served {
    #![allow(
        clippy::disallowed_methods,
        reason = "the unwrap is in the code the interface macro writes"
    )]

    use super::*;

    /// The interface as `org.freedesktop.portal.Trash.xml` of xdg-desktop-portal gives it.
    #[zbus::interface(name = "org.freedesktop.portal.Trash")]
    impl Played {
        /// `TrashFile(h fd) -> u result`:
        /// 1 moved,
        /// 0 not.
        fn trash_file(
            &self,
            fd: zbus::OwnedFd,
        ) -> u32 {
            if self.how == Portal::Hangs {
                std::thread::sleep(Duration::from_secs(2));
                return 0;
            }
            if self.how == Portal::Refuses {
                return 0;
            }
            // The move below is the same for both; only the answer of this one comes late.
            let late = self.how == Portal::MovesAndAnswersLate;
            let number = std::os::fd::AsRawFd::as_raw_fd(&fd);
            let path = std::fs::read_link(format!("/proc/self/fd/{number}"))
                .expect("the descriptor names a file");
            let name = path
                .file_name()
                .expect("a file has a name")
                .to_string_lossy()
                .into_owned();
            if self.how == Portal::MovesElsewhere {
                std::fs::remove_file(&path).expect("the file is taken away");
                // Another program trashes a file of its own meanwhile; that entry is not this one.
                std::fs::create_dir_all(self.trash.join("files")).expect("files");
                std::fs::create_dir_all(self.trash.join("info")).expect("info");
                std::fs::write(self.trash.join("files/other.flac"), b"not ours")
                    .expect("other file");
                std::fs::write(
                    self.trash.join("info/other.flac.trashinfo"),
                    "[Trash Info]\nPath=/elsewhere/other.flac\n",
                )
                .expect("other note");
                return 1;
            }
            std::fs::create_dir_all(self.trash.join("files")).expect("files");
            std::fs::create_dir_all(self.trash.join("info")).expect("info");
            let mut taken = name.clone();
            let mut count = 1;
            while self.trash.join("files").join(&taken).exists() {
                count += 1;
                taken = format!("{count}.{name}");
            }
            // The note as `trash.c` writes it: the whole path, escaped, for the home trash.
            let escaped = path
                .to_string_lossy()
                .replace('%', "%25")
                .replace(' ', "%20");
            std::fs::write(
                self.trash.join("info").join(format!("{taken}.trashinfo")),
                format!("[Trash Info]\nPath={escaped}\nDeletionDate=2026-01-02T03:04:05\n"),
            )
            .expect("note");
            std::fs::rename(&path, self.trash.join("files").join(&taken)).expect("moved");
            if late {
                std::thread::sleep(Duration::from_secs(2));
            }
            return 1;
        }
    }
}

/// A folder of one test with a bus,
/// a music folder and a trash;
/// removed when the test ends.
struct Stage {
    root: PathBuf,
    trash: PathBuf,
    track: PathBuf,
    bus: PrivateBus,
}

impl Stage {
    /// A stage whose one track is named `name`.
    fn new(name: &str) -> Self {
        static MADE: AtomicU32 = AtomicU32::new(0);
        // Beside the test program, which is in the build folder.
        let root = std::env::current_exe()
            .expect("the test program has a path")
            .with_file_name(format!(
                "flatpak-trash-{}-{}",
                std::process::id(),
                MADE.fetch_add(1, Ordering::SeqCst)
            ));
        std::fs::create_dir_all(root.join("Music")).expect("music folder");
        // The person's trash is there before the program runs: the permission's `:create` makes it.
        std::fs::create_dir_all(root.join("Trash")).expect("trash");
        let track = root.join("Music").join(name);
        std::fs::write(&track, b"the sound").expect("track");
        std::fs::File::options()
            .write(true)
            .open(&track)
            .and_then(|file| {
                return file
                    .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000));
            })
            .expect("date");
        return Stage {
            trash: root.join("Trash"),
            track,
            root,
            bus: PrivateBus::start(),
        };
    }

    /// Serves the portal;
    /// it lives as long as the answer is held.
    fn portal(
        &self,
        how: Portal,
    ) -> zbus::Connection {
        let played = Played {
            how,
            trash: self.trash.clone(),
        };
        return zbus::block_on(async {
            return zbus::connection::Builder::address(self.bus.address.as_str())
                .name("org.freedesktop.portal.Desktop")
                .serve_at("/org/freedesktop/portal/desktop", played)
                .build()
                .await;
        })
        .expect("the played portal starts");
    }

    /// Moves the track the way the program does inside a Flatpak.
    fn move_track(&self) -> Result<Trashed, MoveFailure> {
        return move_to_trash(&self.track, &self.surroundings());
    }

    /// The bus and the trash of this test.
    /// `/proc` stands for the sandbox's own root:
    /// it is another file system
    /// than the test's folders,
    /// as the root of a sandbox is another than the person's trash.
    fn surroundings(&self) -> Surroundings {
        return Surroundings {
            bus: Some(self.bus.address.clone()),
            trash: Some(self.trash.clone()),
            sandbox_root: PathBuf::from("/proc"),
            bound: Duration::from_secs(10),
        };
    }

    /// Marks the track as the document portal marks a file it serves,
    /// with the path outside the sandbox.
    fn mark_as_served_by_the_document_portal(&self) -> PathBuf {
        let name = self.track.file_name().expect("a track has a name");
        let host = Path::new("/home/someone/Chosen folder").join(name);
        let file = std::ffi::CString::new(self.track.as_os_str().as_encoded_bytes())
            .expect("no zero byte");
        let value = host.as_os_str().as_encoded_bytes();
        // Sound: both texts and the value outlive the call, and the length is the value's own.
        let done = unsafe {
            libc::setxattr(
                file.as_ptr(),
                flatpak_home_trash::HOST_PATH_ATTRIBUTE.as_ptr(),
                value.as_ptr().cast(),
                value.len(),
                0,
            )
        };
        assert_eq!(done, 0, "the test's file system takes user attributes");
        return host;
    }

    /// The names in one folder of the trash,
    /// sorted.
    fn in_trash(
        &self,
        folder: &str,
    ) -> Vec<String> {
        let Ok(listing) = std::fs::read_dir(self.trash.join(folder)) else {
            return Vec::new();
        };
        let mut names = Vec::new();
        for item in listing {
            names.push(
                item.expect("an item")
                    .file_name()
                    .to_string_lossy()
                    .into_owned(),
            );
        }
        names.sort();
        return names;
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.root) {
            tracing::debug!(%error, "the test folder stays");
        }
    }
}

#[test]
fn a_moved_file_is_in_the_persons_trash_and_comes_back_with_its_date() {
    let stage = Stage::new("a song 100%.flac");
    let _portal = stage.portal(Portal::Moves);
    let before = std::fs::metadata(&stage.track).expect("facts");
    let trashed = stage.move_track().expect("moved");
    assert!(!stage.track.exists());
    assert!(trashed.can_put_back());
    crate::put_back(&trashed).expect("put back");
    let after = std::fs::metadata(&stage.track).expect("facts");
    assert_eq!(std::fs::read(&stage.track).expect("content"), b"the sound");
    assert_eq!(
        after.modified().expect("date"),
        before.modified().expect("date")
    );
    assert_eq!(after.mode(), before.mode());
    for folder in ["files", "info"] {
        assert_eq!(
            std::fs::read_dir(stage.trash.join(folder))
                .expect("listing")
                .count(),
            0,
            "{folder}"
        );
    }
    assert_eq!(
        std::fs::read_dir(stage.root.join("Music"))
            .expect("listing")
            .count(),
        1
    );
}

#[test]
fn a_file_that_took_the_name_is_not_replaced() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Moves);
    let trashed = stage.move_track().expect("moved");
    std::fs::write(&stage.track, b"another").expect("another file");
    assert_eq!(crate::put_back(&trashed), Err(PutBackFailure::NameTaken));
    assert_eq!(std::fs::read(&stage.track).expect("content"), b"another");
    assert_eq!(
        std::fs::read(stage.trash.join("files/a.flac")).expect("content"),
        b"the sound"
    );
}

#[test]
fn an_older_entry_of_the_same_name_is_left_where_it_is() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Moves);
    stage.move_track().expect("first move");
    std::fs::write(&stage.track, b"newer sound").expect("second track");
    let trashed = stage.move_track().expect("second move");
    crate::put_back(&trashed).expect("put back");
    assert_eq!(
        std::fs::read(&stage.track).expect("content"),
        b"newer sound"
    );
    assert_eq!(
        std::fs::read(stage.trash.join("files/a.flac")).expect("older"),
        b"the sound"
    );
}

#[test]
fn an_entry_that_was_there_before_the_move_is_not_taken_for_this_one() {
    let stage = Stage::new("a.flac");
    let facts = std::fs::metadata(&stage.track).expect("facts");
    {
        let _portal = stage.portal(Portal::Moves);
        stage.move_track().expect("first move");
    }
    // The same name, size and date again, and this time the portal puts it where the sandbox cannot look.
    std::fs::write(&stage.track, b"the sound").expect("second track");
    std::fs::File::options()
        .write(true)
        .open(&stage.track)
        .and_then(|file| return file.set_modified(facts.modified()?))
        .expect("date");
    let _portal = stage.portal(Portal::MovesElsewhere);
    let trashed = stage.move_track().expect("second move");
    assert!(!trashed.can_put_back());
}

#[test]
fn an_emptied_trash_is_told() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Moves);
    let trashed = stage.move_track().expect("moved");
    std::fs::remove_file(stage.trash.join("files/a.flac")).expect("emptied");
    assert_eq!(crate::put_back(&trashed), Err(PutBackFailure::NotInTrash));
}

#[test]
fn a_file_that_went_to_a_trash_out_of_sight_has_no_way_back() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::MovesElsewhere);
    let trashed = stage.move_track().expect("moved");
    assert!(!trashed.can_put_back());
    assert_eq!(crate::put_back(&trashed), Err(PutBackFailure::PlaceUnknown));
}

#[test]
fn a_refusal_of_the_portal_leaves_the_file_of_a_sandbox_without_the_persons_trash() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Refuses);
    let mut surroundings = stage.surroundings();
    surroundings.trash = None;
    let told = move_to_trash(&stage.track, &surroundings).expect_err("refused");
    assert_eq!(
        told,
        MoveFailure::Other("the trash portal answered 0".to_string())
    );
    assert!(stage.track.exists());
}

/// The file a permission of the Flatpak shows at the path it has outside:
/// a track of the Music folder,
/// which xdg-desktop-portal 1.20.4 refuses.
#[test]
fn a_file_held_by_a_permission_that_the_portal_does_not_take_goes_into_the_trash_and_comes_back() {
    let stage = Stage::new("a song.flac");
    let _portal = stage.portal(Portal::Refuses);
    let trashed = stage.move_track().expect("moved");
    assert!(!stage.track.exists());
    assert_eq!(stage.in_trash("files"), ["a song.flac"]);
    let note =
        std::fs::read_to_string(stage.trash.join("info/a song.flac.trashinfo")).expect("note");
    let recorded = format!("Path={}", stage.track.to_string_lossy().replace(' ', "%20"));
    assert_eq!(note.lines().nth(1), Some(recorded.as_str()));
    crate::put_back(&trashed).expect("put back");
    assert_eq!(std::fs::read(&stage.track).expect("content"), b"the sound");
    assert!(stage.in_trash("files").is_empty() && stage.in_trash("info").is_empty());
}

#[test]
fn a_desktop_without_the_portal_still_takes_a_file_held_by_a_permission() {
    let stage = Stage::new("a.flac");
    assert!(stage.move_track().expect("moved").can_put_back());
    assert_eq!(stage.in_trash("files"), ["a.flac"]);
}

#[test]
fn a_file_reached_through_a_linked_folder_is_noted_under_its_real_path() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Refuses);
    let linked = stage.root.join("Linked music");
    std::os::unix::fs::symlink(stage.root.join("Music"), &linked).expect("link");
    let trashed = move_to_trash(&linked.join("a.flac"), &stage.surroundings()).expect("moved");
    let note = std::fs::read_to_string(stage.trash.join("info/a.flac.trashinfo")).expect("note");
    assert_eq!(
        note.lines().nth(1),
        Some(format!("Path={}", stage.track.display()).as_str())
    );
    crate::put_back(&trashed).expect("put back");
    assert!(stage.track.exists());
}

#[test]
fn a_file_of_the_sandboxs_own_file_system_is_not_taken_from_here() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Refuses);
    let mut surroundings = stage.surroundings();
    surroundings.sandbox_root = stage.root.clone();
    let told = move_to_trash(&stage.track, &surroundings).expect_err("refused");
    assert_eq!(
        told,
        MoveFailure::Other("the trash portal answered 0".to_string())
    );
    assert!(stage.track.exists() && stage.in_trash("info").is_empty());
}

/// A new folder in `XDG_RUNTIME_DIR`,
/// which these tests need anyway:
/// a file system of its own,
/// below `/run`.
fn runtime_folder(name: &str) -> PathBuf {
    let base = std::env::var_os("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR is set");
    let folder = Path::new(&base).join(format!("flatpak-trash-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder for the test");
    return folder;
}

/// The document portal of an old system writes no host path,
/// and its path means nothing outside.
#[test]
fn a_file_below_run_without_a_host_path_is_not_taken_from_here() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Refuses);
    let served = runtime_folder("served");
    let track = served.join("a.flac");
    std::fs::write(&track, b"the sound").expect("track");
    let told = move_to_trash(&track, &stage.surroundings());
    let stays = track.exists();
    std::fs::remove_dir_all(&served).expect("removed");
    assert_eq!(
        told.err(),
        Some(MoveFailure::Other(
            "the trash portal answered 0".to_string()
        ))
    );
    assert!(stays && stage.in_trash("info").is_empty());
}

/// A folder chosen in the desktop's dialog lies below the document portal,
/// and a portal that writes no host path cannot trash it either way.
#[test]
fn a_file_of_a_chosen_folder_without_a_host_path_is_told_before_the_portal_is_asked() {
    let stage = Stage::new("unused.flac");
    let _portal = stage.portal(Portal::Refuses);
    let base = std::env::var_os("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR is set");
    let served = Path::new(&base)
        .join("doc")
        .join(format!("chosen-folder-{}", std::process::id()));
    let folder = served.join("Chosen folder");
    std::fs::create_dir_all(&folder).expect("a folder of the document portal");
    let track = folder.join("a.flac");
    std::fs::write(&track, b"the sound").expect("track");
    let told = move_to_trash(&track, &stage.surroundings());
    let stays = track.exists();
    std::fs::remove_dir_all(&served).expect("removed");
    assert_eq!(
        told.err(),
        Some(MoveFailure::ChosenFolder),
        "the file must not be asked of the trash portal first"
    );
    assert!(stays && stage.in_trash("info").is_empty());
}

#[test]
fn only_a_path_below_the_document_portal_is_a_chosen_folders_song() {
    assert!(flatpak_home_trash::lies_below_document_portal(Path::new(
        "/run/flatpak/doc/abc123/Tunes/a.flac"
    )));
    assert!(!flatpak_home_trash::lies_below_document_portal(Path::new(
        "/run/flatpak/doc"
    )));
    assert!(!flatpak_home_trash::lies_below_document_portal(Path::new(
        "/run/flatpak/documents/abc123/a.flac"
    )));
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR is set");
    let doc = Path::new(&runtime).join("doc");
    assert!(flatpak_home_trash::lies_below_document_portal(
        &doc.join("abc123/Tunes/a.flac")
    ));
    assert!(!flatpak_home_trash::lies_below_document_portal(&doc));
    assert!(!flatpak_home_trash::lies_below_document_portal(
        &doc.with_file_name("documents").join("abc123/a.flac")
    ));
    assert!(!flatpak_home_trash::lies_below_document_portal(Path::new(
        "/home/someone/Music/a.flac"
    )));
}

/// The person's trash is given,
/// and the file is in no folder of theirs.
#[test]
fn a_file_of_the_sandboxs_own_is_not_taken_into_a_trash_the_person_keeps() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Refuses);
    let trash = runtime_folder("trash");
    let mut surroundings = stage.surroundings();
    surroundings.trash = Some(trash.clone());
    surroundings.sandbox_root = stage.root.clone();
    let told = move_to_trash(&stage.track, &surroundings);
    let taken = trash.join("files").exists();
    std::fs::remove_dir_all(&trash).expect("removed");
    assert_eq!(
        told.err(),
        Some(MoveFailure::Other(
            "the trash portal answered 0".to_string()
        ))
    );
    assert!(stage.track.exists() && !taken);
}

#[test]
fn only_a_path_that_is_the_same_outside_the_sandbox_goes_into_a_note() {
    for same in [
        "/home/a/Music/a.flac",
        "/root/Music/a.flac",
        "/mnt/drive/a.flac",
        "/run/media/a/stick/a.flac",
        "/var/home/a/Music/a.flac",
        "/var/mnt/drive/a.flac",
        "/srv/music/a.flac",
    ] {
        assert!(
            flatpak_home_trash::has_the_same_path_outside(Path::new(same)),
            "{same}"
        );
    }
    for other in [
        "/run/user/1000/doc/1a2b/Folder/a.flac",
        "/run/flatpak/doc/1a2b/a.flac",
        "/run/host/usr/share/a.flac",
        "/tmp/a.flac",
        "/var/data/a.flac",
        "/var/config/a.flac",
        "/var/cache/a.flac",
        "/var/tmp/a.flac",
        "/app/share/a.flac",
        "/usr/share/a.flac",
        "/etc/a.flac",
    ] {
        assert!(
            !flatpak_home_trash::has_the_same_path_outside(Path::new(other)),
            "{other}"
        );
    }
}

#[test]
fn a_portal_that_moves_the_file_and_answers_late_leaves_one_entry() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::MovesAndAnswersLate);
    let mut surroundings = stage.surroundings();
    surroundings.bound = Duration::from_millis(500);
    let told = move_to_trash(&stage.track, &surroundings).expect_err("no answer");
    assert!(
        matches!(&told, MoveFailure::Other(why) if why.contains("did not answer")),
        "{told:?}"
    );
    assert_eq!(stage.in_trash("files"), ["a.flac"]);
    assert_eq!(stage.in_trash("info"), ["a.flac.trashinfo"]);
}

#[test]
fn a_link_is_not_trashed_and_neither_is_what_it_points_at() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Moves);
    let link = stage.root.join("Music/link.flac");
    std::os::unix::fs::symlink(&stage.track, &link).expect("link");
    let told = move_to_trash(&link, &stage.surroundings()).expect_err("a link");
    assert!(
        matches!(&told, MoveFailure::Other(why) if why.contains("symbolic link")),
        "{told:?}"
    );
    assert!(stage.track.exists() && link.is_symlink());
}

#[test]
fn a_file_that_left_meanwhile_is_gone_before_the_portal_is_asked() {
    let stage = Stage::new("a.flac");
    std::fs::remove_file(&stage.track).expect("gone");
    assert_eq!(stage.move_track().expect_err("gone"), MoveFailure::Gone);
}

#[test]
fn a_drive_without_a_rename_that_keeps_others_still_replaces_nothing() {
    let stage = Stage::new("a.flac");
    let copy = stage.root.join("copy");
    std::fs::write(&copy, b"copy").expect("copy");
    let taken =
        crate::flatpak_put_back::name_over_a_placeholder(&copy, &stage.track).expect_err("taken");
    assert_eq!(taken.kind(), std::io::ErrorKind::AlreadyExists);
    let free = stage.root.join("Music/free.flac");
    crate::flatpak_put_back::name_over_a_placeholder(&copy, &free).expect("named");
    assert_eq!(std::fs::read(free).expect("content"), b"copy");
}

/// Sets a folder's permissions.
fn set_mode(
    folder: &Path,
    mode: u32,
) {
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(mode)).expect("permissions");
}

#[test]
fn a_file_the_portal_does_not_take_goes_into_the_trash_from_here_and_comes_back() {
    let stage = Stage::new("a song 100% é.flac");
    let _portal = stage.portal(Portal::Refuses);
    stage.mark_as_served_by_the_document_portal();
    let before = std::fs::metadata(&stage.track).expect("facts");
    let trashed = stage.move_track().expect("moved");
    assert!(!stage.track.exists());
    assert_eq!(stage.in_trash("files"), ["a song 100% é.flac"]);
    assert_eq!(stage.in_trash("info"), ["a song 100% é.flac.trashinfo"]);
    let copy = std::fs::metadata(stage.trash.join("files/a song 100% é.flac")).expect("copy");
    assert_eq!(
        copy.modified().expect("date"),
        before.modified().expect("date")
    );
    assert_eq!(copy.mode(), before.mode());
    let note = std::fs::read_to_string(stage.trash.join("info/a song 100% é.flac.trashinfo"))
        .expect("note");
    let lines: Vec<&str> = note.lines().collect();
    assert_eq!(
        lines[..2],
        [
            "[Trash Info]",
            "Path=/home/someone/Chosen%20folder/a%20song%20100%25%20%C3%A9.flac"
        ]
    );
    let date = lines[2].strip_prefix("DeletionDate=").expect("a date line");
    assert_eq!(date.len(), "2026-01-02T03:04:05".len(), "{date}");
    crate::put_back(&trashed).expect("put back");
    assert_eq!(std::fs::read(&stage.track).expect("content"), b"the sound");
    assert_eq!(
        std::fs::metadata(&stage.track)
            .expect("facts")
            .modified()
            .expect("date"),
        before.modified().expect("date")
    );
    assert!(stage.in_trash("files").is_empty() && stage.in_trash("info").is_empty());
}

#[test]
fn a_desktop_without_the_portal_still_takes_a_file_of_a_chosen_folder() {
    let stage = Stage::new("a.flac");
    stage.mark_as_served_by_the_document_portal();
    assert!(stage.move_track().expect("moved").can_put_back());
    assert_eq!(stage.in_trash("files"), ["a.flac"]);
}

#[test]
fn a_portal_that_does_not_answer_is_not_gone_around() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Hangs);
    let mut surroundings = stage.surroundings();
    surroundings.bound = Duration::from_millis(200);
    let told = move_to_trash(&stage.track, &surroundings).expect_err("no answer");
    assert!(
        matches!(&told, MoveFailure::Other(why) if why.contains("did not answer")),
        "{told:?}"
    );
    assert!(stage.track.exists() && stage.in_trash("files").is_empty());
}

#[test]
fn a_folder_of_the_sandboxs_own_is_never_taken_for_the_persons_trash() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Refuses);
    stage.mark_as_served_by_the_document_portal();
    let mut surroundings = stage.surroundings();
    surroundings.sandbox_root = stage.root.clone();
    let told = move_to_trash(&stage.track, &surroundings).expect_err("refused");
    assert_eq!(
        told,
        MoveFailure::Other("the trash portal answered 0".to_string())
    );
    assert!(stage.track.exists() && stage.in_trash("info").is_empty());
}

#[test]
fn names_already_in_the_trash_are_left_as_they_are() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Refuses);
    stage.mark_as_served_by_the_document_portal();
    std::fs::create_dir_all(stage.trash.join("files")).expect("files");
    std::fs::create_dir_all(stage.trash.join("info")).expect("info");
    // A note without a file, and a file without a note.
    std::fs::write(stage.trash.join("info/a.flac.trashinfo"), b"older note").expect("note");
    std::fs::write(stage.trash.join("files/a.2.flac"), b"older file").expect("file");
    stage.move_track().expect("moved");
    assert_eq!(stage.in_trash("files"), ["a.2.flac", "a.3.flac"]);
    assert_eq!(
        stage.in_trash("info"),
        ["a.3.flac.trashinfo", "a.flac.trashinfo"]
    );
    assert_eq!(
        std::fs::read(stage.trash.join("info/a.flac.trashinfo")).expect("note"),
        b"older note"
    );
    assert_eq!(
        std::fs::read(stage.trash.join("files/a.2.flac")).expect("file"),
        b"older file"
    );
}

#[test]
fn a_name_too_long_for_its_note_is_shortened_and_comes_back_whole() {
    // 251 bytes: the file system takes the name, and not the name with `.trashinfo` after it.
    let name = format!("{}.flac", "x".repeat(246));
    let stage = Stage::new(&name);
    let _portal = stage.portal(Portal::Refuses);
    stage.mark_as_served_by_the_document_portal();
    let trashed = stage.move_track().expect("moved");
    let names = stage.in_trash("files");
    assert!(
        names[0].ends_with(".flac") && names[0].len() < name.len(),
        "{names:?}"
    );
    crate::put_back(&trashed).expect("put back");
    assert_eq!(std::fs::read(&stage.track).expect("content"), b"the sound");
}

#[test]
fn an_unfinished_copy_of_a_killed_program_is_in_nobodys_way() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Refuses);
    stage.mark_as_served_by_the_document_portal();
    std::fs::create_dir_all(stage.trash.join("files")).expect("files");
    std::fs::write(
        stage
            .trash
            .join(format!("files/.partial-{}", std::process::id())),
        b"half",
    )
    .expect("leftover");
    stage.move_track().expect("moved");
    assert_eq!(stage.in_trash("files"), ["a.flac"]);
}

#[test]
fn a_copy_that_cannot_be_made_leaves_the_file_and_no_note() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Refuses);
    stage.mark_as_served_by_the_document_portal();
    std::fs::create_dir_all(stage.trash.join("files")).expect("files");
    set_mode(&stage.trash.join("files"), 0o500);
    let told = stage.move_track();
    set_mode(&stage.trash.join("files"), 0o700);
    assert!(matches!(told, Err(MoveFailure::Other(_))), "{told:?}");
    assert!(stage.track.exists() && stage.in_trash("info").is_empty());
}

#[test]
fn an_original_that_cannot_be_removed_takes_the_copy_and_the_note_back() {
    let stage = Stage::new("a.flac");
    let music = stage.root.join("Music");
    set_mode(&music, 0o500);
    let told = flatpak_home_trash::move_into(&stage.trash, &stage.track, Path::new("/host/a.flac"));
    set_mode(&music, 0o700);
    assert_eq!(told.err(), Some(MoveFailure::NotAllowed));
    assert!(stage.track.exists());
    assert!(stage.in_trash("files").is_empty() && stage.in_trash("info").is_empty());
}

#[test]
fn a_copy_of_another_size_than_the_file_is_not_trusted() {
    let stage = Stage::new("a.flac");
    // The system says a file of `/proc` is empty and then gives bytes: a copy and a file that differ.
    let told = flatpak_home_trash::move_into(
        &stage.trash,
        Path::new("/proc/version"),
        Path::new("/proc/version"),
    );
    let Err(MoveFailure::Other(why)) = told else {
        panic!("the copy was trusted");
    };
    assert!(why.contains("differ in size"), "{why}");
    assert!(stage.in_trash("files").is_empty() && stage.in_trash("info").is_empty());
}

#[test]
fn a_full_drive_or_a_used_up_quota_is_told_as_a_full_trash() {
    for number in [libc::ENOSPC, libc::EDQUOT] {
        let told = flatpak_home_trash::trash_failure(std::io::Error::from_raw_os_error(number));
        assert_eq!(told, MoveFailure::TrashFull);
    }
}
