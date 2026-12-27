//! Tests of the macOS reveal call on a Mac runner.
//!
//! Each real reveal asks Finder which files it selected through an `osascript` process of its own,
//! and checks that Finder selected exactly the file the call named.
//! The reveal runs only when the environment says this is a CI runner,
//! because a Finder window or a permission question must never appear on a person's Mac.

use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::sync::atomic::{
    AtomicU32,
    Ordering as AtomicOrdering,
};
use std::sync::mpsc;

use crate::{
    Answer,
    ShowError,
    Shown,
    show_in_file_manager,
};

/// The songs whose names the reveal must select:
/// an ordinary name,
/// a space,
/// a comma,
/// a hash,
/// a percent,
/// an accented letter,
/// Japanese letters,
/// and a name that starts with a hyphen.
const SONG_NAMES: [&str; 8] = [
    "ordinary.flac",
    "a song.flac",
    "song, with comma.flac",
    "song#1.flac",
    "song 100%.flac",
    "Track ü.flac",
    "日本語の歌.flac",
    "-leading-hyphen.flac",
];

/// The AppleScript that prints the POSIX path of every file Finder has selected,
/// one per line.
const QUERY_SELECTION: &str = r#"
tell application "Finder"
  set chosenPaths to ""
  repeat with chosenItem in (get selection)
    try
      set chosenPaths to chosenPaths & (POSIX path of (chosenItem as alias)) & linefeed
    end try
  end repeat
  return chosenPaths
end tell
"#;

/// The AppleScript that closes every Finder window the test opened.
const CLOSE_WINDOWS: &str = r#"
tell application "Finder"
  close every window
end tell
"#;

/// What:
///     `environment_says_runner` tells whether this process runs on a CI runner.
/// Why:
///     a test that opens Finder must not run on a person's own Mac,
///     where a window or a permission question would appear.
fn environment_says_runner() -> bool {
    return std::env::var("GITHUB_ACTIONS").is_ok_and(|value| return value == "true");
}

/// What:
///     `left_out_when_not_a_runner` prints why the test is skipped outside a runner.
/// Why:
///     a skipped reveal test must say it was left out rather than pass silently.
fn left_out_when_not_a_runner() -> bool {
    if environment_says_runner() {
        return false;
    }
    println!(
        "left out: this test opens Finder, and GITHUB_ACTIONS is not true, so the environment does not say it is a runner"
    );
    return true;
}

/// A fresh scratch folder under the package's build directory,
/// removed when the test ends.
struct FixtureFolder {
    /// The folder the test writes its songs into.
    path: PathBuf,
}

/// Removes the fixture folder when the test ends,
/// also after a failed assertion.
impl Drop for FixtureFolder {
    /// What:
    ///     `drop` deletes the fixture folder and its files.
    /// Why:
    ///     the runner keeps no test files.
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// What:
///     `fixture_folder` creates a fresh folder under the package's build directory.
/// Why:
///     scratch stays in the build directory and never in the system temporary directory.
fn fixture_folder(label: &str) -> FixtureFolder {
    static MADE: AtomicU32 = AtomicU32::new(0);
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/test-scratch")
        .join(format!(
            "show-in-file-manager-{}-{label}-{}",
            std::process::id(),
            MADE.fetch_add(1, AtomicOrdering::SeqCst)
        ));
    std::fs::create_dir_all(&path).expect("the fixture folder is created");
    return FixtureFolder {
        path,
    };
}

/// Closes every Finder window when the test ends,
/// also after a failed assertion.
struct FinderWindows;

/// Closes the windows the test opened when it ends.
impl Drop for FinderWindows {
    /// What:
    ///     `drop` asks Finder to close every window.
    /// Why:
    ///     no window the test opened stays behind on the runner.
    fn drop(&mut self) {
        let _ = Command::new("osascript")
            .arg("-e")
            .arg(CLOSE_WINDOWS)
            .status();
    }
}

/// A disk image of one test,
/// attached below the package's build folder and detached when dropped.
struct DiskImage {
    /// The folder holding the image file.
    folder: PathBuf,
    /// Where the volume is mounted.
    volume: PathBuf,
}

/// What:
///     `hdiutil` runs one `hdiutil` command and fails the test when it does.
/// Why:
///     the disk-image tests need to know at once when a volume could not be made or attached.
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

/// Mounts a fresh volume of the file system `kind`,
/// as `hdiutil create -fs` names it.
impl DiskImage {
    /// What:
    ///     `new` makes and attaches a small volume of `kind` for one test.
    /// Why:
    ///     a FAT volume must be disposable so the test touches nothing of the runner's.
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
}

/// Detaches the volume and removes its folder when the test ends.
impl Drop for DiskImage {
    /// What:
    ///     `drop` detaches the volume with force and removes the image folder.
    /// Why:
    ///     a Finder window or a cached directory may hold the volume.
    fn drop(&mut self) {
        let detached = Command::new("hdiutil")
            .arg("detach")
            .arg("-force")
            .arg("-quiet")
            .arg(&self.volume)
            .status();
        if detached.is_ok_and(|status| return status.success()) {
            let _ = std::fs::remove_dir_all(&self.folder);
        }
    }
}

/// What:
///     `show_and_wait` calls the public function and returns the answer the worker sends.
/// Why:
///     the tests check the answer the caller's callback receives.
fn show_and_wait(file: &Path) -> Answer {
    let (sender, receiver) = mpsc::channel::<Answer>();
    show_in_file_manager(file, None, move |answer: Answer| {
        let _ = sender.send(answer);
    })
    .expect("the worker thread starts");
    return receiver.recv().expect("the answer arrives");
}

/// What:
///     `selected_paths` asks Finder which files it has selected.
/// Why:
///     the reveal must be checked against Finder's own answer,
///     not against the exit status alone.
fn selected_paths() -> Vec<PathBuf> {
    let output = Command::new("osascript")
        .arg("-e")
        .arg(QUERY_SELECTION)
        .output()
        .expect("osascript starts");
    assert!(
        output.status.success(),
        "osascript asked Finder for its selection and answered {}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let text: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut selected: Vec<PathBuf> = Vec::new();
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            selected.push(PathBuf::from(trimmed));
        }
    }
    return selected;
}

