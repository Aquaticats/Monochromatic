//! What named paths come to,
//! over real folders and over drives that do not answer.

use super::*;
use crate::refresh_test_support::TempTree;
use std::ffi::OsString;

/// A tree with the named empty files;
/// what is in them is never read here.
fn tree_of(
    tag: &str,
    files: &[&str],
) -> TempTree {
    let tree = TempTree::new(tag);
    for file in files {
        let path = tree.path(file);
        std::fs::create_dir_all(path.parent().expect("a file has a folder")).expect("folder");
        std::fs::write(&path, b"x").expect("file");
    }
    return tree;
}

fn real() -> Ask {
    return Arc::new(kind_of) as Ask;
}

fn look(
    paths: &[PathBuf],
    mounts: &[PathBuf],
) -> Looked {
    return look_with(paths, mounts, &real(), Duration::from_secs(5));
}

fn found(
    root: PathBuf,
    select: Option<PathBuf>,
) -> Looked {
    return Looked::Found {
        root,
        select,
    };
}

/// A drive that never answers for paths below `dead`.
fn silent_below(dead: PathBuf) -> Ask {
    return Arc::new(move |path: &Path| {
        if path.starts_with(&dead) {
            loop {
                std::thread::park();
            }
        }
        return kind_of(path);
    }) as Ask;
}

#[test]
fn a_path_is_a_folder_a_song_another_file_or_missing() {
    let tree = tree_of("kinds", &["a.flac", "a.txt"]);
    assert_eq!(kind_of(&tree.path("")), Kind::Folder);
    assert_eq!(kind_of(&tree.path("a.flac")), Kind::Song);
    assert_eq!(kind_of(&tree.path("a.txt")), Kind::OtherFile);
    assert_eq!(kind_of(&tree.path("none.flac")), Kind::Missing);
}

#[test]
fn one_song_opens_its_folder_with_the_song_selected() {
    let tree = tree_of("one-song", &["m/a.flac"]);
    let song = tree.path("m/a.flac");
    assert_eq!(
        look(std::slice::from_ref(&song), &[]),
        found(tree.path("m"), Some(song))
    );
}

#[test]
fn songs_open_the_deepest_common_folder_and_select_the_first_named() {
    let tree = tree_of("common", &["m/x/b.flac", "m/y/a.flac"]);
    let paths = [tree.path("m/y/a.flac"), tree.path("m/x/b.flac")];
    assert_eq!(
        look(&paths, &[]),
        found(tree.path("m"), Some(tree.path("m/y/a.flac")))
    );
}

#[test]
fn one_folder_opens_as_it_is_and_beside_a_song_counts_as_itself() {
    let tree = tree_of("folder", &["m/x/b.flac", "m/a.flac"]);
    assert_eq!(
        look(&[tree.path("m/x")], &[]),
        found(tree.path("m/x"), None)
    );
    // The song is selected although the folder was named first.
    assert_eq!(
        look(&[tree.path("m/x"), tree.path("m/a.flac")], &[]),
        found(tree.path("m"), Some(tree.path("m/a.flac")))
    );
}

