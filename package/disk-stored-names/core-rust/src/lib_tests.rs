//! Tests of stored names over real folders,
//! on the build folder and on a volume named by the environment.

use super::*;
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};

/// The lock that runs one counted test at a time,
/// so the question counter sees only its own test's questions.
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Take the one-at-a-time test lock,
/// also after an earlier test panicked.
fn one_at_a_time() -> std::sync::MutexGuard<'static, ()> {
    return match ONE_AT_A_TIME.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
}

/// A folder a test may write in and that is removed when the test ends.
struct Scratch {
    root: PathBuf,
}

impl Scratch {
    fn new(
        base: &Path,
        tag: &str,
    ) -> Scratch {
        let nanos: u128 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| return elapsed.as_nanos());
        let root: PathBuf = base.join(format!(
            "mp-stored-names-{}-{nanos}-{tag}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).expect("the scratch folder is made");
        return Scratch {
            root,
        };
    }

    fn path(
        &self,
        relative: &str,
    ) -> PathBuf {
        return self.root.join(relative);
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// The build folder's test scratch folder,
/// the same place the package's other test folders live.
fn build_scratch() -> PathBuf {
    let build: Option<PathBuf> = std::env::current_exe().ok().and_then(|program| {
        return program.ancestors().nth(3).map(Path::to_path_buf);
    });
    return build
        .unwrap_or_else(|| return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"))
        .join("test-scratch");
}

/// The bases a test writes in:
/// the build folder and,
/// when set,
/// the mount of a test volume such as an exFAT image.
fn bases() -> Vec<PathBuf> {
    let mut bases: Vec<PathBuf> = vec![build_scratch()];
    if let Some(volume) = std::env::var_os("MONOCHROMATIC_DISK_STORED_NAMES_VOLUME") {
        bases.push(PathBuf::from(volume));
    }
    return bases;
}

/// The name of the one entry of `folder`,
/// as the folder stores it.
fn only_name(folder: &Path) -> OsString {
    let mut names: Vec<OsString> = Vec::new();
    for entry in std::fs::read_dir(folder).expect("the folder lists") {
        names.push(entry.expect("the entry reads").file_name());
    }
    assert_eq!(names.len(), 1, "the folder holds one entry: {names:?}");
    return names.remove(0);
}

/// Run `body` on every base a test writes in.
fn on_every_base(
    tag: &str,
    body: impl Fn(&Path, &str),
) {
    let _one = one_at_a_time();
    for base in bases() {
        body(&base, tag);
    }
}

#[test]
fn a_file_made_with_one_letter_is_found_when_named_with_two() {
    on_every_base("made-one", |base, tag| {
        let scratch: Scratch = Scratch::new(base, tag);
        // `ü` as one letter, the composed spelling.
        let made: PathBuf = scratch.path("Lied f\u{fc}r Tokyo.wav");
        std::fs::write(&made, b"x").expect("the file is written");
        let stored: PathBuf = scratch.root.join(only_name(&scratch.root));
        let asked: PathBuf = scratch.path("Lied fu\u{308}r Tokyo.wav");
        if std::fs::symlink_metadata(&asked).is_err() {
            eprintln!("the volume does not find another normalization; skipped");
            return;
        }
        assert_eq!(stored_names(&asked), stored);
    });
}

#[test]
fn a_file_made_with_two_letters_is_found_when_named_with_one() {
    on_every_base("made-two", |base, tag| {
        let scratch: Scratch = Scratch::new(base, tag);
        // `u` with two dots, the decomposed spelling.
        let made: PathBuf = scratch.path("Lied fu\u{308}r Tokyo.wav");
        std::fs::write(&made, b"x").expect("the file is written");
        let stored: PathBuf = scratch.root.join(only_name(&scratch.root));
        let asked: PathBuf = scratch.path("Lied f\u{fc}r Tokyo.wav");
        if std::fs::symlink_metadata(&asked).is_err() {
            eprintln!("the volume does not find another normalization; skipped");
            return;
        }
        assert_eq!(stored_names(&asked), stored);
    });
}

#[test]
fn a_folder_and_a_song_in_another_case_are_the_ones_the_volume_stores() {
    on_every_base("another-case", |base, tag| {
        let scratch: Scratch = Scratch::new(base, tag);
        let folder: PathBuf = scratch.path("Music");
        std::fs::create_dir_all(&folder).expect("the folder is made");
        std::fs::write(folder.join("Song.FLAC"), b"x").expect("the song is written");
        let stored_folder_name: OsString = only_name(&scratch.root);
        let stored_song_name: OsString = only_name(&scratch.root.join(&stored_folder_name));
        let expected: PathBuf = scratch
            .root
            .join(&stored_folder_name)
            .join(&stored_song_name);
        let asked: PathBuf = scratch.path("MUSIC").join("Song.FLAC");
        if std::fs::symlink_metadata(&asked).is_err() {
            eprintln!("the volume distinguishes letter case; skipped");
            return;
        }
        assert_eq!(stored_names(&asked), expected);
    });
}

#[test]
fn a_missing_path_keeps_the_spelling_it_was_named_with() {
    on_every_base("missing", |base, tag| {
        let scratch: Scratch = Scratch::new(base, tag);
        let asked: PathBuf = scratch.path("No Folder/Lied f\u{fc}r Tokyo.wav");
        assert_eq!(stored_names(&asked), asked);
    });
}

#[cfg(unix)]
#[test]
fn a_linked_folder_keeps_the_name_it_was_named_with() {
    on_every_base("linked", |base, tag| {
        let scratch: Scratch = Scratch::new(base, tag);
        let target: PathBuf = scratch.path("Music");
        std::fs::create_dir_all(&target).expect("the target folder is made");
        std::fs::write(target.join("Song.FLAC"), b"x").expect("the song is written");
        let link: PathBuf = scratch.path("Trial-Link");
        if std::os::unix::fs::symlink(&target, &link).is_err() {
            eprintln!("the volume makes no symbolic link; skipped");
            return;
        }
        let stored_link: PathBuf = scratch.path("Trial-Link");
        let stored_song_name: OsString = only_name(&stored_link);
        let expected: PathBuf = stored_link.join(&stored_song_name);
        let asked: PathBuf = scratch.path("TRIAL-LINK").join("song.flac");
        if std::fs::symlink_metadata(&asked).is_err() {
            eprintln!("the volume does not find another case through a link; skipped");
            return;
        }
        assert_eq!(stored_names(&asked), expected);
        assert_ne!(
            stored_names(&asked).parent(),
            Some(target.as_path()),
            "the link's name is kept, not its target's path"
        );
    });
}

#[test]
fn a_song_in_a_subfolder_with_an_umlaut_is_named_as_the_listing_lists_it() {
    on_every_base("subfolder-umlaut", |base, tag| {
        let scratch: Scratch = Scratch::new(base, tag);
        let folder: PathBuf = scratch.path("M\u{fc}sik");
        std::fs::create_dir_all(&folder).expect("the folder is made");
        std::fs::write(folder.join("Lied f\u{fc}r Tokyo.flac"), b"x").expect("the song is written");
        let stored_folder: PathBuf = scratch.root.join(only_name(&scratch.root));
        let stored_song_name: OsString = only_name(&stored_folder);
        let stored: PathBuf = stored_folder.join(&stored_song_name);
        let asked: PathBuf = scratch
            .path("Mu\u{308}sik")
            .join("Lied fu\u{308}r Tokyo.flac");
        if std::fs::symlink_metadata(&asked).is_err() {
            eprintln!("the volume does not find another normalization; skipped");
            return;
        }
        assert_eq!(stored_names(&asked), stored);
    });
}

#[cfg(target_os = "macos")]
#[test]
fn two_names_differing_only_in_case_are_told_apart_on_a_case_sensitive_volume() {
    let _one = one_at_a_time();
    let Some(volume) = std::env::var_os("MONOCHROMATIC_DISK_STORED_NAMES_CASE_VOLUME") else {
        eprintln!("no case-sensitive volume; skipped");
        return;
    };
    let scratch: Scratch = Scratch::new(&PathBuf::from(volume), "case-sensitive");
    let upper: PathBuf = scratch.path("\u{c4}pfel.flac");
    let lower: PathBuf = scratch.path("\u{e4}pfel.flac");
    std::fs::write(&upper, b"x").expect("the upper-case song is written");
    if std::fs::write(&lower, b"y").is_err() {
        eprintln!("the volume is not case-sensitive; skipped");
        return;
    }
    let mut entries: usize = 0;
    for entry in std::fs::read_dir(&scratch.root).expect("the folder lists") {
        let _ = entry.expect("the entry reads");
        entries += 1;
    }
    if entries < 2 {
        eprintln!("the volume kept one name for two cases; skipped");
        return;
    }
    assert_eq!(stored_names(&upper), upper);
    assert_eq!(stored_names(&lower), lower);
}

#[cfg(unix)]
#[test]
fn a_linked_folder_spelled_differently_still_keeps_its_link_name() {
    on_every_base("linked-spelled", |base, tag| {
        let scratch: Scratch = Scratch::new(base, tag);
        let target: PathBuf = scratch.path("M\u{fc}sik");
        std::fs::create_dir_all(&target).expect("the target folder is made");
        std::fs::write(target.join("Lied f\u{fc}r Tokyo.wav"), b"x").expect("the song is written");
        let link: PathBuf = scratch.path("Trial-Link");
        if std::os::unix::fs::symlink(&target, &link).is_err() {
            eprintln!("the volume makes no symbolic link; skipped");
            return;
        }
        let stored_link: PathBuf = scratch.path("Trial-Link");
        let stored_song_name: OsString = only_name(&stored_link);
        let expected: PathBuf = stored_link.join(&stored_song_name);
        let asked: PathBuf = scratch.path("TRIAL-LINK").join("Lied fu\u{308}r Tokyo.wav");
        if std::fs::symlink_metadata(&asked).is_err() {
            eprintln!(
                "the volume does not find another case and normalization through a link; skipped"
            );
            return;
        }
        let answer: PathBuf = stored_names(&asked);
        assert_eq!(answer, expected);
        assert_eq!(
            answer.parent().and_then(Path::file_name),
            Some(OsStr::new("Trial-Link"))
        );
    });
}

/// A reused listing must not turn a newly created hard link into the older name.
#[cfg(target_os = "linux")]
#[test]
fn a_cached_folder_does_not_substitute_a_different_hard_link() {
    let scratch = Scratch::new(&build_scratch(), "linked-inode");
    let first = scratch.path("Früh.wav");
    let second = scratch.path("Spät.wav");
    std::fs::write(&first, b"x").expect("song");
    let mut cache = StoredNames::new();
    assert_eq!(cache.stored_names(&first), first);
    std::fs::hard_link(&first, &second).expect("another name for the song");
    assert_eq!(cache.stored_names(&second), second);
    assert_eq!(stored_names(&first), first);
    assert_eq!(stored_names(&second), second);
}

#[cfg(not(any(target_os = "macos", windows)))]
#[test]
fn linux_answers_a_path_unchanged() {
    let asked: PathBuf = PathBuf::from("/music/MUSIC/Lied f\u{fc}r Tokyo.flac");
    assert_eq!(stored_names(&asked), asked);
}

#[cfg(any(target_os = "macos", windows))]
#[test]
fn a_hundred_songs_of_one_folder_ask_its_parent_once() {
    let _one = one_at_a_time();
    for base in bases() {
        let scratch: Scratch = Scratch::new(&base, "hundred");
        let folder: PathBuf = scratch.path("one/two/three/four/five/Music");
        std::fs::create_dir_all(&folder).expect("the folder is made");
        let mut parent_parts: usize = 0;
        for component in folder.components() {
            if matches!(component, Component::Normal(_)) {
                parent_parts += 1;
            }
        }
        let mut listed_names: Vec<OsString> = Vec::new();
        for index in 0..100 {
            let name: String = format!("song-{index:03} f\u{fc}r.flac");
            let path: PathBuf = folder.join(&name);
            std::fs::write(&path, b"x").expect("the song is written");
        }
        for entry in std::fs::read_dir(&folder).expect("the folder lists") {
            listed_names.push(entry.expect("the entry reads").file_name());
        }
        forget_questions();
        let mut names: StoredNames = StoredNames::new();
        for index in 0..100 {
            let name: String = format!("song-{index:03} f\u{fc}r.flac");
            let path: PathBuf = folder.join(&name);
            let stored: PathBuf = names.stored_names(&path);
            assert_eq!(stored.parent(), Some(folder.as_path()));
            let stored_name: &OsStr = stored.file_name().expect("a stored name");
            let mut found: bool = false;
            for listed in &listed_names {
                if listed.as_os_str() == stored_name {
                    found = true;
                    break;
                }
            }
            assert!(
                found,
                "the stored name is one the folder lists: {stored_name:?}"
            );
        }
        assert_eq!(
            questions_asked(),
            parent_parts + 100,
            "the parent folder once and each song's own part once"
        );
        #[cfg(target_os = "macos")]
        assert_eq!(
            listings_read(),
            1,
            "the folder is listed once for all songs"
        );
    }
}