/// What:
///     `same_file` tells whether two paths name the same file by device and inode.
/// Why:
///     Finder may report a path in a different Unicode form than `read_dir` gave.
fn same_file(
    left: &Path,
    right: &Path,
) -> bool {
    let (Ok(left_metadata), Ok(right_metadata)) =
        (std::fs::metadata(left), std::fs::metadata(right))
    else {
        return false;
    };
    return left_metadata.dev() == right_metadata.dev()
        && left_metadata.ino() == right_metadata.ino();
}

/// What:
///     `wait_for_selected` waits until Finder has selected exactly `file`.
/// Why:
///     Finder applies the selection after the reveal call returns.
fn wait_for_selected(file: &Path) {
    let what: String = format!("Finder to select exactly {}", file.display());
    let _selected: () = monochromatic_waiting_in_tests::wait_for(&what, || {
        let selected: Vec<PathBuf> = selected_paths();
        if selected.len() == 1 && same_file(&selected[0], file) {
            return Some(());
        }
        return None;
    });
    return;
}

/// What:
///     `assert_selected` checks the answer and Finder's selection for one song.
/// Why:
///     every naming case must answer `Selected` and leave exactly that song selected.
fn assert_selected(
    case: &str,
    song: &Path,
) {
    let answer: Answer = show_and_wait(song);
    println!("case {case}: answer={answer:?}");
    assert_eq!(answer, Ok(Shown::Selected), "answer for {case}");
    wait_for_selected(song);
    println!("case {case}: Finder selected exactly the song");
    return;
}

/// What:
///     `assert_gone_is_an_error` checks that a missing path answers an error.
/// Why:
///     a path that is gone must never be reported as shown.
fn assert_gone_is_an_error(
    case: &str,
    path: &Path,
) {
    let answer: Answer = show_and_wait(path);
    println!("case {case}: answer={answer:?}");
    match &answer {
        Err(ShowError::CouldNotStart(detail)) => {
            let path_text: String = path.display().to_string();
            assert!(
                detail.contains(&path_text),
                "the error for {case} names the affected input: {detail:?}"
            );
            assert!(
                detail.contains("does not exist"),
                "the error for {case} says what went wrong: {detail:?}"
            );
        }
        other => panic!("{case} must answer CouldNotStart with a clear error, got {other:?}"),
    }
    return;
}

/// What:
///     `reveal_songs_on_a_plain_folder` reveals every naming case in a fresh folder.
/// Why:
///     the reveal must select the song whatever its name is.
fn reveal_songs_on_a_plain_folder(folder: &Path) {
    for name in SONG_NAMES {
        let song: PathBuf = folder.join(name);
        std::fs::write(&song, b"the sound").expect("the song is written");
        assert_selected(name, &song);
    }
    return;
}

/// What:
///     `reveal_the_song_on_a_fat_volume` reveals the song through the path `read_dir` gives.
/// Why:
///     on macOS 15.8.5 the FAT driver lists names decomposed,
///     and the reveal must still select the song the caller named.
fn reveal_the_song_on_a_fat_volume() {
    let image = DiskImage::new("fat", "MS-DOS");
    let music: PathBuf = image.volume.join("music");
    std::fs::create_dir_all(&music).expect("the music folder is created");
    let written: PathBuf = music.join("Track ü.flac");
    std::fs::write(&written, b"the sound").expect("the track is written");
    let path_from_read_dir: PathBuf = std::fs::read_dir(&music)
        .expect("the music folder is listed")
        .map(|entry| return entry.expect("an entry is read").path())
        .next()
        .expect("the written track is listed");
    println!(
        "case fat: read_dir path {:?} ({:02x?})",
        path_from_read_dir,
        path_from_read_dir.as_os_str().as_encoded_bytes()
    );
    assert_eq!(
        std::fs::read_to_string(&path_from_read_dir).expect("the track is readable"),
        "the sound"
    );
    assert_selected("fat", &path_from_read_dir);
    return;
}

/// What:
///     `reveals_the_song_whatever_its_name_on_a_mac_runner` runs the real reveal on a Mac runner.
/// Why:
///     this proves on a Mac that every naming case is selected in Finder,
///     that the path `read_dir` gives on a FAT volume is selected too,
///     and that a gone file and a gone folder answer a clear error.
#[test]
fn reveals_the_song_whatever_its_name_on_a_mac_runner() {
    if left_out_when_not_a_runner() {
        return;
    }
    let _windows = FinderWindows;
    let songs: FixtureFolder = fixture_folder("songs");
    reveal_songs_on_a_plain_folder(&songs.path);
    reveal_the_song_on_a_fat_volume();
    assert_gone_is_an_error("gone file", &songs.path.join("gone, file.flac"));
    assert_gone_is_an_error(
        "gone folder",
        &songs.path.join("gone folder").join("song.flac"),
    );
    return;
}