#[test]
fn the_same_song_twice_is_asked_about_once() {
    let tree = tree_of("twice", &["m/a.flac"]);
    let asked = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = Arc::clone(&asked);
    let ask: Ask = Arc::new(move |path: &Path| {
        count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        return kind_of(path);
    });
    let song = tree.path("m/a.flac");
    let looked = look_with(
        &[song.clone(), tree.path("m/./a.flac")],
        &[],
        &ask,
        Duration::from_secs(5),
    );
    assert_eq!(looked, found(tree.path("m"), Some(song)));
    assert_eq!(asked.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn a_missing_path_and_a_file_that_is_no_song_are_left_out_beside_a_song() {
    let tree = tree_of("left-out", &["m/a.flac", "notes.txt"]);
    let paths = [
        tree.path("gone/z.flac"),
        tree.path("notes.txt"),
        tree.path("m/a.flac"),
    ];
    assert_eq!(
        look(&paths, &[]),
        found(tree.path("m"), Some(tree.path("m/a.flac")))
    );
}

#[test]
fn only_a_file_that_is_no_song_opens_its_folder() {
    let tree = tree_of("no-song", &["m/notes.txt"]);
    let notes = tree.path("m/notes.txt");
    assert_eq!(
        look(std::slice::from_ref(&notes), &[]),
        found(tree.path("m"), Some(notes))
    );
}

#[test]
fn nothing_that_is_there_is_away_and_nothing_readable_is_denied() {
    let tree = tree_of("away", &["m/a.flac"]);
    assert_eq!(look(&[tree.path("gone")], &[]), Looked::Away);
    let ask: Ask = Arc::new(|_: &Path| return Kind::Denied);
    assert_eq!(
        look_with(&[tree.path("m")], &[], &ask, Duration::from_secs(5)),
        Looked::Denied
    );
}

#[test]
fn songs_on_different_drives_open_the_first_ones_folder() {
    let tree = tree_of("drives", &["one/x/a.flac", "two/b.flac"]);
    let mounts = [tree.path("one"), tree.path("two")];
    let paths = [tree.path("two/b.flac"), tree.path("one/x/a.flac")];
    assert_eq!(
        look(&paths, &mounts),
        found(tree.path("two"), Some(tree.path("two/b.flac")))
    );
    // A folder named first is itself what opens.
    assert_eq!(
        look(&[tree.path("one/x"), tree.path("two/b.flac")], &mounts),
        found(tree.path("one/x"), None)
    );
}

#[test]
fn a_drive_that_does_not_answer_does_not_hold_back_the_others() {
    let tree = tree_of("silent", &["dead/a.flac", "live/b.flac"]);
    let mounts = [tree.path("dead"), tree.path("live")];
    let ask = silent_below(tree.path("dead"));
    let paths = [tree.path("dead/a.flac"), tree.path("live/b.flac")];
    let looked = look_with(&paths, &mounts, &ask, Duration::from_millis(100));
    assert_eq!(
        looked,
        found(tree.path("live"), Some(tree.path("live/b.flac")))
    );
}

#[test]
fn with_no_drive_answering_the_look_goes_on_waiting() {
    let tree = tree_of("all-silent", &["dead/a.flac"]);
    let ask = silent_below(tree.path("dead"));
    let paths = [tree.path("dead/a.flac"), tree.path("dead/gone.flac")];
    let (send, receive) = mpsc::channel::<Looked>();
    std::thread::spawn(move || {
        let _ = send.send(look_with(&paths, &[], &ask, Duration::from_millis(10)));
    });
    assert!(
        receive.recv_timeout(Duration::from_millis(300)).is_err(),
        "nothing has answered"
    );
}

#[test]
fn a_path_from_the_working_folder_is_made_whole() {
    let looked = look(&[PathBuf::from("fixture/tone.flac")], &[]);
    let folder = std::env::current_dir()
        .expect("working folder")
        .join("fixture");
    assert_eq!(
        looked,
        found(folder.clone(), Some(folder.join("tone.flac")))
    );
}

#[test]
fn a_path_that_climbs_is_resolved() {
    let tree = tree_of("climbs", &["m/a.flac", "m/x/b.flac"]);
    let real_tree = std::fs::canonicalize(tree.path("m")).expect("the folder");
    // Windows writes the same folder as a verbatim path in canonicalize and as a plain drive path in the look,
    // so compare what both paths resolve to rather than their spelling.
    let looked = look(&[tree.path("m/x/../a.flac")], &[]);
    let Looked::Found { root, select } = looked else {
        panic!("the climbing path opened no folder: {looked:?}");
    };
    assert_eq!(
        std::fs::canonicalize(&root).expect("the looked folder"),
        real_tree
    );
    assert_eq!(
        select.and_then(|path| return std::fs::canonicalize(path).ok()),
        Some(real_tree.join("a.flac"))
    );
}

#[cfg(target_os = "linux")]
#[test]
fn names_that_are_not_utf_8_open_like_any_other() {
    use std::os::unix::ffi::OsStrExt;
    let tree = TempTree::new("bytes");
    let folder = tree.path("").join(std::ffi::OsStr::from_bytes(b"\xff\xfe"));
    std::fs::create_dir_all(&folder).expect("folder");
    let song = folder.join(std::ffi::OsStr::from_bytes(b"\xc3.flac"));
    std::fs::write(&song, b"x").expect("file");
    assert_eq!(
        look(std::slice::from_ref(&song), &[]),
        found(folder, Some(song))
    );
}

/// A folder of a test's own on the build folder or on the test volume,
/// removed at its end.
struct NamedTree {
    root: PathBuf,
}

impl NamedTree {
    fn new(
        base: &Path,
        tag: &str,
    ) -> NamedTree {
        let nanos: u128 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| return elapsed.as_nanos());
        let root: PathBuf = base.join(format!("mp-named-{}-{nanos}-{tag}", std::process::id()));
        std::fs::create_dir_all(&root).expect("the test folder is made");
        return NamedTree {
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

impl Drop for NamedTree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// The bases a named-path test writes in:
/// the build folder and,
/// when set,
/// the mount of a test volume such as an exFAT image.
fn named_bases() -> Vec<PathBuf> {
    let mut bases: Vec<PathBuf> = vec![crate::test_scratch::scratch_root()];
    if let Some(volume) = std::env::var_os("MONOCHROMATIC_DISK_STORED_NAMES_VOLUME") {
        bases.push(PathBuf::from(volume));
    }
    return bases;
}

/// The name of the one entry of `folder`,
/// as the folder stores it.
fn stored_entry_name(folder: &Path) -> OsString {
    let mut names: Vec<OsString> = Vec::new();
    for entry in std::fs::read_dir(folder).expect("the folder lists") {
        names.push(entry.expect("the entry reads").file_name());
    }
    assert_eq!(names.len(), 1, "the folder holds one entry: {names:?}");
    return names.remove(0);
}

#[test]
fn a_song_made_with_one_letter_opens_when_named_with_two() {
    for base in named_bases() {
        let tree = NamedTree::new(&base, "stored-one");
        std::fs::write(tree.path("Lied f\u{fc}r Tokyo.flac"), b"x").expect("the song is written");
        let stored: PathBuf = tree.root.join(stored_entry_name(&tree.root));
        let asked: PathBuf = tree.path("Lied fu\u{308}r Tokyo.flac");
        if std::fs::symlink_metadata(&asked).is_err() {
            eprintln!("the volume does not find another normalization; skipped");
            continue;
        }
        assert_eq!(
            look(std::slice::from_ref(&asked), &[]),
            found(tree.root.clone(), Some(stored))
        );
    }
}

#[test]
fn a_song_made_with_two_letters_opens_when_named_with_one() {
    for base in named_bases() {
        let tree = NamedTree::new(&base, "stored-two");
        std::fs::write(tree.path("Lied fu\u{308}r Tokyo.flac"), b"x").expect("the song is written");
        let stored: PathBuf = tree.root.join(stored_entry_name(&tree.root));
        let asked: PathBuf = tree.path("Lied f\u{fc}r Tokyo.flac");
        if std::fs::symlink_metadata(&asked).is_err() {
            eprintln!("the volume does not find another normalization; skipped");
            continue;
        }
        assert_eq!(
            look(std::slice::from_ref(&asked), &[]),
            found(tree.root.clone(), Some(stored))
        );
    }
}

#[test]
fn a_folder_and_a_song_in_another_case_open_as_the_volume_stores_them() {
    for base in named_bases() {
        let tree = NamedTree::new(&base, "stored-case");
        let folder: PathBuf = tree.path("Music");
        std::fs::create_dir_all(&folder).expect("the folder is made");
        std::fs::write(folder.join("Song.FLAC"), b"x").expect("the song is written");
        let stored_folder_name: OsString = stored_entry_name(&tree.root);
        let stored_folder: PathBuf = tree.root.join(&stored_folder_name);
        let stored_song_name: OsString = stored_entry_name(&stored_folder);
        let stored_song: PathBuf = stored_folder.join(&stored_song_name);
        let asked: PathBuf = tree.path("MUSIC").join("Song.FLAC");
        if std::fs::symlink_metadata(&asked).is_err() {
            eprintln!("the volume distinguishes letter case; skipped");
            continue;
        }
        assert_eq!(
            look(std::slice::from_ref(&asked), &[]),
            found(stored_folder, Some(stored_song))
        );
    }
}

#[cfg(unix)]
#[test]
fn a_song_below_a_linked_folder_keeps_the_link_name() {
    for base in named_bases() {
        let tree = NamedTree::new(&base, "stored-link");
        let target: PathBuf = tree.path("Music");
        std::fs::create_dir_all(&target).expect("the target folder is made");
        std::fs::write(target.join("Song.FLAC"), b"x").expect("the song is written");
        let link: PathBuf = tree.path("Trial-Link");
        if std::os::unix::fs::symlink(&target, &link).is_err() {
            eprintln!("the volume makes no symbolic link; skipped");
            continue;
        }
        let stored_link_name: OsString = stored_entry_name(&tree.root);
        let stored_link: PathBuf = tree.root.join(&stored_link_name);
        let stored_song_name: OsString = stored_entry_name(&stored_link);
        let stored_song: PathBuf = stored_link.join(&stored_song_name);
        let asked: PathBuf = tree.path("TRIAL-LINK").join("song.flac");
        if std::fs::symlink_metadata(&asked).is_err() {
            eprintln!("the volume does not find another case through a link; skipped");
            continue;
        }
        assert_eq!(
            look(std::slice::from_ref(&asked), &[]),
            found(stored_link.clone(), Some(stored_song))
        );
        assert_ne!(stored_link, target, "the link's name is kept, not its target");
    }
}

#[test]
fn the_mount_points_of_this_computer_are_used() {
    let tree = tree_of("this-computer", &["m/a.flac", "m/b.flac"]);
    let paths = [tree.path("m/a.flac"), tree.path("m/b.flac")];
    assert_eq!(
        look_at_named_paths(&paths),
        found(tree.path("m"), Some(tree.path("m/a.flac")))
    );
}
