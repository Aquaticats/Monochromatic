//! The trash and the way back on real volumes:
//! each test makes a small disk image of its own,
//! so no file of
//! the person's and nothing of their trash is touched.

use super::*;
use std::path::PathBuf;
use std::process::Command;

/// A disk image of one test,
/// attached below the package's build folder and detached when dropped.
struct DiskImage {
    /// The folder holding the image file and the mount point.
    folder: PathBuf,
    /// Where the volume is mounted.
    volume: PathBuf,
}

/// Runs `hdiutil` and fails the test when it does.
fn hdiutil(arguments: &[&std::ffi::OsStr]) {
    let status = Command::new("hdiutil")
        .args(arguments)
        .status()
        .expect("hdiutil starts");
    assert!(status.success(), "hdiutil {arguments:?} answered {status}");
}

impl DiskImage {
    /// A fresh volume of the file system `kind`,
    /// as `hdiutil create -fs` names it.
    fn new(
        tag: &str,
        kind: &str,
    ) -> Self {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target/test-scratch")
            .join(format!("image-{}-{tag}", std::process::id()));
        let volume = folder.join("volume");
        std::fs::create_dir_all(&volume).expect("the mount point is created");
        let image = folder.join("image.dmg");
        hdiutil(&[
            "create".as_ref(),
            "-quiet".as_ref(),
            "-size".as_ref(),
            "40m".as_ref(),
            "-fs".as_ref(),
            kind.as_ref(),
            "-volname".as_ref(),
            "trashtest".as_ref(),
            image.as_ref(),
        ]);
        hdiutil(&[
            "attach".as_ref(),
            "-quiet".as_ref(),
            "-nobrowse".as_ref(),
            "-mountpoint".as_ref(),
            volume.as_ref(),
            image.as_ref(),
        ]);
        return Self {
            folder,
            volume,
        };
    }

    /// A file of `text` in the folder `music` of the volume.
    fn track(
        &self,
        name: &str,
        text: &str,
    ) -> PathBuf {
        let music = self.volume.join("music");
        std::fs::create_dir_all(&music).expect("the music folder is created");
        let path = music.join(name);
        std::fs::write(&path, text).expect("the track is written");
        return path;
    }
}

impl Drop for DiskImage {
    fn drop(&mut self) {
        let detached = Command::new("hdiutil")
            .arg("detach")
            .arg("-force")
            .arg("-quiet")
            .arg(&self.volume)
            .status();
        if detached.is_ok_and(|status| return status.success()) {
            std::fs::remove_dir_all(&self.folder).ok();
        }
    }
}

/// The text of the file at `path`.
fn text_of(path: &Path) -> String {
    return std::fs::read_to_string(path).expect("the file is read");
}

/// Trashes a track and puts it back on a volume of the kind,
/// and then finds the old name taken.
fn there_and_back(
    tag: &str,
    kind: &str,
) {
    let image = DiskImage::new(tag, kind);
    let track = image.track("Track ü.flac", "first");
    let trashed = move_to_trash(&track).expect("the track is moved to the trash");
    assert!(!track.exists(), "the track left its folder");
    assert!(
        trashed.place.exists(),
        "the system said where it went: {trashed:?}"
    );
    assert!(
        trashed
            .place
            .components()
            .any(|part| return part.as_os_str() == ".Trashes"),
        "{trashed:?}"
    );
    std::fs::write(&track, "newer").expect("another file takes the name");
    assert_eq!(put_back(&trashed), Err(PutBackFailure::NameTaken));
    assert_eq!(text_of(&track), "newer", "the newer file is left alone");
    assert_eq!(
        text_of(&trashed.place),
        "first",
        "the track stays in the trash"
    );
    std::fs::remove_file(&track).expect("the newer file is removed");
    std::fs::remove_dir(image.volume.join("music")).expect("the old folder is removed");
    assert_eq!(put_back(&trashed), Ok(()));
    assert_eq!(
        text_of(&track),
        "first",
        "the track is back under its old name"
    );
    assert_eq!(put_back(&trashed), Err(PutBackFailure::NotInTrash));
}

#[test]
fn apfs_there_and_back() {
    there_and_back("apfs", "APFS");
}

#[test]
fn mac_os_extended_there_and_back() {
    there_and_back("hfs", "HFS+");
}

#[test]
fn exfat_there_and_back() {
    there_and_back("exfat", "ExFAT");
}

#[test]
fn fat_there_and_back() {
    there_and_back("fat", "MS-DOS");
}

#[test]
fn a_file_that_is_gone_is_told_as_gone() {
    let image = DiskImage::new("gone", "APFS");
    let missing = image.volume.join("never-there.flac");
    assert_eq!(
        move_to_trash(&missing).map(|_| return ()),
        Err(MoveFailure::Gone)
    );
}

#[test]
fn a_folder_that_may_not_be_written_is_told_as_not_allowed() {
    use std::os::unix::fs::PermissionsExt;
    let image = DiskImage::new("locked", "APFS");
    let track = image.track("locked.flac", "x");
    let music = image.volume.join("music");
    std::fs::set_permissions(&music, std::fs::Permissions::from_mode(0o555))
        .expect("the folder is locked");
    let told = move_to_trash(&track).map(|_| return ());
    std::fs::set_permissions(&music, std::fs::Permissions::from_mode(0o755))
        .expect("the folder is unlocked");
    assert_eq!(told, Err(MoveFailure::NotAllowed));
    assert!(track.exists());
}

#[test]
fn a_volume_whose_trash_cannot_be_used_keeps_the_file() {
    let image = DiskImage::new("notrash", "APFS");
    let track = image.track("kept.flac", "x");
    let trashes = image.volume.join(".Trashes");
    std::fs::remove_dir_all(&trashes).ok();
    std::fs::write(&trashes, "a file where the trash folder belongs")
        .expect("the trash is blocked");
    let told = move_to_trash(&track).map(|_| return ());
    assert_eq!(told, Err(MoveFailure::NoTrash));
    assert!(track.exists(), "nothing was deleted");
}
