//! What Windows reports about real folders.

/// What:
///     `super::*` brings the watcher and its events.
/// Why:
///     The tests change folders and read the hints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as watch from './watch.ts';
/// ```
use super::*;
/// What:
///     `std::path::PathBuf` is an owned path.
/// Why:
///     Each test has a folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string; paths have no type of their own.
/// ```
use std::path::PathBuf;
/// What:
///     `std::sync::mpsc::Receiver` is the reading end of the event queue.
/// Why:
///     The tests stand where the runtime reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `port.on('message')` of a worker.
/// ```
use std::sync::mpsc::Receiver;
/// What:
///     `std::time::Duration` is a length of time.
/// Why:
///     A hint that never comes must end the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// How long a test waits for a hint before it fails.
const LONGEST_WAIT: Duration = Duration::from_secs(20);

/// Makes a fresh folder and watches it.
fn watched(
    label: &str,
    with_subfolders: bool,
) -> (PathBuf, FolderWatcher, Receiver<RuntimeEvent>) {
    let folder: PathBuf = PathBuf::from(format!(
        r"C:\wfwc-folder-tests\watch-{label}-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(folder.join("below")).expect("the folder is made");
    let (sender, receiver) = std::sync::mpsc::channel();
    let watcher: FolderWatcher = create_folder_watcher(
        vec![WatchedFolder {
            path: WindowsPath::new(folder.to_str().expect("the path is text")),
            with_subfolders,
        }],
        sender,
    )
    .expect("the watcher starts");
    assert!(!watcher.has_missing());
    return (folder, watcher, receiver);
}

/// Reads hints until one names the file `last`,
/// and returns the names of all places on the way.
fn names_until(
    receiver: &Receiver<RuntimeEvent>,
    last: &str,
) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    loop {
        let hint: RuntimeEvent = receiver.recv_timeout(LONGEST_WAIT).expect("a hint arrives");
        if let RuntimeEvent::FolderNotice {
            path,
        } = hint
        {
            let name: String = WindowsPath::new(path.as_str())
                .file_name()
                .unwrap_or_default()
                .to_string();
            let is_last: bool = name == last;
            if !names.contains(&name) {
                names.push(name);
            }
            if is_last {
                return names;
            }
        }
    }
}

/// A new program and a folder that is moved here are reported,
/// and the many other files are not.
#[test]
fn programs_and_moved_folders_are_reported_and_other_files_are_not() {
    let (folder, watcher, receiver) = watched("deep", true);
    let elsewhere: PathBuf = folder.with_extension("elsewhere");
    std::fs::create_dir_all(elsewhere.as_path()).expect("the other folder is made");
    std::fs::write(elsewhere.join("inner.exe"), "MZ").expect("a program is written");
    std::fs::write(folder.join("log.txt"), "text").expect("a text is written");
    std::fs::write(folder.join("below").join("new.exe"), "MZ").expect("a program is written");
    std::fs::rename(elsewhere.as_path(), folder.join("moved")).expect("the folder is moved");
    std::fs::write(folder.join("last.exe"), "MZ").expect("a program is written");
    let names: Vec<String> = names_until(&receiver, "last.exe");
    drop(watcher);
    std::fs::remove_dir_all(folder.as_path()).expect("the folder is removed");
    assert_eq!(names, ["new.exe", "moved", "last.exe"]);
}

/// What happens below is not reported for a folder that is watched for one program in it.
#[test]
fn folders_below_are_left_out_when_nobody_needs_them() {
    let (folder, watcher, receiver) = watched("flat", false);
    std::fs::write(folder.join("below").join("new.exe"), "MZ").expect("a program is written");
    std::fs::write(folder.join("last.exe"), "MZ").expect("a program is written");
    let names: Vec<String> = names_until(&receiver, "last.exe");
    drop(watcher);
    std::fs::remove_dir_all(folder.as_path()).expect("the folder is removed");
    assert_eq!(names, ["last.exe"]);
}

/// When the watched folder is deleted its watch is over,
/// and it is watched again when it is back.
#[test]
fn a_deleted_folder_is_watched_again_when_it_is_back() {
    let (folder, mut watcher, receiver) = watched("deleted", true);
    std::fs::remove_dir_all(folder.as_path()).expect("the folder is removed");
    loop {
        let hint: RuntimeEvent = receiver.recv_timeout(LONGEST_WAIT).expect("a hint arrives");
        if let RuntimeEvent::FolderWatchEnded {
            folders,
        } = hint
        {
            watcher.watch_ended(folders.as_slice());
            break;
        }
    }
    assert!(watcher.has_missing());
    watcher.watch_missing();
    assert!(watcher.has_missing(), "the folder is still gone");
    std::fs::create_dir_all(folder.as_path()).expect("the folder is made again");
    watcher.watch_missing();
    assert!(!watcher.has_missing());
    std::fs::write(folder.join("last.exe"), "MZ").expect("a program is written");
    assert_eq!(names_until(&receiver, "last.exe"), ["last.exe"]);
    drop(watcher);
    std::fs::remove_dir_all(folder.as_path()).expect("the folder is removed");
}

/// When another folder takes the place of a watched one,
/// the watch moves to the new one.
#[test]
fn a_replaced_folder_is_watched_anew() {
    let (folder, mut watcher, receiver) = watched("replaced", true);
    watcher.forget_replaced();
    assert!(!watcher.has_missing(), "it is still the same folder");
    let old: PathBuf = folder.with_extension("old");
    std::fs::rename(folder.as_path(), old.as_path()).expect("the folder is renamed");
    std::fs::create_dir_all(folder.as_path()).expect("a new folder is made");
    watcher.forget_replaced();
    assert!(watcher.has_missing());
    watcher.watch_missing();
    assert!(!watcher.has_missing());
    std::fs::write(folder.join("last.exe"), "MZ").expect("a program is written");
    assert_eq!(names_until(&receiver, "last.exe"), ["last.exe"]);
    drop(watcher);
    std::fs::remove_dir_all(folder.as_path()).expect("the new folder is removed");
    std::fs::remove_dir_all(old.as_path()).expect("the old folder is removed");
}

/// A folder that became a link is reported,
/// and an ordinary folder in which something changed is not.
#[test]
fn a_folder_that_became_a_link_is_reported() {
    let (folder, watcher, _receiver) = watched("links", true);
    let target: PathBuf = folder.with_extension("target");
    std::fs::create_dir_all(target.as_path()).expect("the target is made");
    let link: PathBuf = folder.join("link");
    let made = std::process::Command::new(r"C:\Windows\System32\cmd.exe")
        .args(["/c", "mklink", "/J"])
        .arg(link.as_path())
        .arg(target.as_path())
        .output()
        .expect("mklink runs");
    assert!(made.status.success(), "{made:?}");
    let hints_for = |place: PathBuf| {
        let changed: Event = Event::new(EventKind::Modify(ModifyKind::Any)).add_path(place);
        return runtime_events_for(Ok(changed), watcher.folders()).len();
    };
    let for_the_link: usize = hints_for(link.clone());
    let for_a_folder: usize = hints_for(folder.join("below"));
    drop(watcher);
    // `remove_dir` takes the link away and leaves what it leads to.
    std::fs::remove_dir(link).expect("the link is removed");
    std::fs::remove_dir_all(folder.as_path()).expect("the folder is removed");
    std::fs::remove_dir_all(target).expect("the target is removed");
    assert_eq!((for_the_link, for_a_folder), (1, 0));
}

/// An error names the folder it belongs to,
/// or every folder when the library does not know.
#[test]
fn an_error_ends_the_watch_of_its_folder() {
    let folders: Vec<WatchedFolder> = [r"C:\One", r"C:\Two"]
        .iter()
        .map(|path| {
            return WatchedFolder {
                path: WindowsPath::new(path),
                with_subfolders: true,
            };
        })
        .collect();
    for (error, expected) in [
        (
            notify::Error::generic("the drive is gone").set_user_data(1),
            vec![r"C:\Two"],
        ),
        (
            notify::Error::generic("nobody knows which"),
            vec![r"C:\One", r"C:\Two"],
        ),
    ] {
        let hints: Vec<RuntimeEvent> = runtime_events_for(Err(error), folders.as_slice());
        let [
            RuntimeEvent::FolderWatchEnded {
                folders: named,
            },
        ] = hints.as_slice()
        else {
            panic!("one hint about an ended watch was expected");
        };
        let named_paths: Vec<&str> = named.iter().map(|path| return path.as_str()).collect();
        assert_eq!(named_paths, expected);
    }
}
