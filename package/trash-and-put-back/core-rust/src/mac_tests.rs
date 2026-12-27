//! The trash and the way back on real volumes:
//! each test makes a small disk image of its own,
//! so no file of the person's and nothing of their trash is touched.

use super::*;
use std::process::Command;

/// A disk image of one test,
/// attached below the package's build folder and detached when dropped.
struct DiskImage {
    /// The folder holding the image file and the mount point.
    folder: PathBuf,
    /// Where the volume is mounted.
    volume: PathBuf,
}

/// Runs `hdiutil`,
/// fails the test when it does,
/// and answers what it printed.
fn hdiutil(arguments: &[&std::ffi::OsStr]) -> String {
    let output = Command::new("hdiutil")
        .args(arguments)
        .output()
        .expect("hdiutil starts");
    assert!(
        output.status.success(),
        "hdiutil {arguments:?} answered {}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).into_owned();
}

impl DiskImage {
    /// A fresh volume of the file system `kind`,
    /// as `hdiutil create -fs` names it.
    /// It mounts under a name of its own;
    /// macOS refused a mount point inside the build folder over ssh.
    fn new(
        tag: &str,
        kind: &str,
    ) -> Self {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target/test-scratch")
            .join(format!("image-{}-{tag}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("the image's folder is created");
        let image = folder.join("image.dmg");
        // Eleven characters at most, which a FAT volume's name may hold.
        let name = format!(
            "t{}{}",
            std::process::id() % 100_000,
            &tag[..tag.len().min(5)]
        )
        .to_uppercase();
        hdiutil(&[
            "create".as_ref(),
            "-quiet".as_ref(),
            "-size".as_ref(),
            "40m".as_ref(),
            "-fs".as_ref(),
            kind.as_ref(),
            "-volname".as_ref(),
            name.as_ref(),
            image.as_ref(),
        ]);
        let said = hdiutil(&["attach".as_ref(), "-nobrowse".as_ref(), image.as_ref()]);
        // The last field of the line that holds a mount point.
        let volume = said
            .lines()
            .filter_map(|line| return line.split('\t').next_back())
            .find(|field| return field.starts_with("/Volumes/"))
            .map(|field| return PathBuf::from(field.trim_end()))
            .expect("hdiutil names the mount point");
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

/// Prints the names `read_dir` gives for `folder`.
fn show_read_dir(folder: &Path) {
    let names: Vec<PathBuf> = std::fs::read_dir(folder)
        .expect("the folder is listed")
        .map(|entry| return entry.expect("an entry is read").path())
        .collect();
    for name in &names {
        let file_name = name.file_name().expect("the entry has a name");
        println!(
            "read_dir gives {file_name:?} ({:02x?})",
            file_name.as_encoded_bytes()
        );
    }
}

/// Trashes a track and puts it back on a volume of the kind,
/// and then finds the old name taken.
fn there_and_back(
    tag: &str,
    kind: &str,
) {
    let image = DiskImage::new(tag, kind);
    let written = image.track("Track ü.flac", "first");
    let track = if kind == "MS-DOS" {
        println!("after writing the composed name:");
        show_read_dir(&image.volume.join("music"));
        std::fs::read_dir(image.volume.join("music"))
            .expect("the music folder is listed")
            .map(|entry| return entry.expect("an entry is read").path())
            .next()
            .expect("the written track is listed")
    } else {
        written
    };
    let same_name = match composed_path(&track) {
        Some(composed) => composed,
        None => track.clone(),
    };
    let trashed = move_to_trash(&track).expect("the track is moved to the trash");
    assert!(!same_name.exists(), "the track left its folder");
    let place = trashed
        .place
        .clone()
        .expect("the system said where it went");
    assert!(place.exists(), "the system said where it went: {trashed:?}");
    assert!(
        place
            .components()
            .any(|part| return part.as_os_str() == ".Trashes"),
        "{trashed:?}"
    );
    std::fs::write(&same_name, "newer").expect("another file takes the name");
    assert_eq!(put_back(&trashed), Err(PutBackFailure::NameTaken));
    assert_eq!(text_of(&same_name), "newer", "the newer file is left alone");
    assert_eq!(text_of(&place), "first", "the track stays in the trash");
    std::fs::remove_file(&same_name).expect("the newer file is removed");
    std::fs::remove_dir(image.volume.join("music")).expect("the old folder is removed");
    let back = put_back(&trashed);
    assert_eq!(
        back,
        Ok(()),
        "the track is back on its drive; still in the trash: {}, music folder: {}",
        place.exists(),
        image.volume.join("music").exists()
    );
    assert_eq!(
        text_of(&same_name),
        "first",
        "the track is back under its old name"
    );
    let music = image.volume.join("music");
    let names: Vec<PathBuf> = std::fs::read_dir(&music)
        .expect("the music folder is listed")
        .map(|entry| return entry.expect("an entry is read").path())
        .collect();
    assert_eq!(
        names.len(),
        1,
        "the old folder holds exactly the track again: {names:?}"
    );
    if kind == "MS-DOS" {
        println!("after putting the track back:");
        show_read_dir(&music);
    }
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

/// The way back for drives without the exclusive rename,
/// asked directly:
/// the system answers "taken" itself before it answers "not supported",
/// so the round trips reach this only for a free name.
#[test]
fn the_way_back_without_the_exclusive_rename_leaves_a_taken_name_alone() {
    let image = DiskImage::new("claim", "MS-DOS");
    let track = image.track("Track ü.flac", "newer");
    let trashed = image.track("Older.flac", "first");
    assert_eq!(
        move_onto_a_claimed_name(&trashed, &track),
        Err(PutBackFailure::NameTaken)
    );
    assert_eq!(text_of(&track), "newer");
    assert_eq!(text_of(&trashed), "first");
    std::fs::remove_file(&track).expect("the newer file is removed");
    assert_eq!(move_onto_a_claimed_name(&trashed, &track), Ok(()));
    assert_eq!(text_of(&track), "first");
}

#[test]
fn a_file_that_is_gone_is_told_as_gone() {
    let image = DiskImage::new("gone", "APFS");
    let missing = image.volume.join("never-there.flac");
    assert_eq!(move_to_trash(&missing).map(drop), Err(MoveFailure::Gone));
}

#[test]
fn a_folder_that_may_not_be_written_is_told_as_not_allowed() {
    use std::os::unix::fs::PermissionsExt;
    let image = DiskImage::new("locked", "APFS");
    let track = image.track("locked.flac", "x");
    let music = image.volume.join("music");
    std::fs::set_permissions(&music, std::fs::Permissions::from_mode(0o555))
        .expect("the folder is locked");
    let told = move_to_trash(&track).map(drop);
    std::fs::set_permissions(&music, std::fs::Permissions::from_mode(0o755))
        .expect("the folder is unlocked");
    assert_eq!(told, Err(MoveFailure::NotAllowed));
    assert!(track.exists());
}

#[test]
fn a_read_only_volume_is_told_as_not_allowed() {
    let image = DiskImage::new("ro", "APFS");
    let track = image.track("kept.flac", "x");
    let file = image.folder.join("image.dmg");
    hdiutil(&["detach".as_ref(), "-quiet".as_ref(), image.volume.as_ref()]);
    hdiutil(&[
        "attach".as_ref(),
        "-nobrowse".as_ref(),
        "-readonly".as_ref(),
        file.as_ref(),
    ]);
    assert_eq!(
        move_to_trash(&track).map(drop),
        Err(MoveFailure::NotAllowed)
    );
    assert!(track.exists(), "nothing was deleted");
}

#[test]
fn a_volume_whose_trash_cannot_be_used_keeps_the_file() {
    let image = DiskImage::new("notrash", "APFS");
    let track = image.track("kept.flac", "x");
    let trashes = image.volume.join(".Trashes");
    std::fs::remove_dir_all(&trashes).ok();
    std::fs::write(&trashes, "a file where the trash folder belongs")
        .expect("the trash is blocked");
    let told = move_to_trash(&track).map(drop);
    assert_eq!(told, Err(MoveFailure::NoTrash));
    assert!(track.exists(), "nothing was deleted");
}

/// The answer no real volume here gives:
/// the move worked and no place was named.
#[test]
fn a_move_the_system_does_not_place_is_a_move_without_a_way_back() {
    let trashed = trashed_at(Path::new("/nowhere/a.flac"), None);
    assert!(!trashed.can_put_back());
    assert_eq!(super::put_back(&trashed), Err(PutBackFailure::PlaceUnknown));
}
