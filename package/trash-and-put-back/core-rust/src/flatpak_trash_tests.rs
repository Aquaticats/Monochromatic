//! The move through the trash portal and the way back,
//! with a portal the test plays on a private session bus and a trash folder of its own.
//! No test reaches the person's bus or trash.

use super::*;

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
            if self.how == Portal::Refuses {
                return 0;
            }
            let number = std::os::fd::AsRawFd::as_raw_fd(&fd);
            let path = std::fs::read_link(format!("/proc/self/fd/{number}")).expect("the descriptor names a file");
            let name = path.file_name().expect("a file has a name").to_string_lossy().into_owned();
            if self.how == Portal::MovesElsewhere {
                std::fs::remove_file(&path).expect("the file is taken away");
                // Another program trashes a file of its own meanwhile; that entry is not this one.
                std::fs::create_dir_all(self.trash.join("files")).expect("files");
                std::fs::create_dir_all(self.trash.join("info")).expect("info");
                std::fs::write(self.trash.join("files/other.flac"), b"not ours").expect("other file");
                std::fs::write(self.trash.join("info/other.flac.trashinfo"), "[Trash Info]\nPath=/elsewhere/other.flac\n")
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
            let escaped = path.to_string_lossy().replace('%', "%25").replace(' ', "%20");
            std::fs::write(
                self.trash.join("info").join(format!("{taken}.trashinfo")),
                format!("[Trash Info]\nPath={escaped}\nDeletionDate=2026-01-02T03:04:05\n"),
            )
            .expect("note");
            std::fs::rename(&path, self.trash.join("files").join(&taken)).expect("moved");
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
            .with_file_name(format!("flatpak-trash-{}-{}", std::process::id(), MADE.fetch_add(1, Ordering::SeqCst)));
        std::fs::create_dir_all(root.join("Music")).expect("music folder");
        let track = root.join("Music").join(name);
        std::fs::write(&track, b"the sound").expect("track");
        std::fs::File::options()
            .write(true)
            .open(&track)
            .and_then(|file| return file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000)))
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
        return move_to_trash(&self.track, Some(self.bus.address.clone()), Some(&self.trash));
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
    assert_eq!(after.modified().expect("date"), before.modified().expect("date"));
    assert_eq!(after.mode(), before.mode());
    for folder in ["files", "info"] {
        assert_eq!(std::fs::read_dir(stage.trash.join(folder)).expect("listing").count(), 0, "{folder}");
    }
    assert_eq!(std::fs::read_dir(stage.root.join("Music")).expect("listing").count(), 1);
}

#[test]
fn a_file_that_took_the_name_is_not_replaced() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Moves);
    let trashed = stage.move_track().expect("moved");
    std::fs::write(&stage.track, b"another").expect("another file");
    assert_eq!(crate::put_back(&trashed), Err(PutBackFailure::NameTaken));
    assert_eq!(std::fs::read(&stage.track).expect("content"), b"another");
    assert_eq!(std::fs::read(stage.trash.join("files/a.flac")).expect("content"), b"the sound");
}

#[test]
fn an_older_entry_of_the_same_name_is_left_where_it_is() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Moves);
    stage.move_track().expect("first move");
    std::fs::write(&stage.track, b"newer sound").expect("second track");
    let trashed = stage.move_track().expect("second move");
    crate::put_back(&trashed).expect("put back");
    assert_eq!(std::fs::read(&stage.track).expect("content"), b"newer sound");
    assert_eq!(std::fs::read(stage.trash.join("files/a.flac")).expect("older"), b"the sound");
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
fn a_refusal_of_the_portal_leaves_the_file() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Refuses);
    let told = stage.move_track().expect_err("refused");
    assert_eq!(told, MoveFailure::Other("the trash portal answered 0".to_string()));
    assert!(stage.track.exists());
}

#[test]
fn a_desktop_without_the_portal_leaves_the_file() {
    let stage = Stage::new("a.flac");
    let told = stage.move_track().expect_err("no portal");
    assert!(matches!(&told, MoveFailure::Other(why) if why.contains("org.freedesktop")), "{told:?}");
    assert!(stage.track.exists());
}

#[test]
fn a_link_is_not_trashed_and_neither_is_what_it_points_at() {
    let stage = Stage::new("a.flac");
    let _portal = stage.portal(Portal::Moves);
    let link = stage.root.join("Music/link.flac");
    std::os::unix::fs::symlink(&stage.track, &link).expect("link");
    let told = move_to_trash(&link, Some(stage.bus.address.clone()), Some(&stage.trash)).expect_err("a link");
    assert!(matches!(&told, MoveFailure::Other(why) if why.contains("symbolic link")), "{told:?}");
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
    let taken = crate::flatpak_put_back::name_over_a_placeholder(&copy, &stage.track).expect_err("taken");
    assert_eq!(taken.kind(), std::io::ErrorKind::AlreadyExists);
    let free = stage.root.join("Music/free.flac");
    crate::flatpak_put_back::name_over_a_placeholder(&copy, &free).expect("named");
    assert_eq!(std::fs::read(free).expect("content"), b"copy");
}
